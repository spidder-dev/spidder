//! Compile errors, reported in Python terms.
//!
//! Every error carries a byte offset into the original `.py` source so the
//! caller can resolve a line and column. A compiler for Python developers that
//! reports WASM addresses is unusable, so offsets are mandatory, not optional.

use ruff_text_size::TextSize;

/// A compile error with a source location.
#[derive(Debug, Clone, thiserror::Error)]
#[error("{kind}")]
pub struct CompileError {
    pub kind: ErrorKind,
    /// Byte offset into the source where the problem starts.
    pub offset: TextSize,
}

impl CompileError {
    pub fn new(kind: ErrorKind, offset: TextSize) -> Self {
        Self { kind, offset }
    }

    /// Resolve this error to a 1-based line and column in `source`.
    pub fn line_col(&self, source: &str) -> (usize, usize) {
        let offset = usize::from(self.offset).min(source.len());
        let consumed = &source[..offset];
        let line = consumed.matches('\n').count() + 1;
        let column = match consumed.rfind('\n') {
            Some(index) => offset - index,
            None => offset + 1,
        };
        (line, column)
    }

    /// Render a human-readable report with the offending line underlined.
    pub fn report(&self, source: &str, filename: &str) -> String {
        let (line, column) = self.line_col(source);
        let text = source.lines().nth(line - 1).unwrap_or("");
        let gutter = format!("{line}");
        let pad = " ".repeat(gutter.len());
        format!(
            "error: {kind}\n  --> {filename}:{line}:{column}\n{pad} |\n{gutter} | {text}\n{pad} | {caret}^",
            kind = self.kind,
            caret = " ".repeat(column.saturating_sub(1)),
        )
    }
}

/// What went wrong.
///
/// Each variant names the Python construct involved and, where useful, the
/// supported alternative — the message is the developer's whole experience of
/// the error.
#[derive(Debug, Clone, thiserror::Error)]
pub enum ErrorKind {
    #[error("could not parse Python: {0}")]
    Syntax(String),

    #[error("`@component` must decorate a function, found a {found}")]
    ComponentNotFunction { found: &'static str },

    #[error("component `{name}` must end with a `return`, returning its view")]
    MissingReturn { name: String },

    #[error("unsupported element `{tag}` (supported: {supported})")]
    UnknownElement { tag: String, supported: String },

    #[error("unsupported expression in a view: {found}")]
    UnsupportedExpr { found: &'static str },

    #[error("`state()` takes exactly one initial value, found {found}")]
    StateArity { found: usize },

    #[error(
        "`state()` must be unpacked into a value and a setter, \
         e.g. `count, set_count = state(0)`"
    )]
    StateBinding,

    #[error("`{name}` is not defined in this component")]
    UnknownName { name: String },

    #[error(
        "event handler `{event}` must be a lambda calling a state setter, \
         e.g. `on_click=lambda: set_count(count + 1)`"
    )]
    UnsupportedHandler { event: String },

    #[error("`{setter}` is not a state setter declared in this component")]
    UnknownSetter { setter: String },

    #[error("statement not supported in a component body: {found}")]
    UnsupportedStatement { found: &'static str },

    #[error("no `@component` function found in this file")]
    NoComponent,

    #[error(
        "`{target}.{method}(...)` changes the value in place, so the UI never hears \
         about it. Build a new value and pass it to the setter instead: {hint}"
    )]
    Mutation { target: String, method: String, hint: String },

    #[error(
        "`key=` only applies to the element a list comprehension produces, \
         e.g. `[li(t[\"text\"], key=t[\"id\"]) for t in todos]`"
    )]
    KeyOutsideList,

    #[error(
        "a list key must be computed from the row's item alone, so it stays \
         stable while other state changes"
    )]
    KeyReadsState,

    #[error(
        "each row of a list must be a single element or text, found {found}. \
         Wrap it in an element, e.g. `li(...)`"
    )]
    RowRoot { found: &'static str },

    #[error("unsupported comprehension: {found}")]
    ComprehensionShape { found: &'static str },

    #[error("can only concatenate a list to a list (Python raises TypeError here too)")]
    MixedConcat,

    #[error("unsupported index: {found}. Use a literal, e.g. `item[\"name\"]` or `items[0]`")]
    UnsupportedIndex { found: &'static str },

    #[error("`{name}()` is not supported. Supported builtins: len, list, reversed, sorted")]
    UnsupportedCall { name: String },
}
