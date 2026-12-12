//! ComponentIR — the compiler's internal representation of a UI component.
//!
//! This is the stable contract between the analyser (which reads Python) and
//! the code generator (which emits JS today, WASM later). Keeping emission out
//! of this module is what makes the V1 -> V2 target swap a one-stage change.
//!
//! Semantic decisions that depend on Python's rules — truthiness, equality,
//! what `+` means — are made by the analyser and recorded here explicitly, so
//! the code generator never has to guess.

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

/// An expression in a component body.
///
/// Deliberately small. Anything outside it is rejected with a clear error
/// rather than silently miscompiled.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// A string literal.
    Str(String),
    /// A numeric literal, carried as source text to avoid float round-tripping.
    Num(String),
    /// A boolean literal.
    Bool(bool),
    /// `None`.
    None,
    /// A read of a reactive value: a signal, or a list row's current item.
    /// Reads are what create subscriptions.
    SignalRead(String),
    /// A read of a plain, non-reactive value: a setter, or a loop variable in
    /// a value-position comprehension, a key function or a lambda parameter.
    VarRead(String),
    /// A read of one of the component's props.
    ///
    /// Props are passed as getters, so a read inside an effect subscribes to
    /// whatever the parent's expression reads: when the parent's state
    /// changes, only the child's nodes that read the prop update.
    PropRead(String),
    /// String concatenation or numeric addition, from `+` or an f-string.
    Concat(Vec<Expr>),
    /// List concatenation, from `+` where an operand is a list.
    ListConcat(Vec<Expr>),
    /// A comparison, e.g. `count > 0`.
    Compare { left: Box<Expr>, op: CompareOp, right: Box<Expr> },
    /// `not value`.
    Not(Box<Expr>),
    /// `a and b` / `a or b`, over two or more operands.
    ///
    /// `native` is true when every operand is a scalar, where JavaScript's
    /// `&&` / `||` already match Python. Otherwise the runtime applies
    /// Python's truthiness (an empty list is falsy).
    Logical { op: LogicalOp, operands: Vec<Expr>, native: bool },
    /// `then if test else otherwise`, in value position (e.g. a handler
    /// argument). In child position the same syntax becomes `Node::Show`.
    Cond { test: Box<Expr>, then: Box<Expr>, otherwise: Box<Expr> },
    /// Python truthiness of a value that may be a collection.
    Truthy(Box<Expr>),
    /// `[a, b, c]`.
    List(Vec<Expr>),
    /// `{"key": value, **other}`.
    Dict(Vec<DictEntry>),
    /// `value["key"]`, `value[0]` or `value[i]`.
    Index { base: Box<Expr>, index: Index },
    /// `value[start:stop:step]`, any part optional.
    Slice {
        base: Box<Expr>,
        start: Option<Box<Expr>>,
        stop: Option<Box<Expr>>,
        step: Option<Box<Expr>>,
    },
    /// `[elt for var in source if cond]` in value position.
    Comprehension {
        elt: Box<Expr>,
        var: String,
        /// `for i, todo in ...`: the names the item is unpacked into. Empty
        /// for a single name, `var`.
        unpack: Vec<String>,
        source: Box<Expr>,
        conditions: Vec<Expr>,
    },
    /// `a - b`, `a * b`, `a / b`, `a // b`, `a % b`, `a ** b`, with Python's
    /// meaning: `-7 // 2` is -4, `"ab" * 3` repeats, `1 / 0` raises.
    Arith { op: ArithOp, left: Box<Expr>, right: Box<Expr> },
    /// `-value`.
    Neg(Box<Expr>),
    /// A Python builtin or method, carried out by a runtime function:
    /// `round(x, 2)` calls `pyRound`, `name.upper()` calls `pyUpper(name)`.
    Call { function: String, args: Vec<Expr> },
    /// `{value:spec}` or `{value!r}` in an f-string.
    Format { value: Box<Expr>, spec: String, repr: bool },
    /// A call to a helper function defined at the top of a file:
    /// `money(total)`. `None` is an argument left to its default.
    Helper { name: String, args: Vec<Option<Expr>> },
    /// A call to a supported builtin, e.g. `len(items)`.
    Builtin { func: Builtin, arg: Box<Expr> },
    /// `item in container`.
    Contains { item: Box<Expr>, container: Box<Expr>, negated: bool },
    /// `lambda row: row["name"]`, as `sorted()`'s `key=`. `param` is read
    /// with `VarRead` in the body.
    Lambda { param: String, body: Box<Expr> },
}

/// One entry of a dict literal.
#[derive(Debug, Clone, PartialEq)]
pub enum DictEntry {
    /// `"key": value`. Keys are string literals.
    Pair(String, Expr),
    /// `**other`.
    Spread(Expr),
}

