//! Statements: the body of a helper function.
//!
//! A component's body runs once and holds no statements of its own; a helper
//! is plain Python that runs each time it is called, so it may branch, loop,
//! catch errors and build up a list or dict of its own.

use super::Expr;

/// One statement in a helper's body, with its Python meaning decided.
#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    /// Where the next statement is in the Python, for the source map.
    Mark(u32),
    /// `total = 0`, and `total += x` read as `total = total + x`.
    Assign { target: String, value: Expr },
    /// `a, b = b, a + b`: every value is computed before any name is set.
    /// When the right side is written out with as many values as names,
    /// `value` is that `Expr::List` and `written_out` is true; otherwise it
    /// is one value, unpacked at run time and checked for length.
    Unpack { targets: Vec<String>, value: Expr, written_out: bool },
    /// `if test: ... elif ...: ... else: ...`, an `elif` being an `if`
    /// alone in `otherwise`.
    If { test: Expr, then: Vec<Statement>, otherwise: Vec<Statement> },
    /// `for item in source:`, or `for i, item in ...` when `unpack` names
    /// the parts. `source` is already a list.
    For { var: String, unpack: Vec<String>, source: Expr, body: Vec<Statement> },
    /// `while test:`.
    While { test: Expr, body: Vec<Statement> },
    Break,
    Continue,
    /// `return value`; falling off the end returns `None`, as in Python.
    Return(Expr),
    /// `log_event(name)`: a JavaScript function called for what it does.
    Call(Expr),
    /// A change to a list or dict this function made itself, `target`
    /// being the read of its name.
    Change { target: Expr, change: Change },
    /// `try: ... except ...: ... finally: ...`.
    Try { body: Vec<Statement>, handlers: Vec<Except>, finally: Vec<Statement> },
    /// `raise ValueError("...")`, or a bare `raise` inside an `except`,
    /// which raises the error being handled again (`None`).
    Raise(Option<Raised>),
    /// In a test, where the next statement is, as a byte offset: a failure
    /// is reported there.
    At(u32),
    /// `assert test, message`, in a test file.
    Assert { check: Assertion, message: Option<Expr> },
}

/// What an `assert` checks.
#[derive(Debug, Clone, PartialEq)]
pub enum Assertion {
    /// `assert value`: Python's truthiness.
    Truthy(Expr),
    /// `assert left == right`, and the other comparisons: each side is
    /// worked out once, and both are shown if it fails. `test` reads them
    /// as `$left` and `$right`.
    Compare { left: Expr, right: Expr, op: &'static str, test: Expr },
}

/// An error raised by `raise`: its Python name and its message.
#[derive(Debug, Clone, PartialEq)]
pub struct Raised {
    pub name: String,
    pub message: Expr,
}

/// One `except` clause.
#[derive(Debug, Clone, PartialEq)]
pub struct Except {
    /// The error names it catches; empty for a bare `except:`.
    pub catches: Vec<String>,
    /// `except ValueError as e`: `e`, which holds the error's message.
    pub name: Option<String>,
    pub body: Vec<Statement>,
}

/// A change to a list or dict the function made, as Python's methods and
/// item assignment make it.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    /// `items.append(x)`.
    Append(Expr),
    /// `items.extend(more)`.
    Extend(Expr),
    /// `items.insert(i, x)`.
    Insert(Expr, Expr),
    /// `items.pop()`, `items.pop(i)` or `d.pop(key)`, the value dropped.
    Pop { dict: bool, at: Option<Expr> },
    /// `items.remove(x)`.
    Remove(Expr),
    /// `items.clear()` or `d.clear()`.
    Clear,
    /// `d.update(other)`.
    Update(Expr),
    /// `counts.subtract(other)`, on a Counter.
    Subtract(Expr),
    /// `tags.add(x)`, on a set.
    Add(Expr),
    /// `tags.discard(x)`, on a set: gone if it was there.
    Discard(Expr),
    /// `tags.remove(x)`, on a set: a KeyError if it was not there.
    SetRemove(Expr),
    /// `tags.update(more)`, on a set.
    SetUpdate(Expr),
    /// `items[i] = x` or `d[key] = x`.
    SetItem { at: Expr, value: Expr },
    /// `del items[i]` or `del d[key]`.
    DeleteItem(Expr),
}

impl Statement {
    /// The statements directly inside this one.
    pub fn blocks(&self) -> Vec<&Vec<Statement>> {
        match self {
            Statement::If { then, otherwise, .. } => vec![then, otherwise],
            Statement::For { body, .. } | Statement::While { body, .. } => vec![body],
            Statement::Try { body, handlers, finally } => {
                let mut blocks = vec![body];
                blocks.extend(handlers.iter().map(|handler| &handler.body));
                blocks.push(finally);
                blocks
            }
            _ => Vec::new(),
        }
    }
}
