//! ComponentIR — the compiler's internal representation of a UI component.
//!
//! This is the stable contract between the analyser (which reads Python) and
//! the code generator (which emits JS today, WASM later). Keeping emission out
//! of this module is what makes the V1 -> V2 target swap a one-stage change.

/// A reactive value declared via `state(initial)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Signal {
    /// Variable name bound to the value, e.g. `count`.
    pub name: String,
    /// Variable name bound to the setter, e.g. `set_count`.
    pub setter: String,
    /// Initial value, as a JS literal expression.
    pub initial: Expr,
}

/// An expression in a component body.
///
/// Deliberately small: V1 supports literals, signal reads, string
/// concatenation, f-strings, comparisons and boolean logic. Anything else is
/// rejected with a clear error rather than silently miscompiled.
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
    /// A read of a signal, e.g. `count`. Reads are what create subscriptions.
    SignalRead(String),
    /// A read of a plain (non-reactive) local or prop.
    VarRead(String),
    /// Concatenation of parts, from `+` or an f-string.
    Concat(Vec<Expr>),
    /// A comparison, e.g. `count > 0`.
    Compare { left: Box<Expr>, op: CompareOp, right: Box<Expr> },
    /// `not value`.
    Not(Box<Expr>),
    /// `a and b` / `a or b`, over two or more operands.
    Logical { op: LogicalOp, operands: Vec<Expr> },
    /// `then if test else otherwise`, in value position (e.g. a handler
    /// argument). In child position the same syntax becomes `Node::Show`.
    Cond { test: Box<Expr>, then: Box<Expr>, otherwise: Box<Expr> },
}

/// A comparison operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareOp {
    Eq,
    NotEq,
    Lt,
    LtE,
    Gt,
    GtE,
    /// `is`. Our values are primitives or `None`, so identity is `===`.
    Is,
    IsNot,
}

impl CompareOp {
    /// The equivalent JavaScript operator.
    ///
    /// Python `==` becomes `===` so `0 == ""` does not become true in the
    /// output when it is false in the source.
    pub fn as_js(self) -> &'static str {
        match self {
            CompareOp::Eq => "===",
            CompareOp::NotEq => "!==",
            CompareOp::Lt => "<",
            CompareOp::LtE => "<=",
            CompareOp::Gt => ">",
            CompareOp::GtE => ">=",
            CompareOp::Is => "===",
            CompareOp::IsNot => "!==",
        }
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
    /// Signals this expression reads, in order of first appearance.
    ///
    /// This is the dependency set the generated effect subscribes to, and the
    /// reason the runtime needs no dependency arrays.
    pub fn dependencies(&self) -> Vec<String> {
        let mut found = Vec::new();
        self.collect_deps(&mut found);
        found
    }

    fn collect_deps(&self, found: &mut Vec<String>) {
        match self {
            Expr::SignalRead(name) => {
                if !found.iter().any(|existing| existing == name) {
                    found.push(name.clone());
                }
            }
            Expr::Concat(parts) | Expr::Logical { operands: parts, .. } => {
                for part in parts {
                    part.collect_deps(found);
                }
            }
            Expr::Compare { left, right, .. } => {
                left.collect_deps(found);
                right.collect_deps(found);
            }
            Expr::Not(inner) => inner.collect_deps(found),
            Expr::Cond { test, then, otherwise } => {
                test.collect_deps(found);
                then.collect_deps(found);
                otherwise.collect_deps(found);
            }
            _ => {}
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

/// An event handler, e.g. `on_click=lambda: set_count(count + 1)`.
#[derive(Debug, Clone, PartialEq)]
pub struct Handler {
    /// DOM event name, e.g. `click`.
    pub event: String,
    /// Setter being called.
    pub setter: String,
    /// Argument passed to the setter.
    pub arg: Expr,
}

/// A node in the component's view tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Element {
        /// HTML tag, e.g. `div`.
        tag: String,
        /// Tailwind utility classes, applied once at construction.
        class_name: Option<String>,
        /// Static attributes such as `placeholder`.
        attrs: Vec<(String, String)>,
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
        test: Expr,
        then: Option<Box<Node>>,
        otherwise: Option<Box<Node>>,
    },
}

/// A fully analysed component, ready for code generation.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentIR {
    pub name: String,
    pub signals: Vec<Signal>,
    pub root: Node,
}