/// A subscript index. Literal only, so a bad index is a compile error, not a
/// silent `undefined`.
#[derive(Debug, Clone, PartialEq)]
pub enum Index {
    /// `value["key"]`.
    Key(String),
    /// `value[0]`, `value[-1]`.
    Position(i64),
    /// `value[i]`, read at run time: a list position (negative counts from
    /// the end) or a dict key.
    Dynamic(Box<Expr>),
}

/// An arithmetic operator other than `+`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithOp {
    Sub,
    Mul,
    Div,
    FloorDiv,
    Mod,
    Pow,
}

impl ArithOp {
    /// The runtime function that carries it out.
    pub fn function(self) -> &'static str {
        match self {
            ArithOp::Sub => "pySub",
            ArithOp::Mul => "pyMul",
            ArithOp::Div => "pyDiv",
            ArithOp::FloorDiv => "pyFloordiv",
            ArithOp::Mod => "pyMod",
            ArithOp::Pow => "pyPow",
        }
    }
}

/// A supported builtin function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Builtin {
    Len,
    /// `list(x)`: a shallow copy.
    List,
    /// `reversed(x)`. Produces a list rather than an iterator.
    Reversed,
    /// `sorted(x)`, ordering numbers numerically like Python, not as strings
    /// like JavaScript's default sort.
    Sorted,
}

impl Builtin {
    /// The Python name, for diagnostics.
    pub fn name(self) -> &'static str {
        match self {
            Builtin::Len => "len",
            Builtin::List => "list",
            Builtin::Reversed => "reversed",
            Builtin::Sorted => "sorted",
        }
    }
}

/// A comparison operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
    /// `==` where both sides are scalars: strict equality suffices.
    Eq,
    NotEq,
    Lt,
    LtE,
    Gt,
    GtE,
    /// `is`. Identity, which is `===` in JavaScript.
    Is,
    IsNot,
    /// `==` where a side may be a list or dict. Python compares those by
    /// value; JavaScript's `===` compares by reference.
    DeepEq,
    DeepNotEq,
}

impl CompareOp {
    /// The equivalent JavaScript operator, for the operators that have one.
    ///
    /// Python `==` becomes `===` so `0 == ""` does not become true in the
    /// output when it is false in the source.
    pub fn as_js(self) -> Option<&'static str> {
        Some(match self {
            CompareOp::Eq | CompareOp::Is => "===",
            CompareOp::NotEq | CompareOp::IsNot => "!==",
            CompareOp::Lt => "<",
            CompareOp::LtE => "<=",
            CompareOp::Gt => ">",
            CompareOp::GtE => ">=",
            CompareOp::DeepEq | CompareOp::DeepNotEq => return None,
        })
    }
}

/// A boolean connective.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicalOp {
    And,
    Or,
}

impl LogicalOp {
    pub fn as_js(self) -> &'static str {
        match self {
            LogicalOp::And => "&&",
            LogicalOp::Or => "||",
        }
    }
}

impl Expr {
    /// The expressions directly inside this one, to change in place.
    pub fn children_mut(&mut self) -> Vec<&mut Expr> {
        match self {
            Expr::Concat(parts)
            | Expr::ListConcat(parts)
            | Expr::List(parts)
            | Expr::Logical { operands: parts, .. }
            | Expr::Call { args: parts, .. } => parts.iter_mut().collect(),
            Expr::Compare { left, right, .. } | Expr::Arith { left, right, .. } => vec![left, right],
            Expr::Not(inner)
            | Expr::Truthy(inner)
            | Expr::Neg(inner)
            | Expr::Format { value: inner, .. }
            | Expr::Builtin { arg: inner, .. }
            | Expr::Lambda { body: inner, .. } => vec![inner],
            Expr::Index { base, index } => {
                let mut found = vec![&mut **base];
                if let Index::Dynamic(index) = index {
                    found.push(index);
                }
                found
            }
            Expr::Slice { base, start, stop, step } => {
                let mut found = vec![&mut **base];
                found.extend([start, stop, step].into_iter().flatten().map(|part| &mut **part));
                found
            }
            Expr::Helper { args, .. } => args.iter_mut().flatten().collect(),
            Expr::Cond { test, then, otherwise } => vec![test, then, otherwise],
            Expr::Dict(entries) => entries
                .iter_mut()
                .map(|entry| match entry {
                    DictEntry::Pair(_, value) | DictEntry::Spread(value) => value,
                })
                .collect(),
            Expr::Comprehension { elt, source, conditions, .. } => {
                let mut found = vec![&mut **source, &mut **elt];
                found.extend(conditions.iter_mut());
                found
            }
            Expr::Contains { item, container, .. } => vec![item, container],
            Expr::Str(_)
            | Expr::Num(_)
            | Expr::Bool(_)
            | Expr::None
            | Expr::VarRead(_)
            | Expr::SignalRead(_)
            | Expr::PropRead(_) => Vec::new(),
        }
    }

