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
/// concatenation and f-strings. Anything else is rejected with a clear error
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
    /// A read of a signal, e.g. `count`. Reads are what create subscriptions.
    SignalRead(String),
    /// A read of a plain (non-reactive) local or prop.
    VarRead(String),
    /// Concatenation of parts, from `+` or an f-string.
    Concat(Vec<Expr>),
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
            Expr::Concat(parts) => {
                for part in parts {
                    part.collect_deps(found);
                }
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
}

/// A fully analysed component, ready for code generation.
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentIR {
    pub name: String,
    pub signals: Vec<Signal>,
    pub root: Node,
}
