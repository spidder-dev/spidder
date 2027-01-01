//! ComponentIR — the compiler's internal representation of a UI component.
//!
//! This is the stable contract between the analyser (which reads Python) and
//! the code generator (which emits JS today, WASM later). Keeping emission out
//! of this module is what makes the V1 -> V2 target swap a one-stage change.
//!
//! Semantic decisions that depend on Python's rules — truthiness, equality,
//! what `+` means — are made by the analyser and recorded here explicitly, so
//! the code generator never has to guess.

mod expr;
mod statement;
mod view;

pub use expr::*;
pub use statement::*;
pub use view::*;

/// A reactive value declared via `state(initial)`, or one of the values a
/// `fetch(url)` fills in.
#[derive(Debug, Clone, PartialEq)]
pub struct Signal {
    /// Variable name bound to the value, e.g. `count`.
    pub name: String,
    /// Variable name bound to the setter, e.g. `set_count`. Empty for a value
    /// only a request sets, which has no setter.
    pub setter: String,
    /// Where the value comes from: `state()`, `fetch`, or a sending
    /// function such as `post`.
    pub origin: Origin,
    /// Initial value. Its shape is also how the analyser infers the signal's
    /// kind (a `state([])` holds a list).
    pub initial: Expr,
    /// `saved_state("name", "")`: the name the browser keeps it under
    /// between visits. None for every other value.
    pub saved: Option<String>,
    /// Byte offset of the `state(...)` line in the Python source.
    pub at: u32,
}

/// `users, loading, error = fetch(url)`, optionally with a fourth name,
/// `reload`, a function that fetches again.
///
/// The URL is a getter: when it reads live values, the request is made again
/// whenever they change. `data`, `loading` and `error` are signals in the
/// component's `signals`, with no setters.
///
/// `text, reading, error = read_text(file)` is one too: the URL is the picked
/// file, read again when it changes, and `text` its encoding.
#[derive(Debug, Clone, PartialEq)]
pub struct Fetch {
    pub url: Expr,
    /// For `read_text`, the encoding the file is read with: `utf-8`.
    pub text: Option<String>,
    pub data: String,
    pub loading: String,
    pub error: String,
    pub reload: Option<String>,
    pub options: RequestOptions,
    pub at: u32,
}

/// `headers=`, `credentials=`, `retries=` and `stream=`, given to `fetch` or a sending function.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RequestOptions {
    /// A dict, read when the request is made. For `fetch` it is read inside
    /// the effect, so a header that reads state (a sign-in token) fetches
    /// again when it changes.
    pub headers: Option<Expr>,
    /// `"omit"`, `"same-origin"` or `"include"`.
    pub credentials: Option<String>,
    /// `retries=`: how many more times to send when the network fails or
    /// the server asks to be tried again later. Read when the request is made.
    pub retries: Option<Expr>,
    /// `stream=`: the answer is shown as it arrives.
    pub stream: Option<Stream>,
}

/// The format of an answer that arrives in pieces, which `stream=` names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Stream {
    /// `"text"`: a string that grows.
    Text,
    /// `"jsonl"`: JSON Lines, one JSON value on each, a list that grows.
    Jsonl,
}

impl Stream {
    /// The value before the first piece.
    pub fn empty(self) -> Expr {
        match self {
            Stream::Text => Expr::Str(String::new()),
            Stream::Jsonl => Expr::List(Vec::new()),
        }
    }
}

/// `create, creating, error = post(url)`, and `put`, `patch`, `delete`:
/// a function that sends a request, and the signals that follow it. And
/// `save, saving, error = download(url)`, whose answer is saved as a file.
#[derive(Debug, Clone, PartialEq)]
pub struct Send {
    /// `POST`, `PUT`, `PATCH`, `DELETE`, or `GET` for a download.
    pub method: String,
    /// Read when the function is called, not before.
    pub url: Expr,
    /// The function, called with an optional body: `create({"text": t})`.
    pub function: String,
    /// True while a request is out.
    pub pending: String,
    pub error: String,
    /// The server's answer, if a fourth name asks for it.
    pub result: Option<String>,
    /// How much of the body has gone, 0 to 100, if a fifth name asks for it.
    pub progress: Option<String>,
    /// Runs after a successful request, with the answer.
    pub then: Option<Callback>,
    /// `optimistic=`: runs as the request is sent, with the body, to show
    /// its result at once. What it sets is put back if the request fails.
    pub optimistic: Option<Callback>,
    /// For a download, the file's name, if `name=` gives one.
    pub saves: Option<Option<Expr>>,
    pub options: RequestOptions,
    pub at: u32,
}