    /// Reactive values this expression reads, in order of first appearance.
    ///
    /// A non-empty set means the expression can change, so it gets an effect.
    /// This is the reason the runtime needs no dependency arrays.
    pub fn dependencies(&self) -> Vec<String> {
        let mut found = Vec::new();
        self.collect_deps(&mut found);
        found
    }

    fn collect_deps(&self, found: &mut Vec<String>) {
        match self {
            Expr::SignalRead(name) | Expr::PropRead(name) => {
                if !found.iter().any(|existing| existing == name) {
                    found.push(name.clone());
                }
            }
            Expr::Concat(parts)
            | Expr::ListConcat(parts)
            | Expr::List(parts)
            | Expr::Logical { operands: parts, .. } => {
                for part in parts {
                    part.collect_deps(found);
                }
            }
            Expr::Compare { left, right, .. } => {
                left.collect_deps(found);
                right.collect_deps(found);
            }
            Expr::Not(inner) | Expr::Truthy(inner) => inner.collect_deps(found),
            Expr::Builtin { arg, .. } => arg.collect_deps(found),
            Expr::Index { base, index } => {
                base.collect_deps(found);
                if let Index::Dynamic(index) = index {
                    index.collect_deps(found);
                }
            }
            Expr::Slice { base, start, stop, step } => {
                base.collect_deps(found);
                for part in [start, stop, step].into_iter().flatten() {
                    part.collect_deps(found);
                }
            }
            Expr::Arith { left, right, .. } => {
                left.collect_deps(found);
                right.collect_deps(found);
            }
            Expr::Neg(inner) | Expr::Format { value: inner, .. } => inner.collect_deps(found),
            Expr::Call { args, .. } => {
                for arg in args {
                    arg.collect_deps(found);
                }
            }
            // A helper cannot read state, so what it depends on is its arguments.
            Expr::Helper { args, .. } => {
                for arg in args.iter().flatten() {
                    arg.collect_deps(found);
                }
            }
            Expr::Cond { test, then, otherwise } => {
                test.collect_deps(found);
                then.collect_deps(found);
                otherwise.collect_deps(found);
            }
            Expr::Dict(entries) => {
                for entry in entries {
                    match entry {
                        DictEntry::Pair(_, value) | DictEntry::Spread(value) => {
                            value.collect_deps(found);
                        }
                    }
                }
            }
            Expr::Comprehension { elt, source, conditions, .. } => {
                source.collect_deps(found);
                elt.collect_deps(found);
                for condition in conditions {
                    condition.collect_deps(found);
                }
            }
            Expr::Contains { item, container, .. } => {
                item.collect_deps(found);
                container.collect_deps(found);
            }
            Expr::Lambda { body, .. } => body.collect_deps(found),
            Expr::Str(_) | Expr::Num(_) | Expr::Bool(_) | Expr::None | Expr::VarRead(_) => {}
        }
    }

    /// Whether this expression changes over time.
    ///
    /// Static expressions are written once at construction; dynamic ones get an
    /// effect. This single distinction is what makes updates surgical.
    pub fn is_dynamic(&self) -> bool {
        !self.dependencies().is_empty()
    }
}

/// An element's event handler, e.g. `on_click=lambda: set_count(count + 1)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    /// DOM event name, e.g. `click`.
    pub event: String,
    /// What runs when the event fires. A lambda takes at most one parameter,
    /// which receives the event's value (see `Handler::gives_value`).
    pub callback: Callback,
    /// Whether the callback receives the event's value: what was typed or
    /// picked for `input`/`change`, the key for `keydown`/`keyup`.
    pub gives_value: bool,
}

/// A function value: an element's handler, or a callback prop's argument.
#[derive(Debug, Clone, PartialEq)]
pub enum Callback {
    /// `lambda a, b: action`.
    Lambda { params: Vec<String>, action: Action },
    /// A callback prop passed on unchanged, e.g. `on_click=on_save`.
    Forward(String),
}

/// The body of a lambda: calls that tell some state about the event.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// `set_count(count + 1)`.
    Set { setter: String, arg: Expr },
    /// `on_select(item["id"])`: a callback prop, called with arguments.
    Call { callback: String, args: Vec<Expr> },
    /// `(add(), set_text(""))`: several, in order.
    Sequence(Vec<Action>),
    /// `add() if key == "Enter" else None`: one or the other, or nothing.
    If { test: Expr, then: Box<Action>, otherwise: Option<Box<Action>> },
}

