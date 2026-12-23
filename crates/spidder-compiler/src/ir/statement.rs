//! Statements: the body of a helper function, and of the functions a
//! component's body makes (its own `def`s, and its blocks).
//!
//! A helper is plain Python that runs each time it is called, so it may
//! branch, loop, catch errors and build up a list or dict of its own.

use super::{Action, Expr};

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
    /// the parts. `source` is already a list. `otherwise` is the loop's
    /// `else`, run unless a `break` left it; a loop with one has a `label`,
    /// which its own `break`s name.
    For { var: String, unpack: Vec<String>, source: Expr, body: Vec<Statement>, otherwise: Vec<Statement>, label: Option<u32> },
    /// `while test:`, with an `else` as a `for` has.
    While { test: Expr, body: Vec<Statement>, otherwise: Vec<Statement>, label: Option<u32> },
    /// `break`, naming the loop's label when the loop has an `else`.
    Break(Option<u32>),
    Continue,
    /// `return value`; falling off the end returns `None`, as in Python.
    Return(Expr),
    /// `log_event(name)`: a JavaScript function called for what it does.
    Call(Expr),
    /// In a function a component defines, `set_count(count + 1)` and the
    /// other calls a handler makes.
    Action(Action),
    /// A change to a list or dict this function made itself, `target`
    /// being the read of its name.
    Change { target: Expr, change: Change },
    /// `try: ... except ...: ... finally: ...`.
    /// `otherwise` is its `else`, run when the body raised nothing, with
    /// a `label` to leave it by from an `except`.
    Try { body: Vec<Statement>, handlers: Vec<Except>, finally: Vec<Statement>, otherwise: Vec<Statement>, label: Option<u32> },
    /// `raise ValueError("...")`, or a bare `raise` inside an `except`,
    /// which raises the error being handled again (`None`).
    Raise(Option<Raised>),
    /// In a test, where the next statement is, as a byte offset: a failure
    /// is reported there.
    At(u32),
    /// `def inner(x): ...` inside a helper: a function set to the local
    /// `name`, with its parameters and their defaults, its own locals and
    /// its statements. It reads the helper's locals as they are when it
    /// runs, and sets those it declares `nonlocal`.
    Function { name: String, params: Vec<(String, Option<Expr>)>, locals: Vec<String>, body: Vec<Statement> },
    /// `yield value`: the helper is a generator, and gives this next.
    Yield(Expr),
    /// `yield from items`: each of them, in turn.
    YieldFrom(Expr),
    /// Statements that are one in the Python, written one after another:
    /// a `match`, its subject then its cases.
    Block(Vec<Statement>),
    /// `assert test, message`, in a test file.
    Assert { check: Assertion, message: Option<Expr> },
    /// `with Timer() as t: ...`: `manager`'s `__enter__` is set to `name`,
    /// then the body runs, then its `__exit__`, told of an error the body
    /// raised, which it stops by returning a true value. `id` names its
    /// JavaScript locals.
    With { manager: Expr, name: Option<String>, body: Vec<Statement>, id: u32 },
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
    /// `self.count = 0` or `stack.limit = 5`: an attribute of an object
    /// the function may change.
    SetAttr { name: String, value: Expr },
}

impl Statement {
    /// Whether these statements yield, anywhere: they are a generator's.
    pub fn yields(statements: &[Statement]) -> bool {
        statements.iter().any(|statement| {
            matches!(statement, Statement::Yield(_) | Statement::YieldFrom(_))
                || statement.blocks().into_iter().any(|block| Statement::yields(block))
        })
    }

    /// Whether a `break` in these statements leaves the loop labelled `label`.
    pub fn breaks_to(statements: &[Statement], label: u32) -> bool {
        statements.iter().any(|statement| {
            matches!(statement, Statement::Break(Some(target)) if *target == label)
                || statement.blocks().into_iter().any(|block| Statement::breaks_to(block, label))
        })
    }

    /// Every expression these statements evaluate, those of the statements
    /// inside them (and of functions they define) too.
    pub fn exprs(statements: &[Statement]) -> Vec<&Expr> {
        let mut found = Vec::new();
        for statement in statements {
            statement.own_exprs(&mut found);
            for block in statement.blocks() {
                found.extend(Statement::exprs(block));
            }
            if let Statement::Function { body, .. } = statement {
                found.extend(Statement::exprs(body));
            }
        }
        found
    }

    /// The expressions this statement evaluates itself.
    pub(crate) fn own_exprs<'s>(&'s self, found: &mut Vec<&'s Expr>) {
        match self {
            Statement::Assign { value, .. } | Statement::Unpack { value, .. } => found.push(value),
            Statement::If { test, .. } | Statement::While { test, .. } => found.push(test),
            Statement::For { source, .. } => found.push(source),
            Statement::Return(value) | Statement::Call(value) | Statement::Yield(value) | Statement::YieldFrom(value) => {
                found.push(value)
            }
            Statement::Action(action) => found.extend(action.exprs()),
            Statement::Change { target, change } => {
                found.push(target);
                match change {
                    Change::Append(value)
                    | Change::Extend(value)
                    | Change::Remove(value)
                    | Change::Update(value)
                    | Change::Subtract(value)
                    | Change::Add(value)
                    | Change::Discard(value)
                    | Change::SetRemove(value)
                    | Change::SetUpdate(value)
                    | Change::DeleteItem(value)
                    | Change::SetAttr { value, .. } => found.push(value),
                    Change::Insert(at, value) | Change::SetItem { at, value } => {
                        found.push(at);
                        found.push(value);
                    }
                    Change::Pop { at, .. } => found.extend(at.as_ref()),
                    Change::Clear => {}
                }
            }
            Statement::Raise(Some(raised)) => found.push(&raised.message),
            Statement::Function { params, .. } => found.extend(params.iter().filter_map(|(_, default)| default.as_ref())),
            Statement::Assert { check, message } => {
                match check {
                    Assertion::Truthy(value) => found.push(value),
                    Assertion::Compare { left, right, .. } => {
                        found.push(left);
                        found.push(right);
                    }
                }
                found.extend(message.as_ref());
            }
            Statement::With { manager, .. } => found.push(manager),
            Statement::Mark(_)
            | Statement::At(_)
            | Statement::Break(_)
            | Statement::Continue
            | Statement::Raise(None)
            | Statement::Try { .. }
            | Statement::Block(_) => {}
        }
    }

    /// The statements directly inside this one.
    pub fn blocks(&self) -> Vec<&Vec<Statement>> {
        match self {
            Statement::If { then, otherwise, .. } => vec![then, otherwise],
            Statement::For { body, otherwise, .. } | Statement::While { body, otherwise, .. } => vec![body, otherwise],
            Statement::Block(statements) | Statement::With { body: statements, .. } => vec![statements],
            Statement::Try { body, handlers, finally, otherwise, .. } => {
                let mut blocks = vec![body, otherwise];
                blocks.extend(handlers.iter().map(|handler| &handler.body));
                blocks.push(finally);
                blocks
            }
            _ => Vec::new(),
        }
    }
}
