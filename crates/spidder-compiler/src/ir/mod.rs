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
    /// Byte offset of the `state(...)` line in the Python source.
    pub at: u32,
}

/// `users, loading, error = fetch(url)`, optionally with a fourth name,
/// `reload`, a function that fetches again.
///
/// The URL is a getter: when it reads live values, the request is made again
/// whenever they change. `data`, `loading` and `error` are signals in the
/// component's `signals`, with no setters.
#[derive(Debug, Clone, PartialEq)]
pub struct Fetch {
    pub url: Expr,
    pub data: String,
    pub loading: String,
    pub error: String,
    pub reload: Option<String>,
    pub options: RequestOptions,
    pub at: u32,
}

/// `headers=` and `credentials=`, given to `fetch` or a sending function.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RequestOptions {
    /// A dict, read when the request is made. For `fetch` it is read inside
    /// the effect, so a header that reads state (a sign-in token) fetches
    /// again when it changes.
    pub headers: Option<Expr>,
    /// `"omit"`, `"same-origin"` or `"include"`.
    pub credentials: Option<String>,
}

/// `create, creating, error = post(url)`, and `put`, `patch`, `delete`:
/// a function that sends a request, and the signals that follow it.
#[derive(Debug, Clone, PartialEq)]
pub struct Send {
    /// `POST`, `PUT`, `PATCH` or `DELETE`.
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
    pub options: RequestOptions,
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
    pub lifecycle: Vec<Lifecycle>,
    pub root: Node,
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
    /// value shared by every component that imports it.
    SharedValue { name: String, initial: Expr },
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
