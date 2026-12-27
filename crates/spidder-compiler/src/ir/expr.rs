//! Expressions: every value a view or handler can compute, with the
//! Python meaning already decided (truthiness, `==`, division).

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
    /// `{value:spec}` or `{value!r}` in an f-string. `float` when the value
    /// is surely a float, so a whole one keeps its `.0`.
    Format { value: Box<Expr>, spec: String, repr: bool, float: bool },
    /// A call to a helper function defined at the top of a file:
    /// `money(total)`. `None` is an argument left to its default.
    /// `theme`: the helper reads `theme()`, so what it returns follows it.
    Helper { name: String, args: Vec<Option<Expr>>, theme: bool },
    /// A call to a function a component defined in its body, `fmt(total)`,
    /// or to one of its blocks. It may read the component's values, so it
    /// counts as reading what it is named: never written only once.
    Own { name: String, args: Vec<Option<Expr>> },
    /// A call to a supported builtin, e.g. `len(items)`.
    Builtin { func: Builtin, arg: Box<Expr> },
    /// `item in container`.
    Contains { item: Box<Expr>, container: Box<Expr>, negated: bool },
    /// `lambda row: row["name"]`, as `sorted()`'s `key=`. `param` is read
    /// with `VarRead` in the body.
    Lambda { param: String, body: Box<Expr> },
    /// A function given to the standard library, of any number of
    /// parameters: `lambda total, x: total + x` for `reduce()`, or a helper
    /// or builtin named as a value, called with them.
    Function { params: Vec<String>, body: Box<Expr> },
    /// A handler given to a JavaScript function's `Callable` parameter:
    /// `watch_clicks(el, lambda n: set_clicks(clicks + n))`, or a `def` of the
    /// component's by name. It runs later, as an event handler does, so it
    /// reads what is current then and the value around it depends on none of it.
    Handler(Box<crate::ir::Callback>),
    /// In a test, a call to `spidder.testing`: `render(...)`, `click(el)`,
    /// `screen.find(text="+")`, or a read such as `el.text`.
    Test(Box<TestCall>),
    /// In a test file, a call to a helper that waits for the page: an async
    /// function, so the call is awaited. `name` and `at` (the call's byte
    /// offset) are for errors.
    Await { value: Box<Expr>, name: String, at: u32 },
    /// `(name := value)` in a helper: sets the local, and is its value.
    Walrus { name: String, value: Box<Expr> },
    /// A name a `case` pattern binds: sets the local, and is true, so it
    /// can stand in the pattern's test.
    Bind { name: String, value: Box<Expr> },
    /// `Stack(1, 2)`: a new object of one of the app's classes, `class`
    /// being the read of the class. A left-out argument in the middle is
    /// `None`, for its default.
    New { class: Box<Expr>, args: Vec<Option<Expr>> },
    /// `stack.push(x)`: a method of one of the app's classes. `target` is
    /// `None` for `super().push(x)`. With a `fallback`, the method's name
    /// is also one of a builtin value's (`.get()`, `.add()`): the object's
    /// method when the value is an object that has it, the fallback
    /// otherwise. When `bound`, the fallback reads the value as `__o`.
    Method { target: Option<Box<Expr>>, method: String, args: Vec<Option<Expr>>, fallback: Option<Box<Expr>>, bound: bool },
}

/// A call to the test runtime, `testing.js`, from a test function.
#[derive(Debug, Clone, PartialEq)]
pub struct TestCall {
    /// The test runtime's function: `render`, `click`, `find`, `read`.
    pub function: String,
    /// Its arguments in order; for a method, the value it is called on first.
    pub args: Vec<Expr>,
    /// Keyword arguments, passed as one object: `{text: "+"}`.
    pub options: Vec<(String, Expr)>,
    /// `render(Counter(start=1))`: what to put on the page, built when the
    /// test runtime asks for it.
    pub view: Option<super::Node>,
    /// Whether the test waits for it: what acts on the page or finds on it
    /// lets the page settle first. A read does not.
    pub waits: bool,
    /// Byte offset of the call, for errors.
    pub at: u32,
}

impl Expr {
    /// The expressions directly inside this one, to change in place.
    pub fn children_mut(&mut self) -> Vec<&mut Expr> {
        match self {
            // A handler runs later, with what is current then.
            Expr::Handler(_) => Vec::new(),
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
            | Expr::Lambda { body: inner, .. }
            | Expr::Function { body: inner, .. }
            | Expr::Walrus { value: inner, .. }
            | Expr::Bind { value: inner, .. } => vec![inner],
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
            Expr::Helper { args, .. } | Expr::Own { args, .. } => args.iter_mut().flatten().collect(),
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
            Expr::Test(call) => {
                let TestCall { args, options, .. } = call.as_mut();
                args.iter_mut().chain(options.iter_mut().map(|(_, value)| value)).collect()
            }
            Expr::Await { value, .. } => vec![value],
            Expr::New { class, args } => {
                let mut found = vec![&mut **class];
                found.extend(args.iter_mut().flatten());
                found
            }
            Expr::Method { target, args, fallback, .. } => {
                let mut found: Vec<&mut Expr> = target.as_deref_mut().into_iter().collect();
                found.extend(args.iter_mut().flatten());
                found.extend(fallback.as_deref_mut());
                found
            }
            Expr::Str(_)
            | Expr::Num(_)
            | Expr::Bool(_)
            | Expr::None
            | Expr::VarRead(_)
            | Expr::SignalRead(_)
            | Expr::PropRead(_) => Vec::new(),
        }
    }