/// `copy, copied, error = clipboard()`: a function that copies text, and the
/// signals that follow it.
#[derive(Debug, Clone, PartialEq)]
pub struct Clipboard {
    /// The function, called with the text: `copy("pip install spidder")`.
    pub function: String,
    /// True for a moment after text was copied.
    pub copied: String,
    pub error: String,
    pub at: u32,
}

/// Something a component does over its lifetime.
#[derive(Debug, Clone, PartialEq)]
pub struct Lifecycle {
    pub kind: LifecycleKind,
    pub action: Action,
    pub at: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LifecycleKind {
    /// `on_mount(lambda: ...)`: once, after the component is on the page.
    Mount,
    /// `on_cleanup(lambda: ...)`: when it leaves the page.
    Cleanup,
    /// `every(seconds, lambda: ...)`: repeatedly while it is on the page.
    Every(Expr),
    /// `after(seconds, lambda: ...)`: once, unless it leaves first.
    After(Expr),
}

/// `field = unique_id("field")` in a component body: an id no other element
/// on the page has, made once for each copy of the component.
#[derive(Debug, Clone, PartialEq)]
pub struct UniqueId {
    /// The name it is bound to, read as a plain value.
    pub name: String,
    /// What the id starts with, to make it readable: `field-sp3`. Empty for
    /// `unique_id()`, which gives `sp3`.
    pub prefix: String,
    /// Byte offset of the line in the Python source.
    pub at: u32,
}

/// `page_title(f"({unread}) Inbox")` in a component body: the browser tab's
/// title while the component is on the page. It follows the state it reads,
/// and the title before it comes back when the component leaves.
#[derive(Debug, Clone, PartialEq)]
pub struct PageTitle {
    pub text: Expr,
    /// Byte offset of the call in the Python source.
    pub at: u32,
}

/// A fully analysed component, ready for code generation.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentIR {
    pub name: String,
    /// Byte offset of the `def` in the Python source.
    pub at: u32,
    pub props: Vec<Prop>,
    /// Its `unique_id()` values, made before anything else in the body.
    pub ids: Vec<UniqueId>,
    pub signals: Vec<Signal>,
    pub fetches: Vec<Fetch>,
    pub sends: Vec<Send>,
    pub clipboards: Vec<Clipboard>,
    pub lifecycle: Vec<Lifecycle>,
    /// Its `page_title(...)` calls, in order.
    pub titles: Vec<PageTitle>,
    /// Functions the body defines, `def save(): ...` or `inc = lambda: ...`,
    /// and its blocks (an `if`, a loop, a `try`), each a function its
    /// computed values call.
    pub functions: Vec<OwnFunction>,
    pub root: Node,
}

/// A function of a component's own: `def save(): ...`, `inc = lambda:
/// ...`, or a block of its body, which returns what it sets.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnFunction {
    pub name: String,
    pub params: Vec<(String, Option<Expr>)>,
    pub locals: Vec<String>,
    pub body: Vec<Statement>,
    /// Byte offset of the `def`, the lambda or the block.
    pub at: u32,
}

/// Every component in one source file, in source order.
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleIR {
    /// Components, helpers and constants this file uses from other files.
    pub imports: Vec<ModuleImport>,
    /// Constants and helper functions at the top of the file, in order.
    pub definitions: Vec<Definition>,
    pub components: Vec<ComponentIR>,
}