impl Action {
    /// Every expression the action evaluates, in order.
    pub fn exprs(&self) -> Vec<&Expr> {
        match self {
            Action::Set { arg, .. } => vec![arg],
            Action::Call { args, .. } => args.iter().collect(),
            Action::Sequence(actions) => actions.iter().flat_map(Action::exprs).collect(),
            Action::If { test, then, otherwise } => {
                let mut exprs = vec![test];
                exprs.extend(then.exprs());
                if let Some(otherwise) = otherwise {
                    exprs.extend(otherwise.exprs());
                }
                exprs
            }
        }
    }
}

/// What a component's parameter receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropRole {
    /// A value, read through a getter.
    Value,
    /// A function to call: named `on_*` or annotated `Callable`.
    Callback,
    /// Elements to place in the component's view: the `children` parameter.
    Children,
}

/// One of a component's parameters.
#[derive(Debug, Clone, PartialEq)]
pub struct Prop {
    pub name: String,
    pub role: PropRole,
    /// The default, used when the caller does not pass this prop. Always a
    /// constant: it is analysed with nothing in scope.
    pub default: Option<Expr>,
}

/// An argument passed to a component, already bound to its parameter.
#[derive(Debug, Clone, PartialEq)]
pub enum Arg {
    /// Passed as a getter, so the child tracks the parent's state.
    Value(Expr),
    Callback(Callback),
    /// Built by the child, wherever it places `children`, inside the child's
    /// scope: a hidden slot is never built, and a removed one is disposed.
    Children(Vec<Node>),
}

/// A node in the component's view tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        /// HTML tag, e.g. `div`.
        tag: String,
        /// Tailwind utility classes. A constant is written once at
        /// construction; an expression that reads state gets one effect.
        class_name: Option<Expr>,
        /// Other attributes such as `placeholder` or `disabled`, static or
        /// dynamic like `class_name`. `None` and `False` omit the attribute;
        /// `True` sets it empty, as HTML boolean attributes expect.
        attrs: Vec<(String, Expr)>,
        handlers: Vec<Handler>,
        children: Vec<Node>,
    },
    /// A text child. Dynamic text becomes an effect over one text node.
    Text(Expr),
    /// Conditional rendering: `then if test else otherwise` in child position.
    ///
    /// Only the *truthiness* of `test` is tracked. `count > 0` going from 1 to
    /// 2 leaves the branch alone; only a flip between true and false swaps it.
    /// A branch of `None` renders nothing.
    Show {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        test: Expr,
        then: Option<Box<Node>>,
        otherwise: Option<Box<Node>>,
    },
    /// Keyed list rendering: `[row for var in source]` in child position.
    ///
    /// Each row is built once per key and then kept. When the list changes,
    /// surviving rows are reused (and moved, if reordered), new keys get new
    /// rows, and rows whose keys vanished are disposed. Inside a row, `var`
    /// is reactive: if a key's item is replaced, only the nodes that read the
    /// changed parts update.
    Each {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        /// The list, as an expression. Re-evaluated when it changes.
        source: Expr,
        /// The loop variable's name.
        var: String,
        /// `for i, todo in ...`: the names the item is unpacked into, read
        /// from `var` by position. Empty for a single name.
        unpack: Vec<String>,
        /// Key function body over a plain `var`. `None` keys by the item
        /// itself.
        key: Option<Expr>,
        /// The row template. Always an element, a text node, or a component
        /// whose root is an element, so a row is exactly one DOM node.
        row: Box<Node>,
    },
    /// Another component, built in place. Its body runs once, here.
    Component {
        /// Byte offset of this node in the Python source, for tools such as
        /// `spidderc explain`.
        at: u32,
        name: String,
        /// Arguments bound to parameter names, as Python would bind them.
        /// Parameters left out take their default inside the component.
        args: Vec<(String, Arg)>,
    },
    /// Where a component places the `children` it was given.
    Slot(String),
}

/// Where a signal's value comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origin {
    State,
    Fetch,
    Send,
    /// `total = sum(...)` in a component body: worked out from other values,
    /// and recalculated when they change. Its `initial` is the expression.
    Computed,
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

/// A fully analysed component, ready for code generation.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentIR {
    pub name: String,
    /// Byte offset of the `def` in the Python source.
    pub at: u32,
    pub props: Vec<Prop>,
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
    /// `TAX = 0.2`.
    Constant { name: String, value: Expr },
    /// `def money(x, places=2): ...`: its parameters with their defaults,
    /// the assignments in its body, and what it returns.
    Function {
        name: String,
        params: Vec<(String, Option<Expr>)>,
        body: Vec<(String, Expr)>,
        result: Expr,
    },
}

impl Definition {
    pub fn name(&self) -> &str {
        match self {
            Definition::Constant { name, .. } | Definition::Function { name, .. } => name,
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
}