    /// The expressions directly inside this one, to read.
    pub fn children(&self) -> Vec<&Expr> {
        match self {
            // A handler runs later, with what is current then: none of it is read here.
            Expr::Handler(_) => Vec::new(),
            Expr::Concat(parts)
            | Expr::ListConcat(parts)
            | Expr::List(parts)
            | Expr::Logical { operands: parts, .. }
            | Expr::Call { args: parts, .. } => parts.iter().collect(),
            Expr::Compare { left, right, .. } | Expr::Arith { left, right, .. } => vec![left, right],
            Expr::Not(inner)
            | Expr::Truthy(inner)
            | Expr::Neg(inner)
            | Expr::Format { value: inner, .. }
            | Expr::Builtin { arg: inner, .. }
            | Expr::Lambda { body: inner, .. }
            | Expr::Function { body: inner, .. }
            | Expr::Walrus { value: inner, .. }
            | Expr::Bind { value: inner, .. } => vec![inner],
            Expr::Index { base, index } => {
                let mut found = vec![&**base];
                if let Index::Dynamic(index) = index {
                    found.push(index);
                }
                found
            }
            Expr::Slice { base, start, stop, step } => {
                let mut found = vec![&**base];
                found.extend([start, stop, step].into_iter().flatten().map(|part| &**part));
                found
            }
            Expr::Helper { args, .. } | Expr::Own { args, .. } => args.iter().flatten().collect(),
            Expr::Cond { test, then, otherwise } => vec![test, then, otherwise],
            Expr::Dict(entries) => entries
                .iter()
                .map(|entry| match entry {
                    DictEntry::Pair(_, value) | DictEntry::Spread(value) => value,
                })
                .collect(),
            Expr::Comprehension { elt, source, conditions, .. } => {
                let mut found = vec![&**source, &**elt];
                found.extend(conditions.iter());
                found
            }
            Expr::Contains { item, container, .. } => vec![item, container],
            Expr::Test(call) => {
                let TestCall { args, options, .. } = call.as_ref();
                args.iter().chain(options.iter().map(|(_, value)| value)).collect()
            }
            Expr::Await { value, .. } => vec![value],
            Expr::New { class, args } => {
                let mut found = vec![&**class];
                found.extend(args.iter().flatten());
                found
            }
            Expr::Method { target, args, fallback, .. } => {
                let mut found: Vec<&Expr> = target.as_deref().into_iter().collect();
                found.extend(args.iter().flatten());
                found.extend(fallback.as_deref());
                found
            }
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

    pub(super) fn collect_deps(&self, found: &mut Vec<String>) {
        match self {
            // It runs later, as an event handler does: what it reads then is
            // not what the value around it depends on.
            Expr::Handler(_) => {}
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
            Expr::Call { function, args } => {
                // `theme()` changes when the page turns light or dark, and
                // `theme_choice()` when the visitor chooses.
                if matches!(function.as_str(), "theme" | "themeChoice") && !found.iter().any(|existing| existing == "theme") {
                    found.push("theme".into());
                }
                for arg in args {
                    arg.collect_deps(found);
                }
            }
            // A function of the component's own may read any of its values.
            Expr::Own { name, args } => {
                if !found.iter().any(|existing| existing == name) {
                    found.push(name.clone());
                }
                for arg in args.iter().flatten() {
                    arg.collect_deps(found);
                }
            }
            // A helper cannot read state, so what it depends on is its
            // arguments, and `theme()` if it reads it.
            Expr::Helper { args, theme, .. } => {
                if *theme && !found.iter().any(|existing| existing == "theme") {
                    found.push("theme".into());
                }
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
            Expr::Lambda { body, .. } | Expr::Function { body, .. } => body.collect_deps(found),
            Expr::Test(call) => {
                for value in call.args.iter().chain(call.options.iter().map(|(_, value)| value)) {
                    value.collect_deps(found);
                }
            }
            Expr::Await { value, .. } | Expr::Walrus { value, .. } | Expr::Bind { value, .. } => {
                value.collect_deps(found)
            }
            Expr::New { class, args } => {
                class.collect_deps(found);
                for arg in args.iter().flatten() {
                    arg.collect_deps(found);
                }
            }
            Expr::Method { target, args, fallback, .. } => {
                if let Some(target) = target {
                    target.collect_deps(found);
                }
                for arg in args.iter().flatten() {
                    arg.collect_deps(found);
                }
                if let Some(fallback) = fallback {
                    fallback.collect_deps(found);
                }
            }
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

    /// Whether a test waits somewhere in this expression, so its JavaScript
    /// is awaited.
    pub fn waits(&self) -> bool {
        match self {
            Expr::Test(call) if call.waits => true,
            Expr::Await { .. } => true,
            other => other.children().into_iter().any(Expr::waits),
        }
    }
}

/// One entry of a dict literal.
#[derive(Debug, Clone, PartialEq)]
pub enum DictEntry {
    /// `"key": value`. Keys are string literals.
    Pair(String, Expr),
    /// `**other`.
    Spread(Expr),
}

/// A subscript index.
#[derive(Debug, Clone, PartialEq)]
pub enum Index {
    /// `value["key"]`: a missing key raises KeyError, as in Python.
    Key(String),
    /// `value[0]`, `value[-1]`: a position past the end raises IndexError.
    Position(i64),
    /// A field the compiler knows is there, such as a class attribute: read
    /// with no check.
    Field(String),
    /// A position the compiler knows is there, such as a part of a loop's
    /// row: read with no check.
    Part(i64),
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