/// A plain value or function at the top of a file, shared by its
/// components and importable by other files.
#[derive(Debug, Clone, PartialEq)]
pub enum Definition {
    /// `TAX = 0.2`. `changes` when a helper of the file sets it, having
    /// declared it `global`.
    Constant { name: String, value: Expr, changes: bool },
    /// `def money(x, places=2): ...`: its parameters with their defaults,
    /// the names its body assigns (its local variables, as Python scopes
    /// them), and its statements.
    Function {
        name: String,
        params: Vec<(String, Option<Expr>)>,
        locals: Vec<String>,
        body: Vec<Statement>,
        /// Byte offset of the `def`, for the source map.
        at: u32,
        /// In a test file, whether it waits for the page: an async
        /// function, awaited where it is called.
        waits: bool,
    },
    /// `cart, set_cart = state([])` at the top of a file: `cart`, one live
    /// value shared by every component that imports it. `at` is the byte
    /// offset of the line, and `saved` the name a `saved_state()` is kept
    /// under.
    SharedValue { name: String, initial: Expr, saved: Option<String>, at: u32 },
    /// ... and `set_cart`, which sets it.
    SharedSetter { name: String, value: String },
    /// `@js("./chart.js") def draw_chart(el, points): ...`: the JavaScript
    /// function `export` from `module`, called here `name`. `module` is a
    /// path relative to this file (`./chart.js`) or a URL.
    Js { name: String, module: String, export: String, at: u32 },
    /// `@dataclass class Todo: ...`: its fields in order, and the defaults
    /// of those that have one, worked out anew for each instance.
    Record { name: String, fields: Vec<String>, defaults: Vec<(String, Expr)> },
    /// `def test_counts_up(): ...` in a test file: run by `spidder test`,
    /// never by an app. Its locals and statements, as a helper's.
    Test { name: String, locals: Vec<String>, body: Vec<Statement>, at: u32 },
    /// A class with methods, a base or class attributes; an Enum; or an error.
    Class(Box<ClassDef>),
}

/// What kind of class a `ClassDef` is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassKind {
    /// `class Stack:`, made by its `__init__`.
    Plain,
    /// A `@dataclass`, made from its fields.
    Record,
    /// `class Color(Enum):`, whose members are its only instances.
    Enum,
    /// `class NotFound(LookupError): pass`, raised by name.
    Error,
}

/// A class at the top of a file.
#[derive(Debug, Clone, PartialEq)]
pub struct ClassDef {
    pub name: String,
    pub kind: ClassKind,
    /// The class it inherits from, by the name this file knows it by.
    pub base: Option<String>,
    /// A record's fields, its base's first.
    pub fields: Vec<String>,
    /// A record's own defaults, made anew for each instance.
    pub defaults: Vec<(String, Expr)>,
    /// Class attributes, `LIMIT = 10`.
    pub attrs: Vec<(String, Expr)>,
    /// An Enum's members and their values, in order.
    pub members: Vec<(String, Expr)>,
    pub methods: Vec<MethodDef>,
    pub frozen: bool,
    /// `@dataclass(order=True)`: ordered by its fields.
    pub order: bool,
    /// A `NamedTuple`, or a class from `namedtuple()`: a frozen record
    /// that is a tuple of its fields too.
    pub tuple: bool,
    /// An error class's parent error, by its Python name.
    pub parent_error: Option<String>,
    /// Byte offset of the `class`, for the source map.
    pub at: u32,
}

/// How a method is reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MethodForm {
    Instance,
    Static,
    Class,
    /// A `@property`.
    Getter,
    /// Its `@name.setter`.
    Setter,
}

/// One method of a class: as a helper is, with `this` set to the name its
/// first parameter gives it, `self` or `cls`.
#[derive(Debug, Clone, PartialEq)]
pub struct MethodDef {
    pub name: String,
    pub form: MethodForm,
    pub this: Option<String>,
    pub params: Vec<(String, Option<Expr>)>,
    pub locals: Vec<String>,
    pub body: Vec<Statement>,
    pub at: u32,
}

impl Definition {
    pub fn name(&self) -> &str {
        match self {
            Definition::Constant { name, .. }
            | Definition::Function { name, .. }
            | Definition::SharedValue { name, .. }
            | Definition::SharedSetter { name, .. }
            | Definition::Js { name, .. }
            | Definition::Record { name, .. }
            | Definition::Test { name, .. } => name,
            Definition::Class(class) => &class.name,
        }
    }
}

/// The components one file uses from one other file.
#[derive(Debug, Clone, PartialEq)]
pub struct ModuleImport {
    /// The module as written in the import line, e.g. `ui` or `.shared`.
    pub module: String,
    /// (name there, name here).
    pub names: Vec<(String, String)>,
}

impl ModuleIR {
    /// The component with this name.
    pub fn component(&self, name: &str) -> Option<&ComponentIR> {
        self.components.iter().find(|component| component.name == name)
    }

    /// The names of the file's tests, in order: empty for any file but a
    /// test file.
    pub fn tests(&self) -> Vec<&str> {
        self.definitions
            .iter()
            .filter_map(|definition| match definition {
                Definition::Test { name, .. } => Some(name.as_str()),
                _ => None,
            })
            .collect()
    }
}
