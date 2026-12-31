//! A helper function's body: Python statements, scoped as Python scopes them.
//!
//! Every name a function assigns anywhere is local to the whole function, so
//! reading it before it is certainly set raises `UnboundLocalError`. The
//! analyser follows which names are certainly set at each point (`Flow`),
//! and guards the reads that might not be, so the error is Python's.
//!
//! A helper may change a list or dict it made itself (`rows = []`, then
//! `rows.append(row)`), but never one it was given: Python would change the
//! caller's value too, and a value passed in may be a component's live value,
//! which only its setter may change.

use std::collections::{BTreeMap, BTreeSet};

use super::errors::{copy_of, ASYNC_DEF, AWAIT};
use super::expr::arith_op;
use super::*;
use crate::ir::{Assertion, Change, Except, Raised, Statement};

/// The errors `raise` and `except` can name. The runtime's `pyCatches`
/// knows which is a kind of which (a `KeyError` is a `LookupError`).
pub(super) const ERRORS: &[&str] = &[
    "Exception",
    "ArithmeticError",
    "LookupError",
    "ValueError",
    "TypeError",
    "KeyError",
    "IndexError",
    "ZeroDivisionError",
    "OverflowError",
    "RuntimeError",
    "NotImplementedError",
    "NameError",
    "UnboundLocalError",
    "AssertionError",
    "StopIteration",
];

/// A list or dict a helper made itself, so it may change it in place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Made {
    List,
    Dict,
    Set,
    /// An object of one of the app's classes: `stack = Stack()`.
    Object,
    /// `queue = deque()`: a list that adds and takes at either end.
    Deque,
}

impl Made {
    fn describe(self) -> &'static str {
        match self {
            Made::List => "list",
            Made::Dict => "dict",
            Made::Set => "set",
            Made::Object => "object",
            Made::Deque => "deque",
        }
    }
}

/// The changes a made list or dict accepts: method, fewest and most arguments.
const LIST_CHANGES: &[(&str, usize, usize)] = &[
    ("append", 1, 1),
    ("extend", 1, 1),
    ("insert", 2, 2),
    ("pop", 0, 1),
    ("remove", 1, 1),
    ("clear", 0, 0),
    ("sort", 0, 0),
    ("reverse", 0, 0),
];
const DICT_CHANGES: &[(&str, usize, usize)] = &[
    ("update", 1, 1),
    ("pop", 1, 2),
    ("clear", 0, 0),
    ("subtract", 1, 1),
    ("setdefault", 1, 2),
    ("popitem", 0, 0),
];
const SET_CHANGES: &[(&str, usize, usize)] =
    &[("add", 1, 1), ("discard", 1, 1), ("remove", 1, 1), ("update", 1, 1), ("clear", 0, 0)];
const DEQUE_CHANGES: &[(&str, usize, usize)] = &[
    ("append", 1, 1),
    ("appendleft", 1, 1),
    ("extend", 1, 1),
    ("extendleft", 1, 1),
    ("pop", 0, 0),
    ("popleft", 0, 0),
    ("insert", 2, 2),
    ("remove", 1, 1),
    ("rotate", 0, 1),
    ("reverse", 0, 0),
    ("clear", 0, 0),
];

/// A component block, read: its locals, its statements, and the names
/// certainly set at its end.
pub(super) struct BlockRead {
    pub(super) locals: Vec<String>,
    pub(super) statements: Vec<Statement>,
    pub(super) certain: BTreeSet<String>,
}

/// What is known about the body being read.
pub(super) struct Body {
    /// Every name the body assigns: its local variables.
    pub(super) locals: Vec<String>,
    /// The locals whose every assignment makes a new list, or a new dict.
    made: BTreeMap<String, Made>,
    /// Of those, the dicts whose every value is new too, so a value in one
    /// may be changed: `groups[key].append(x)`.
    deep: BTreeSet<String>,
    /// The loops the statement read is inside, innermost last: each one's
    /// label, when it has an `else`. And how many `except` clauses.
    loops: Vec<Option<u32>>,
    /// Labels given out so far, for loops with an `else`.
    pub(super) labels: u32,
    excepts: usize,
    /// Whether it is a test's body, whose statements say where they are.
    test: bool,
}

/// Whether a point in the body can be reached, and which locals are
/// certainly set there.
#[derive(Debug, Clone)]
pub(super) struct Flow {
    /// False after `return`, `raise`, `break` or `continue`.
    reachable: bool,
    pub(super) assigned: BTreeSet<String>,
}

impl Flow {
    /// Where two paths meet: a name is certainly set if it is set on every
    /// path that can reach here.
    pub(super) fn join(a: Flow, b: Flow) -> Flow {
        match (a.reachable, b.reachable) {
            (true, false) | (false, false) => a,
            (false, true) => b,
            (true, true) => Flow {
                reachable: true,
                assigned: a.assigned.intersection(&b.assigned).cloned().collect(),
            },
        }
    }
}

type Found = Result<Statement, CompileError>;

/// A generator kept in a name would be a list here, read as often as
/// wanted, where Python's is used up by the first loop over it.
const KEPT_GENERATOR: &str =
    "a generator expression kept in a name: spidder makes its whole list at once, so write a list comprehension, `[...]`";

/// A loop's body, its `else`, and the label a `break` leaves both by.
type LoopParts = (Vec<Statement>, Vec<Statement>, Option<u32>);

impl<'a> Analyser<'a> {
    /// Read a helper's body. Its parameters are already in scope; its locals
    /// are put in scope here, before any statement is read, as Python does.
    /// Returns the locals and the statements.
    pub(super) fn helper_body(
        mut self,
        func: &ast::StmtFunctionDef,
        params: &[String],
    ) -> Result<(Vec<String>, Vec<Statement>), CompileError> {
        let mut locals = Vec::new();
        bound_names(&func.body, &mut locals);
        walrus_names(&func.body, &mut locals);
        locals.retain(|name| !params.contains(name));
        // `nonlocal x` and `global X`: names of an outer scope, set from here.
        let mut outer = Vec::new();
        declared_outer(&func.body, &mut outer);
        locals.retain(|name| !outer.contains(name));
        let mut defined = Vec::new();
        nested_defs(&func.body, &mut defined);
        let recorders = if self.in_test { self.recorders(&func.body) } else { Vec::new() };
        for name in &locals {
            let kind = if recorders.contains(name) {
                LocalKind::Recorder
            } else if defined.iter().any(|def| def.name.as_str() == name) {
                LocalKind::Function
            } else {
                LocalKind::Value
            };
            self.locals.push((name.clone(), kind));
        }
        // A function defined inside: its parameters, its defaults read here.
        for def in &defined {
            let params = signature::helper_params(def, &self)?;
            self.nested.push((def.name.to_string(), std::rc::Rc::new(params)));
        }
        self.assignable = self.locals.len();
        // `counts = Counter(words)` and `d = dict(pairs)` make a dict too;
        // `stack = Stack()` an object.
        let makes = |call: &ast::ExprCall| {
            if self.library_function(call).is_some_and(|function| function.runtime == "pyColDeque") {
                return Some(Made::Deque);
            }
            if self.library_function(call).is_some_and(|function| function.runtime.starts_with("pyCol"))
                || (matches!(call.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "dict")
                    && !self.builtin_yields("dict"))
            {
                return Some(Made::Dict);
            }
            self.made_by_class(call)
        };
        let made = made_here(&func.body, &locals, &makes);
        // What each local holds wherever it is read, for `xs[0]`: `.split()`
        // makes a list too, though not one the helper may change. A name a
        // function inside sets with `nonlocal`, or `:=` sets, may hold anything.
        let shapes = |call: &ast::ExprCall| match call.func.as_ref() {
            PyExpr::Attribute(attribute) if matches!(attribute.attr.as_str(), "split" | "rsplit" | "splitlines") => {
                Some(Made::List)
            }
            _ => makes(call),
        };
        let mut rebound = Vec::new();
        nonlocal_names(&func.body, &mut rebound);
        walrus_names(&func.body, &mut rebound);
        let kinds_here: Vec<(String, Kind)> = made_here(&func.body, &locals, &shapes)
            .into_iter()
            .filter(|(name, _)| !rebound.contains(name))
            .filter_map(|(name, made)| match made {
                Made::List => Some((name, Kind::List)),
                Made::Dict => Some((name, Kind::Dict)),
                Made::Set => Some((name, Kind::Set)),
                Made::Object | Made::Deque => None,
            })
            .collect();
        let deep = deep_owned(&func.body, &made);
        let typed = self.typed_names(func, &made);
        self.typed.extend(typed);
        // A value of its own a helper may change where a value is read:
        // `return stack.pop()`.
        self.owned = made.iter().map(|(name, made)| (name.clone(), *made)).collect();
        self.kinds_here = kinds_here;
        let settable: Vec<String> = locals.iter().filter(|name| !rebound.contains(name)).cloned().collect();
        let scope: Vec<String> = locals.iter().chain(params).cloned().collect();
        self.floats_here = self.float_locals(&func.body, &settable, &scope);
        self.hinted.extend(func.parameters.iter_non_variadic_params().map(|param| {
            let hint = param.parameter.annotation.as_deref();
            (param.parameter.name.to_string(), hint.map_or(Kind::Unknown, signature::annotation_kind))
        }));
        self.in_helper = true;
        let mut body = Body { locals, made, deep, loops: Vec::new(), labels: 0, excepts: 0, test: self.in_test };
        let mut flow = Flow { reachable: true, assigned: BTreeSet::new() };
        // A docstring first is documentation, not a statement.
        let statements = match func.body.split_first() {
            Some((Stmt::Expr(first), rest)) if matches!(first.value.as_ref(), PyExpr::StringLiteral(_)) => {
                self.block(rest, &mut body, &mut flow)?
            }
            _ => self.block(&func.body, &mut body, &mut flow)?,
        };
        Ok((body.locals, statements))
    }

    /// A block of a component's body (an `if`, a loop, a `try`, ...) read
    /// as a function's statements. `locals` are the names it sets or
    /// changes; `inputs` those of them that hold a value coming in (the
    /// block's parameters), each with what it is when the block may change
    /// it (a copy, then). Returns its locals (with any the reading added,
    /// such as a `match`'s subject), its statements, and the names certainly
    /// set at the end.
    pub(super) fn component_block(
        &self,
        stmts: &[Stmt],
        locals: &[String],
        inputs: &[(String, Expr, Option<Made>)],
    ) -> Result<BlockRead, CompileError> {
        let mut inner = self.clone();
        inner.in_block = true;
        for name in locals {
            inner.locals.push((name.clone(), LocalKind::Value));
        }
        inner.assignable = inner.locals.len();
        let makes = |call: &ast::ExprCall| {
            if inner.library_function(call).is_some_and(|function| function.runtime == "pyColDeque") {
                return Some(Made::Deque);
            }
            if inner.library_function(call).is_some_and(|function| function.runtime.starts_with("pyCol"))
                || (matches!(call.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "dict")
                    && !inner.builtin_yields("dict"))
            {
                return Some(Made::Dict);
            }
            inner.made_by_class(call)
        };
        let mut assigned = Vec::new();
        bound_names(stmts, &mut assigned);
        let mut made = made_here(stmts, locals, &makes);
        // A value it only changes is its own copy.
        for (name, _, input) in inputs {
            if let Some(input) = input
                && !assigned.contains(name)
            {
                made.insert(name.clone(), *input);
            }
        }
        let deep = deep_owned(stmts, &made);
        inner.owned = made.iter().map(|(name, made)| (name.clone(), *made)).collect();
        let mut body = Body { locals: locals.to_vec(), made, deep, loops: Vec::new(), labels: 0, excepts: 0, test: false };
        let mut flow = Flow { reachable: true, assigned: inputs.iter().map(|(name, _, _)| name.clone()).collect() };
        let statements = inner.block(stmts, &mut body, &mut flow)?;
        Ok(BlockRead { locals: body.locals, statements, certain: flow.assigned })
    }

    pub(super) fn block(&self, stmts: &[Stmt], body: &mut Body, flow: &mut Flow) -> Result<Vec<Statement>, CompileError> {
        let mut out = Vec::new();
        for stmt in stmts {
            if let Some(statement) = self.statement(stmt, body, flow)? {
                out.push(Statement::Mark(stmt.range().start().to_u32()));
                // A test says where it is, so a failure is reported there.
                if body.test {
                    out.push(Statement::At(stmt.range().start().to_u32()));
                }
                out.push(statement);
            }
        }
        Ok(out)
    }

    fn statement(&self, stmt: &Stmt, body: &mut Body, flow: &mut Flow) -> Result<Option<Statement>, CompileError> {
        let at = stmt.range().start();
        let bad = |found: &'static str| Err(CompileError::new(ErrorKind::HelperStatement { found }, at));
        let statement = match stmt {
            // `...`, as `pass`: an abstract method's body.
            Stmt::Pass(_) => return Ok(None),
            Stmt::Expr(line) if matches!(line.value.as_ref(), PyExpr::EllipsisLiteral(_)) => return Ok(None),
            // `yield x` and `yield from xs`: the helper is a generator.
            Stmt::Expr(line) if matches!(line.value.as_ref(), PyExpr::Yield(_) | PyExpr::YieldFrom(_)) => {
                if body.test {
                    return bad("`yield` in a test");
                }
                match line.value.as_ref() {
                    PyExpr::Yield(item) => {
                        let value = item.value.as_deref().map(|value| self.value(value, body, flow)).transpose()?;
                        Statement::Yield(value.unwrap_or(Expr::None))
                    }
                    PyExpr::YieldFrom(from) => Statement::YieldFrom(self.value(&from.value, body, flow)?),
                    _ => unreachable!("checked"),
                }
            }
            Stmt::Expr(line) => self.change_call(&line.value, body, flow)?,
            Stmt::Assign(assign) => self.assign(assign, body, flow)?,
            Stmt::AnnAssign(assign) => match (assign.target.as_ref(), assign.value.as_deref()) {
                (PyExpr::Name(target), Some(value)) => {
                    if matches!(value, PyExpr::Generator(_)) {
                        return bad(KEPT_GENERATOR);
                    }
                    let value = self.value(value, body, flow)?;
                    flow.assigned.insert(target.id.to_string());
                    Statement::Assign { target: target.id.to_string(), value }
                }
                // `total: int` declares a local and sets nothing, as in Python.
                (PyExpr::Name(_), None) => return Ok(None),
                _ => return bad("an annotated assignment to anything but one name"),
            },
            Stmt::AugAssign(aug) => self.aug_assign(aug, body, flow)?,
            Stmt::If(stmt_if) => self.if_chain(&stmt_if.test, &stmt_if.body, &stmt_if.elif_else_clauses, body, flow)?,
            Stmt::For(stmt_for) => self.for_loop(stmt_for, body, flow)?,
            Stmt::While(stmt_while) => {
                let test = self.test(&stmt_while.test, body, flow)?;
                let (statements, otherwise, label) =
                    self.loop_body(&stmt_while.body, &stmt_while.orelse, body, flow, flow)?;
                Statement::While { test, body: statements, otherwise, label }
            }
            Stmt::Break(_) | Stmt::Continue(_) => {
                let Some(&label) = body.loops.last() else {
                    return bad("`break` or `continue` outside a loop");
                };
                flow.reachable = false;
                if matches!(stmt, Stmt::Break(_)) { Statement::Break(label) } else { Statement::Continue }
            }
            Stmt::Return(ret) => {
                let value = match ret.value.as_deref() {
                    Some(value) => self.value(value, body, flow)?,
                    None => Expr::None,
                };
                flow.reachable = false;
                Statement::Return(value)
            }
            Stmt::Raise(raise) => self.raise(raise, body, flow)?,
            Stmt::Try(stmt_try) => self.try_statement(stmt_try, body, flow)?,
            Stmt::Delete(delete) => {
                let [PyExpr::Subscript(subscript)] = delete.targets.as_slice() else {
                    return bad("this `del`: delete one item, `del counts[key]`");
                };
                let what = format!("del {}[...]", name_of(&subscript.value));
                let (target, _) = self.made_target(&subscript.value, what, None, body, flow)?;
                let at = self.value(&subscript.slice, body, flow)?;
                Statement::Change { target, change: Change::DeleteItem(at) }
            }
            Stmt::FunctionDef(def) => {
                if def.is_async {
                    return bad(ASYNC_DEF);
                }
                if !def.decorator_list.is_empty() {
                    return bad("a decorator on a function inside a function");
                }
                let name = def.name.to_string();
                let params = self.nested_function(&name).expect("every def inside is registered");
                let mut inner = self.clone();
                inner.nested_def = true;
                for param in params.iter() {
                    inner.locals.push((param.name.clone(), LocalKind::Value));
                }
                let names: Vec<String> = params.iter().map(|param| param.name.clone()).collect();
                let (locals, statements) = inner.helper_body(def, &names)?;
                flow.assigned.insert(name.clone());
                let params = params.iter().map(|param| (param.name.clone(), param.default.clone())).collect();
                Statement::Function { name, params, locals, body: statements }
            }
            // Their names were taken off the locals: what remains is to check them.
            Stmt::Nonlocal(nonlocal) => {
                for name in &nonlocal.names {
                    if !matches!(self.local(name.as_str()), Some(LocalKind::Value | LocalKind::Function)) {
                        return Err(CompileError::new(
                            ErrorKind::HelperStatement { found: "a `nonlocal` name no function around it has: set it there first" },
                            name.range().start(),
                        ));
                    }
                }
                return Ok(None);
            }
            Stmt::ClassDef(_) => return bad("a class"),
            Stmt::Import(_) | Stmt::ImportFrom(_) => return bad("an import: import at the top of the file"),
            // A constant of this file, checked where the file's constants are.
            Stmt::Global(_) => return Ok(None),
            Stmt::With(with) => self.with_block(with, body, flow)?,
            Stmt::Match(stmt_match) => self.match_statement(stmt_match, body, flow)?,
            Stmt::Assert(assert) if self.in_test => {
                let check = match assert.test.as_ref() {
                    // `assert a == b`: both sides shown if it fails.
                    PyExpr::Compare(compare) if compare.ops.len() == 1 => {
                        let left = self.value(&compare.operands[0], body, flow)?;
                        let right = self.value(&compare.operands[1], body, flow)?;
                        self.assertion_check(compare.ops[0], left, right)
                    }
                    other => Assertion::Truthy(self.value(other, body, flow)?),
                };
                let message = assert.msg.as_deref().map(|message| self.value(message, body, flow)).transpose()?;
                self.assertion(check, message)
            }
            // Outside a test, Python's `assert`: an `AssertionError` with the
            // message, if any, when the test is false.
            Stmt::Assert(assert) => {
                let test = self.test(&assert.test, body, flow)?;
                let message = match assert.msg.as_deref() {
                    Some(message) => Expr::Call { function: "str".into(), args: vec![self.value(message, body, flow)?] },
                    None => Expr::Str(String::new()),
                };
                let raise = Statement::Raise(Some(Raised { name: "AssertionError".into(), message }));
                Statement::If { test: Expr::Not(Box::new(test)), then: vec![raise], otherwise: Vec::new() }
            }
            _ => return bad("this statement"),
        };
        Ok(Some(statement))
    }

    // --- Values -----------------------------------------------------------

    /// An expression, with each read of a local that might not be set yet
    /// guarded, so it raises `UnboundLocalError` as Python does.
    pub(super) fn value(&self, expr: &PyExpr, body: &Body, flow: &Flow) -> Result<Expr, CompileError> {
        let value = self.expr(expr)?;
        testing::check_waits(&value)?;
        Ok(self.guarded(value, body, flow))
    }

    /// The test of an `if` or `while`, with Python's truthiness.
    pub(super) fn test(&self, expr: &PyExpr, body: &Body, flow: &Flow) -> Result<Expr, CompileError> {
        // `self.condition`, so `if on_done:` tests a callback prop.
        let test = self.condition(expr)?;
        testing::check_waits(&test)?;
        Ok(self.guarded(test, body, flow))
    }

    fn guarded(&self, mut value: Expr, body: &Body, flow: &Flow) -> Expr {
        let unsure: BTreeSet<&str> =
            body.locals.iter().map(String::as_str).filter(|name| !flow.assigned.contains(*name)).collect();
        if !unsure.is_empty() {
            guard(&mut value, &unsure);
        }
        value
    }

    // --- Assignment -------------------------------------------------------

    fn assign(&self, assign: &ast::StmtAssign, body: &mut Body, flow: &mut Flow) -> Found {
        let at = assign.range().start();
        let bad = |found: &'static str| Err(CompileError::new(ErrorKind::HelperStatement { found }, at));
        let [target] = assign.targets.as_slice() else {
            return bad("a chained assignment (`a = b = 0`): assign each name on its own line");
        };
        match target {
            PyExpr::Name(name) => {
                if matches!(assign.value.as_ref(), PyExpr::Generator(_)) {
                    return bad(KEPT_GENERATOR);
                }
                let value = self.value(&assign.value, body, flow)?;
                // `step = step + 1`: reads the new local before it is set.
                if unbound_read(&value, name.id.as_str()) {
                    self.state_made_local(name.id.as_str(), None, body, flow, at)?;
                }
                flow.assigned.insert(name.id.to_string());
                Ok(Statement::Assign { target: name.id.to_string(), value })
            }
            PyExpr::Tuple(ast::ExprTuple { elts, .. }) | PyExpr::List(ast::ExprList { elts, .. }) => {
                let Some(targets) = names(elts) else {
                    // `a, (b, c) = ...` or `first, *rest = ...`.
                    let Some(Target::Shaped(targets, shape)) = targets::target(target) else {
                        return bad("this unpacking: unpack into names, `a, b = ...` or `first, *rest = ...`");
                    };
                    let value = self.value(&assign.value, body, flow)?;
                    let value = Expr::Call { function: "pyDestructure".into(), args: vec![value, shape] };
                    flow.assigned.extend(targets.iter().cloned());
                    return Ok(Statement::Unpack { targets, value, written_out: true });
                };
                let written = match assign.value.as_ref() {
                    PyExpr::Tuple(ast::ExprTuple { elts, .. }) | PyExpr::List(ast::ExprList { elts, .. })
                        if !elts.iter().any(|elt| matches!(elt, PyExpr::Starred(_))) =>
                    {
                        Some(elts)
                    }
                    _ => None,
                };
                let (value, written_out) = match written {
                    Some(values) => {
                        let values =
                            values.iter().map(|value| self.value(value, body, flow)).collect::<Result<Vec<_>, _>>()?;
                        let exact = values.len() == targets.len();
                        (Expr::List(values), exact)
                    }
                    None => (self.value(&assign.value, body, flow)?, false),
                };
                flow.assigned.extend(targets.iter().cloned());
                Ok(Statement::Unpack { targets, value, written_out })
            }
            PyExpr::Subscript(subscript) => {
                let what = format!("{}[...] = ...", name_of(&subscript.value));
                let (target, _) = self.made_target(&subscript.value, what, None, body, flow)?;
                let value = self.value(&assign.value, body, flow)?;
                let at = self.value(&subscript.slice, body, flow)?;
                Ok(Statement::Change { target, change: Change::SetItem { at, value } })
            }
            PyExpr::Attribute(attribute) => {
                let value = self.value(&assign.value, body, flow)?;
                self.set_attr(attribute, value, body, flow)
            }
            _ => bad("an assignment to this target: assign to a name"),
        }
    }

    /// `total += x` is `total = total + x`; `counts[key] += 1` changes the
    /// item of a dict or list the function made.
    fn aug_assign(&self, aug: &ast::StmtAugAssign, body: &mut Body, flow: &mut Flow) -> Found {
        let at = aug.range().start();
        let combine = |left: Expr, right: Expr| -> Result<Expr, CompileError> {
            match aug.op {
                ast::Operator::Add => self.addition(vec![left, right], at),
                op => match arith_op(op) {
                    Some(op) => Ok(Expr::Arith { op, left: Box::new(left), right: Box::new(right) }),
                    None => Err(CompileError::new(
                        ErrorKind::HelperStatement { found: "this operator in `x op= y` (it can be + - * / // % **)" },
                        at,
                    )),
                },
            }
        };
        match aug.target.as_ref() {
            PyExpr::Name(name) => {
                self.state_made_local(name.id.as_str(), Some((aug.op, &aug.value)), body, flow, at)?;
                let current = self.value(&aug.target, body, flow)?;
                let value = combine(current, self.value(&aug.value, body, flow)?)?;
                flow.assigned.insert(name.id.to_string());
                Ok(Statement::Assign { target: name.id.to_string(), value })
            }
            PyExpr::Subscript(subscript) => {
                let what = format!("{}[...] += ...", name_of(&subscript.value));
                let (target, _) = self.made_target(&subscript.value, what, None, body, flow)?;
                let at = self.value(&subscript.slice, body, flow)?;
                // Read as `d[key]` with a key known only at run time, which
                // raises KeyError for a missing key, as Python's `+=` does.
                let current = Expr::Index { base: Box::new(target.clone()), index: Index::Dynamic(Box::new(at.clone())) };
                let value = combine(current, self.value(&aug.value, body, flow)?)?;
                Ok(Statement::Change { target, change: Change::SetItem { at, value } })
            }
            // `self.count += 1`: the attribute set anew.
            PyExpr::Attribute(attribute) => {
                let current = self.value(&aug.target, body, flow)?;
                let value = combine(current, self.value(&aug.value, body, flow)?)?;
                self.set_attr(attribute, value, body, flow)
            }
            _ => Err(CompileError::new(ErrorKind::HelperStatement { found: "an `op=` to this target" }, at)),
        }
    }

    /// `step += 1` in a function of a component's, where `step` is its
    /// state: assigning `step` anywhere makes it a local of the function, so
    /// reading it there before it is set raises `UnboundLocalError` when the
    /// function runs. Said when the app compiles, with the setter to call.
    /// A local of its own name that is already set is left alone.
    /// Whether `name`, read in a component's own function, is the
    /// component's state (or shared state) with a setter to call: not a local
    /// of the function, nor data a request sets.
    fn state_with_setter(&self, name: &str, body: &Body) -> bool {
        if body.locals.iter().any(|local| local == name) || body.made.contains_key(name) {
            return false;
        }
        let Some(signal) = self.signals.iter().rev().find(|signal| signal.name == name) else {
            return false;
        };
        let usual = format!("set_{name}");
        !signal.setter.is_empty()
            || (matches!(signal.origin, Origin::Shared) && self.signals.iter().any(|other| other.setter == usual))
    }

    /// The error for a state changed in place by `what` (`draft[...] = ...`,
    /// `del draft[...]`, `shuffle(draft)`): the new value to pass its setter.
    fn state_changed_in_place(&self, name: &str, what: String) -> ErrorKind {
        let signal = self.signals.iter().rev().find(|signal| signal.name == name);
        let setter = signal
            .map(|signal| signal.setter.clone())
            .filter(|setter| !setter.is_empty())
            .unwrap_or_else(|| format!("set_{name}"));
        let list = signal.is_some_and(|signal| self.kind(&signal.initial) == Kind::List);
        let new = if what.starts_with("shuffle(") {
            format!("random.sample({name}, len({name}))")
        } else if what.starts_with("del ") {
            if list {
                format!("{name}[:i] + {name}[i + 1:]")
            } else {
                format!("{{k: v for k, v in {name}.items() if k != key}}")
            }
        } else if what.contains("+=") {
            if list {
                format!("{name}[:i] + [{name}[i] + value] + {name}[i + 1:]")
            } else {
                format!("{{**{name}, key: {name}[key] + value}}")
            }
        } else if list {
            format!("{name}[:i] + [value] + {name}[i + 1:]")
        } else {
            format!("{{**{name}, key: value}}")
        };
        ErrorKind::StateChangedInPlace { what, target: name.to_string(), hint: format!("`{setter}({new})`") }
    }

    fn state_made_local(
        &self,
        name: &str,
        change: Option<(ast::Operator, &PyExpr)>,
        body: &Body,
        flow: &Flow,
        at: TextSize,
    ) -> Result<(), CompileError> {
        if flow.assigned.contains(name) || !body.locals.iter().any(|local| local == name) {
            return Ok(());
        }
        // The component's own names come after shared state's: the last one counts.
        let Some(signal) = self.signals.iter().rev().find(|signal| signal.name == name) else {
            return Ok(());
        };
        // Shared state's setter is a name of its own: `set_cart`, by custom.
        let shared = matches!(signal.origin, Origin::Shared);
        let setter = if !signal.setter.is_empty() {
            Some(signal.setter.clone())
        } else {
            let usual = format!("set_{name}");
            (shared && self.signals.iter().any(|other| other.setter == usual)).then_some(usual)
        };
        // The value added, shown when it is short: `1`, or a name.
        let shown = |value: &PyExpr| match value {
            PyExpr::NumberLiteral(number) => match &number.value {
                ast::Number::Int(int) => int.to_string(),
                ast::Number::Float(float) => format!("{float:?}"),
                ast::Number::Complex { .. } => "...".to_string(),
            },
            PyExpr::Name(other) => other.id.to_string(),
            _ => "...".to_string(),
        };
        let (written, new) = match change {
            Some((op, value)) => {
                let value = shown(value);
                (format!("{name} {}= {value}", op.as_str()), format!("{name} {} {value}", op.as_str()))
            }
            None => (format!("{name} = ..."), "...".to_string()),
        };
        let kind = if shared { "shared state" } else { "state" };
        let fix = match setter {
            Some(setter) => format!("`{name}` is {kind}: to change it, call its setter, `{setter}({new})`"),
            None if shared => format!("`{name}` is shared state: to change it, call its setter"),
            None => format!("`{name}` is set by its request: give this local a name of its own"),
        };
        Err(CompileError::new(ErrorKind::StateMadeLocal { name: name.to_string(), written, fix }, at))
    }

    /// `items.append(x)` and the other changes, on a list or dict this
    /// function made. Any other line on its own computes a value and drops it.
    fn change_call(&self, line: &PyExpr, body: &mut Body, flow: &mut Flow) -> Found {
        let at = line.range().start();
        let drops = || {
            Err(CompileError::new(
                ErrorKind::HelperStatement {
                    found: "a line that computes a value and drops it: assign it, or return it",
                },
                at,
            ))
        };
        if matches!(line, PyExpr::Await(_)) {
            let found = if body.test { "`await`: a test waits by itself, so call it without" } else { AWAIT };
            return Err(CompileError::new(ErrorKind::HelperStatement { found }, at));
        }
        let PyExpr::Call(call) = line else { return drops() };
        // `requests.post(url)`: not in the browser.
        if let Some(error) = self.import_error(&call.func) {
            return Err(error);
        }
        // `put("/api/x")` on a line of its own in a handler or a helper.
        if let Some(error) = self.request_misplaced(call) {
            return Err(error);
        }
        // `set_account(...)` in a helper: only a component sets shared state.
        if let PyExpr::Name(callee) = call.func.as_ref()
            && self.local(callee.id.as_str()).is_none()
            && self.definition(callee.id.as_str()).is_some_and(|definition| matches!(definition.defines, Defines::SharedSetter))
            && !self.signals.iter().any(|signal| signal.setter == callee.id.as_str())
        {
            return Err(CompileError::new(ErrorKind::SharedSetOutsideComponent { setter: callee.id.to_string() }, at));
        }
        if call_to(line, "page_title").is_some() && self.spidders("page_title") {
            return Err(CompileError::new(ErrorKind::PageTitleNotInBody, at));
        }
        // `after(5, ...)` in a handler, or under an `if` in the body: the
        // component's lifetime starts and stops it, so it is on a line of the body.
        if let PyExpr::Name(callee) = call.func.as_ref() {
            let name = callee.id.as_str();
            if LIFECYCLE.contains(&name) && self.spidders(name) {
                return Err(CompileError::new(ErrorKind::LifecycleNotInBody { name: name.to_string(), fix: lifecycle_fix(name) }, at));
            }
        }
        // `time.sleep(1)`: no page waits.
        if self.is_sleep(call) {
            return Err(sleep_error(at));
        }
        // In a function the component defines, `set_count(0)` and the other
        // calls a handler makes; never in a block, which works out values.
        if (self.own_function.is_some() || self.in_block) && self.acts(call) {
            let Some(function) = &self.own_function else {
                return Err(CompileError::new(ErrorKind::ActionInBody, at));
            };
            return Ok(Statement::Action(self.action(function, line, at)?));
        }
        // `fmt(x)` on a line of its own: a function the component defines.
        if matches!(call.func.as_ref(), PyExpr::Name(name) if self.own_fn(name.id.as_str()).is_some()) {
            return Ok(Statement::Call(self.value(line, body, flow)?));
        }
        // A JavaScript function, called for what it does; in a test, the test
        // runtime: `click(button)`, or `screen.find(...)` to say it is there.
        if let Some(function) = self.js_of(call) {
            // Its result is dropped, so it needs no return type.
            let value = self.js_call(call, function)?;
            testing::check_waits(&value)?;
            return Ok(Statement::Call(self.guarded(value, body, flow)));
        }
        if self.is_testing_call(line) {
            return Ok(Statement::Call(self.value(line, body, flow)?));
        }
        // `check(order)` or `bump()`: a helper, or a function defined inside
        // this one, called for what it does: it may raise, print or set a
        // `nonlocal`.
        let own_function =
            matches!(call.func.as_ref(), PyExpr::Name(name) if self.nested_function(name.id.as_str()).is_some());
        if own_function || self.helper_of(call).is_some() {
            return Ok(Statement::Call(self.value(line, body, flow)?));
        }
        // `print(...)`, called for what it writes to the console.
        if matches!(call.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "print")
            && !self.builtin_yields("print")
        {
            return Ok(Statement::Call(self.value(line, body, flow)?));
        }
        // `random.seed(42)`, and `random.shuffle(cards)` on a list this function made.
        match self.library_function(call).map(|function| function.runtime) {
            Some("pyRandomSeed") => return Ok(Statement::Call(self.value(line, body, flow)?)),
            Some("pyRandomShuffle") => return self.shuffle(call, body, flow),
            _ => {}
        }
        // `setattr(stack, "limit", 5)`, on an object it may change.
        if matches!(call.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "setattr" && !self.builtin_yields("setattr")) {
            return self.setattr_call(call, body, flow);
        }
        let PyExpr::Attribute(attribute) = call.func.as_ref() else { return drops() };
        let method = attribute.attr.as_str();
        // `stack.push(x)`: a method of one of the app's classes, called for
        // what it does.
        if self.object_method(call).is_some() {
            return Ok(Statement::Call(self.value(line, body, flow)?));
        }
        if !MUTATORS.contains(&method) {
            return drops();
        }
        // `lines.append(3)` in a `def` handler, on the component's state:
        // the same words as in a lambda, which say to call its setter.
        if let PyExpr::Name(name) = attribute.value.as_ref()
            && self.own_function.is_some()
            && self.state_with_setter(name.id.as_str(), body)
            && let Some(err) = self.mutation_error(call)
        {
            return Err(err);
        }
        if let PyExpr::Name(name) = attribute.value.as_ref()
            && !body.made.contains_key(name.id.as_str())
        {
            return Err(self.changed_outside(name.id.as_str(), call));
        }
        let what = format!("{}.{method}()", name_of(&attribute.value));
        let hint = match method {
            "add" | "discard" => Made::Set,
            "update" | "subtract" => Made::Dict,
            "appendleft" | "popleft" | "extendleft" | "rotate" => Made::Deque,
            _ => Made::List,
        };
        let (target, made) = self.made_target(&attribute.value, what, Some(hint), body, flow)?;

        let table = match made {
            Made::List => LIST_CHANGES,
            Made::Dict => DICT_CHANGES,
            Made::Set => SET_CHANGES,
            Made::Deque => DEQUE_CHANGES,
            Made::Object => return Ok(Statement::Call(self.value(line, body, flow)?)),
        };
        let Some(&(_, fewest, most)) = table.iter().find(|(name, ..)| *name == method) else {
            let supported = match made {
                Made::List => "append, extend, insert, pop, remove, clear, sort, reverse",
                Made::Dict => "update, pop, setdefault, popitem, clear, and a Counter's subtract",
                Made::Set => "add, discard, remove, update, clear",
                Made::Deque => "append, appendleft, extend, extendleft, pop, popleft, insert, remove, rotate, reverse, clear",
                Made::Object => unreachable!("an object's methods are its own"),
            };
            return Err(CompileError::new(
                ErrorKind::UnsupportedChange { method: method.to_string(), kind: made.describe(), supported },
                at,
            ));
        };
        // `HelperArguments` adds the `()` itself.
        let called = format!("{}.{method}", name_of(&attribute.value));
        let problem = |problem: String| CompileError::new(ErrorKind::HelperArguments { name: called.clone(), problem }, at);
        // `rows.sort(key=len, reverse=True)`: in place, as `sorted()` orders.
        if (made, method) == (Made::List, "sort") {
            if !call.arguments.args.is_empty() {
                return Err(problem("takes only `key=` and `reverse=`".into()));
            }
            let bad = |problem: &'static str| CompileError::new(ErrorKind::SortedArgs { problem }, at);
            let mut key = Expr::None;
            let mut reverse = Expr::Bool(false);
            for keyword in &call.arguments.keywords {
                match keyword.arg.as_ref().map(|arg| arg.as_str()) {
                    Some("key") => key = self.guarded(self.key_function(&keyword.value, &bad)?, body, flow),
                    Some("reverse") => reverse = self.value(&keyword.value, body, flow)?,
                    _ => return Err(bad("an argument other than `key=` and `reverse=`")),
                }
            }
            return Ok(Statement::Call(Expr::Call { function: "pySortInPlace".into(), args: vec![target, key, reverse] }));
        }
        if !call.arguments.keywords.is_empty() {
            return Err(problem("takes no keyword arguments".into()));
        }
        let given = call.arguments.args.len();
        if given < fewest || given > most || call.arguments.args.iter().any(|arg| matches!(arg, PyExpr::Starred(_))) {
            let takes = match (fewest, most) {
                (0, 0) => "no arguments".to_string(),
                (low, high) if low == high => format!("{low} argument{}", if low == 1 { "" } else { "s" }),
                (low, high) => format!("{low} to {high} arguments"),
            };
            return Err(problem(format!("takes {takes}, found {given}")));
        }
        let mut args = call
            .arguments
            .args
            .iter()
            .map(|arg| self.value(arg, body, flow))
            .collect::<Result<Vec<_>, _>>()?
            .into_iter();
        let mut next = || args.next().expect("counted");
        // Changes that are calls of the runtime, their value dropped.
        let call = |function: &str, rest: Vec<Expr>| {
            let mut all = vec![target.clone()];
            all.extend(rest);
            Ok(Statement::Call(Expr::Call { function: function.to_string(), args: all }))
        };
        match (made, method) {
            // A deque's changes are its own methods, which keep its `maxlen`.
            (Made::Deque, _) => {
                let args: Vec<Expr> = (0..given).map(|_| next()).collect();
                return call("pyMethod", vec![Expr::Str(method.to_string()), Expr::List(args)]);
            }
            (Made::List, "reverse") => return call("pyReverseInPlace", Vec::new()),
            (Made::Dict, "setdefault") => return call("pySetdefault", (0..given).map(|_| next()).collect()),
            (Made::Dict, "popitem") => return call("pyPopitem", Vec::new()),
            (Made::Dict, "pop") if given == 2 => return call("pyDictPop", vec![next(), next()]),
            _ => {}
        }
        let change = match (made, method) {
            (Made::List, "append") => Change::Append(next()),
            (Made::List, "extend") => Change::Extend(next()),
            (Made::List, "insert") => {
                let position = next();
                Change::Insert(position, next())
            }
            (Made::List, "pop") => Change::Pop { dict: false, at: (given == 1).then(next) },
            (Made::List, "remove") => Change::Remove(next()),
            (Made::Dict, "update") => Change::Update(next()),
            (Made::Dict, "subtract") => Change::Subtract(next()),
            (Made::Dict, "pop") => Change::Pop { dict: true, at: Some(next()) },
            (Made::Set, "add") => Change::Add(next()),
            (Made::Set, "discard") => Change::Discard(next()),
            (Made::Set, "remove") => Change::SetRemove(next()),
            (Made::Set, "update") => Change::SetUpdate(next()),
            (_, "clear") => Change::Clear,
            _ => unreachable!("in the table"),
        };
        Ok(Statement::Change { target, change })
    }

    /// The list or dict a change is made to: a local this function made.
    /// `shuffle(cards)`: in place, so only on a list this function made.
    fn shuffle(&self, call: &ast::ExprCall, body: &mut Body, flow: &mut Flow) -> Found {
        let at = call.range().start();
        let problem = |problem: String| CompileError::new(ErrorKind::HelperArguments { name: "shuffle".into(), problem }, at);
        let [list] = call.arguments.args.as_ref() else {
            return Err(problem(format!("takes 1 argument, found {}", call.arguments.args.len())));
        };
        if !call.arguments.keywords.is_empty() || matches!(list, PyExpr::Starred(_)) {
            return Err(problem("takes the list itself, by position".into()));
        }
        let what = format!("shuffle({})", name_of(list));
        let (target, made) = self.made_target(list, what, Some(Made::List), body, flow)?;
        if made != Made::List {
            return Err(problem(format!("takes a list, and `{}` is a {}", name_of(list), made.describe())));
        }
        Ok(Statement::Call(Expr::Call { function: "pyRandomShuffle".into(), args: vec![target] }))
    }

    /// `stack.pop()`, `counts.setdefault(key, 0)` or `d.popitem()` where a
    /// value is read, on a list or dict the helper made: what the change
    /// gives. A change that gives `None` belongs on a line of its own.
    pub(super) fn owned_change(&self, call: &ast::ExprCall) -> Option<Result<Expr, CompileError>> {
        let PyExpr::Attribute(attribute) = call.func.as_ref() else { return None };
        let method = attribute.attr.as_str();
        let (target, id, made) = match attribute.value.as_ref() {
            // `self.items.pop()`: an attribute its class always gives a new list.
            PyExpr::Attribute(inner) => {
                let made = self.owned_attr(inner)?;
                let target = match self.expr(&attribute.value) {
                    Ok(target) => target,
                    Err(err) => return Some(Err(err)),
                };
                (target, format!("{}.{}", name_of(&inner.value), inner.attr), made)
            }
            PyExpr::Name(name) => {
                let id = name.id.as_str();
                // Not the helper's own when a comprehension's or lambda's name hides it.
                if self.locals.iter().filter(|(local, _)| local == id).count() != 1 {
                    return None;
                }
                let made = self.owned.iter().find(|(owned, _)| owned == id).map(|(_, made)| *made)?;
                (Expr::VarRead(id.to_string()), id.to_string(), made)
            }
            _ => return None,
        };
        if !MUTATORS.contains(&method) || made == Made::Object {
            return None;
        }
        let at = call.range().start();
        let what = format!("{id}.{method}");
        let function = match (made, method) {
            // What a deque's `pop()` and `popleft()` take.
            (Made::Deque, "pop" | "popleft") => ("pyMethod", 0, 0),
            (Made::List, "pop") => ("pyPop", 0, 1),
            (Made::Dict, "pop") => ("pyDictPop", 1, 2),
            (Made::Dict, "setdefault") => ("pySetdefault", 1, 2),
            (Made::Dict, "popitem") => ("pyPopitem", 0, 0),
            _ => {
                return Some(Err(CompileError::new(ErrorKind::ChangeGivesNone { what }, at)));
            }
        };
        let (runtime, fewest, most) = function;
        let given = call.arguments.args.len();
        if !call.arguments.keywords.is_empty() || given < fewest || given > most {
            return Some(Err(CompileError::new(
                ErrorKind::CallArguments { name: format!("{what}()"), fewest, most, given },
                at,
            )));
        }
        let mut args = vec![target];
        if made == Made::Deque {
            args.extend([Expr::Str(method.to_string()), Expr::List(Vec::new())]);
        }
        for arg in call.arguments.args.iter() {
            match self.expr(arg) {
                Ok(arg) => args.push(arg),
                Err(err) => return Some(Err(err)),
            }
        }
        Some(Ok(Expr::Call { function: runtime.to_string(), args }))
    }

    fn made_target(
        &self,
        target: &PyExpr,
        what: String,
        hint: Option<Made>,
        body: &Body,
        flow: &Flow,
    ) -> Result<(Expr, Made), CompileError> {
        // `groups[key]` or `groups.setdefault(key, [])`, of a dict whose
        // every value this function made.
        let inside = match target {
            PyExpr::Subscript(subscript) => Some(subscript.value.as_ref()),
            PyExpr::Call(call) => match call.func.as_ref() {
                PyExpr::Attribute(attribute) if attribute.attr.as_str() == "setdefault" => Some(attribute.value.as_ref()),
                _ => None,
            },
            _ => None,
        };
        if let Some(PyExpr::Name(dict)) = inside
            && body.deep.contains(dict.id.as_str())
        {
            return Ok((self.value(target, body, flow)?, hint.unwrap_or(Made::List)));
        }
        // `self.items`, which its class always gives a new value.
        if let PyExpr::Attribute(attribute) = target
            && let Some(made) = self.owned_attr(attribute)
        {
            return Ok((self.value(target, body, flow)?, made));
        }
        let PyExpr::Name(name) = target else {
            return Err(CompileError::new(
                ErrorKind::HelperStatement {
                    found: "a change to part of a value: change a list or dict this function made, by its name, or a value in a dict it filled with new values only, `groups.setdefault(key, []).append(x)`",
                },
                target.range().start(),
            ));
        };
        let id = name.id.as_str();
        match body.made.get(id) {
            Some(made) => Ok((self.guarded(Expr::VarRead(id.to_string()), body, flow), *made)),
            // `draft[key] = value` in a `def` handler, on the component's
            // state: say to build a new value and call its setter.
            None if self.own_function.is_some() && self.state_with_setter(id, body) => {
                Err(CompileError::new(self.state_changed_in_place(id, what), target.range().start()))
            }
            None => {
                let copy = copy_of(id, self.made_like(id).or(hint));
                Err(CompileError::new(ErrorKind::ChangeOutside { what, target: id.to_string(), copy }, target.range().start()))
            }
        }
    }

    // --- Control flow -----------------------------------------------------

    fn if_chain(
        &self,
        test: &PyExpr,
        then: &[Stmt],
        rest: &[ast::ElifElseClause],
        body: &mut Body,
        flow: &mut Flow,
    ) -> Found {
        let test = self.test(test, body, flow)?;
        let mut then_flow = flow.clone();
        let then = self.block(then, body, &mut then_flow)?;
        let mut else_flow = flow.clone();
        let otherwise = match rest.split_first() {
            None => Vec::new(),
            Some((clause, rest)) => match &clause.test {
                Some(test) => vec![
                    Statement::Mark(clause.range().start().to_u32()),
                    self.if_chain(test, &clause.body, rest, body, &mut else_flow)?,
                ],
                None => self.block(&clause.body, body, &mut else_flow)?,
            },
        };
        *flow = Flow::join(then_flow, else_flow);
        Ok(Statement::If { test, then, otherwise })
    }

    fn for_loop(&self, stmt: &ast::StmtFor, body: &mut Body, flow: &mut Flow) -> Found {
        let at = stmt.range().start();
        let bad = |found: &'static str| Err(CompileError::new(ErrorKind::HelperStatement { found }, at));
        if stmt.is_async {
            return bad("`async for`");
        }
        let (var, unpack, shape) = match target(&stmt.target) {
            Some(Target::Name(name)) => (name, Vec::new(), None),
            Some(Target::Names(names)) => (String::new(), names, None),
            // `for i, (a, b) in ...`: each item taken apart into the names.
            Some(Target::Shaped(names, shape)) => (String::new(), names, Some(shape)),
            None => return bad("this loop target: use a name, or names, `for i, item in ...`"),
        };
        let source = self.expr(&stmt.iter)?;
        testing::check_waits(&source)?;
        let source = match shape {
            Some(shape) => Expr::Call { function: "pyDestructureAll".into(), args: vec![source, shape] },
            None => self.loop_source(source),
        };
        let source = self.guarded(source, body, flow);
        let mut inside = flow.clone();
        if unpack.is_empty() {
            inside.assigned.insert(var.clone());
        }
        inside.assigned.extend(unpack.iter().cloned());
        let (statements, otherwise, label) = self.loop_body(&stmt.body, &stmt.orelse, body, &inside, flow)?;
        Ok(Statement::For { var, unpack, source, body: statements, otherwise, label })
    }

    /// A loop's body, and its `else`, run when the loop ends without a
    /// `break`. `start` is what is certain as the body starts, and `before`
    /// as the loop starts: the loop may run no times, so the `else` is sure
    /// of no more than that. What either sets is not certain after the loop.
    fn loop_body(
        &self,
        stmts: &[Stmt],
        orelse: &[Stmt],
        body: &mut Body,
        start: &Flow,
        before: &Flow,
    ) -> Result<LoopParts, CompileError> {
        let label = if orelse.is_empty() {
            None
        } else {
            body.labels += 1;
            Some(body.labels)
        };
        let mut inside = start.clone();
        body.loops.push(label);
        let statements = self.block(stmts, body, &mut inside);
        body.loops.pop();
        let statements = statements?;
        let mut after = before.clone();
        let otherwise = self.block(orelse, body, &mut after)?;
        Ok((statements, otherwise, label))
    }

    fn raise(&self, raise: &ast::StmtRaise, body: &mut Body, flow: &mut Flow) -> Found {
        let at = raise.range().start();
        let bad = |found: &'static str| Err(CompileError::new(ErrorKind::HelperStatement { found }, at));
        if raise.cause.is_some() {
            return bad("`raise ... from ...`");
        }
        let raised = match raise.exc.as_deref() {
            None if body.excepts == 0 => return bad("a bare `raise` outside an `except`"),
            None => None,
            Some(PyExpr::Name(name)) => {
                Some(Raised { name: self.error_name(name.id.as_str(), at)?, message: Expr::Str(String::new()) })
            }
            Some(PyExpr::Call(call)) => {
                let PyExpr::Name(name) = call.func.as_ref() else {
                    return bad("this `raise`: raise an error by its name, `raise ValueError(\"...\")`");
                };
                let name = self.error_name(name.id.as_str(), at)?;
                if !call.arguments.keywords.is_empty() {
                    return bad("an error with keyword arguments: give it one message");
                }
                // A KeyError shows its key as `repr()` does: `'id'`.
                let shown = if self.is_key_error(&name) { "pyRepr" } else { "str" };
                let message = match call.arguments.args.as_ref() {
                    [] => Expr::Str(String::new()),
                    [message] => Expr::Call { function: shown.into(), args: vec![self.value(message, body, flow)?] },
                    _ => return bad("an error with more than one argument: give it one message"),
                };
                Some(Raised { name, message })
            }
            Some(_) => return bad("this `raise`: raise an error by its name, `raise ValueError(\"...\")`"),
        };
        flow.reachable = false;
        Ok(Statement::Raise(raised))
    }

    /// `with Timer() as t: ...`, or `with suppress(KeyError): ...`, whose
    /// block becomes a `try` that catches those errors and does nothing.
    fn with_block(&self, with: &ast::StmtWith, body: &mut Body, flow: &mut Flow) -> Found {
        let at = with.range().start();
        if with.is_async {
            return Err(CompileError::new(ErrorKind::HelperStatement { found: "`async with`" }, at));
        }
        self.with_items(&with.items, &with.body, body, flow)
    }

    /// The `with` items from the first, each around the rest, as Python
    /// nests them.
    fn with_items(&self, items: &[ast::WithItem], stmts: &[Stmt], body: &mut Body, flow: &mut Flow) -> Found {
        let is_suppress = |item: &ast::WithItem| {
            matches!(&item.context_expr, PyExpr::Call(call) if self.library_function(call).is_some_and(|function| function.runtime == "pySuppress"))
        };
        let Some(split) = items.iter().position(|item| !is_suppress(item)) else {
            return self.suppress_block(items, stmts, body, flow);
        };
        if split > 0 {
            // `with suppress(KeyError), Timer() as t:`: the suppress around the rest.
            let (suppress, rest) = items.split_at(split);
            let inner = self.with_items(rest, stmts, body, &mut flow.clone())?;
            return self.suppressing(suppress, vec![inner]);
        }
        // `with Timer() as t:`: an object with `__enter__` and `__exit__`.
        let (item, rest) = items.split_first().expect("found above");
        let manager = self.value(&item.context_expr, body, flow)?;
        let name = match item.optional_vars.as_deref() {
            None => None,
            Some(PyExpr::Name(name)) => Some(name.id.to_string()),
            Some(other) => {
                return Err(CompileError::new(
                    ErrorKind::HelperStatement { found: "this `with ... as` target: name it, `with Timer() as t:`" },
                    other.range().start(),
                ));
            }
        };
        if let Some(class) = self.object_class(&item.context_expr)
            && (class.method("__enter__").is_none() || class.method("__exit__").is_none())
        {
            return Err(CompileError::new(
                ErrorKind::RecordClass {
                    problem: format!("`{}` is used in `with`, so needs `__enter__(self)` and `__exit__(self, exc_type, exc, tb)`", class.name),
                },
                item.context_expr.range().start(),
            ));
        }
        let mut inside = flow.clone();
        if let Some(name) = &name {
            inside.assigned.insert(name.clone());
        }
        let statements = if rest.is_empty() {
            self.block(stmts, body, &mut inside)?
        } else {
            vec![self.with_items(rest, stmts, body, &mut inside)?]
        };
        // An error may stop the block on any line, and `__exit__` may stop
        // the error: only what was set before it is certain after it.
        if let Some(name) = &name {
            flow.assigned.insert(name.clone());
        }
        body.labels += 1;
        Ok(Statement::With { manager, name, body: statements, id: body.labels })
    }

    /// `with suppress(KeyError, ValueError): ...`.
    fn suppress_block(&self, items: &[ast::WithItem], stmts: &[Stmt], body: &mut Body, flow: &mut Flow) -> Found {
        let mut inside = flow.clone();
        let statements = self.block(stmts, body, &mut inside)?;
        if self.suppressed(items)?.is_empty() {
            // `suppress()` stops nothing.
            *flow = inside;
            return Ok(Statement::Block(statements));
        }
        self.suppressing(items, statements)
    }

    /// The statements as a `try` that stops the errors the items name.
    fn suppressing(&self, items: &[ast::WithItem], statements: Vec<Statement>) -> Found {
        let catches = self.suppressed(items)?;
        if catches.is_empty() {
            return Ok(Statement::Block(statements));
        }
        let handler = Except { catches, name: None, body: Vec::new() };
        Ok(Statement::Try { body: statements, handlers: vec![handler], finally: Vec::new(), otherwise: Vec::new(), label: None })
    }

    /// The errors `suppress(...)` items stop.
    fn suppressed(&self, items: &[ast::WithItem]) -> Result<Vec<String>, CompileError> {
        let mut catches = Vec::new();
        for item in items {
            let PyExpr::Call(suppress) = &item.context_expr else { unreachable!("a suppress call") };
            let at = item.range().start();
            let bad = |found: &'static str| Err(CompileError::new(ErrorKind::HelperStatement { found }, at));
            if item.optional_vars.is_some() {
                return bad("`with suppress(...) as ...`: it gives nothing to name");
            }
            for error in suppress.arguments.args.iter() {
                match error {
                    _ if self.library_error(error).is_some() => {
                        catches.push(self.library_error(error).expect("checked").to_string());
                    }
                    PyExpr::Name(name) => catches.push(self.error_name(name.id.as_str(), error.range().start())?),
                    other => {
                        return Err(CompileError::new(
                            ErrorKind::HelperStatement { found: "this error in `suppress(...)`: name it, `suppress(KeyError)`" },
                            other.range().start(),
                        ));
                    }
                }
            }
        }
        Ok(catches)
    }

    fn try_statement(&self, stmt: &ast::StmtTry, body: &mut Body, flow: &mut Flow) -> Found {
        let at = stmt.range().start();
        let bad = |found: &'static str| Err(CompileError::new(ErrorKind::HelperStatement { found }, at));
        if stmt.is_star {
            return bad("`except*`");
        }
        let before = flow.clone();
        let mut after = flow.clone();
        let try_body = self.block(&stmt.body, body, &mut after)?;
        // `else`: after the body, when it raised nothing.
        let label = if stmt.orelse.is_empty() {
            None
        } else {
            body.labels += 1;
            Some(body.labels)
        };
        let otherwise = self.block(&stmt.orelse, body, &mut after)?;

        let mut handlers = Vec::new();
        for (index, handler) in stmt.handlers.iter().enumerate() {
            let ast::ExceptHandler::ExceptHandler(handler) = handler;
            let here = handler.range().start();
            let catches = match handler.type_.as_deref() {
                None if index + 1 < stmt.handlers.len() => {
                    return Err(CompileError::new(
                        ErrorKind::HelperStatement { found: "a bare `except:` before another `except`: it must be last" },
                        here,
                    ));
                }
                None => Vec::new(),
                // `except json.JSONDecodeError:`.
                Some(caught) if self.library_error(caught).is_some() => {
                    vec![self.library_error(caught).expect("checked").to_string()]
                }
                Some(PyExpr::Name(name)) => vec![self.error_name(name.id.as_str(), here)?],
                Some(PyExpr::Tuple(tuple)) => tuple
                    .elts
                    .iter()
                    .map(|elt| match elt {
                        _ if self.library_error(elt).is_some() => Ok(self.library_error(elt).expect("checked").to_string()),
                        PyExpr::Name(name) => self.error_name(name.id.as_str(), elt.range().start()),
                        other => Err(CompileError::new(
                            ErrorKind::HelperStatement { found: "this `except`: name the errors, `except (KeyError, ValueError):`" },
                            other.range().start(),
                        )),
                    })
                    .collect::<Result<_, _>>()?,
                Some(other) => {
                    return Err(CompileError::new(
                        ErrorKind::HelperStatement { found: "this `except`: name the error, `except ValueError:`" },
                        other.range().start(),
                    ));
                }
            };
            // The error may come from any line of the `try`, so only what was
            // set before it is certain here.
            let mut inside = before.clone();
            let name = handler.name.as_ref().map(|name| name.to_string());
            if let Some(name) = &name {
                inside.assigned.insert(name.clone());
            }
            body.excepts += 1;
            let statements = self.block(&handler.body, body, &mut inside);
            body.excepts -= 1;
            after = Flow::join(after, inside);
            handlers.push(Except { catches, name, body: statements? });
        }

        let finally = if stmt.finalbody.is_empty() {
            Vec::new()
        } else {
            let mut inside = before;
            let statements = self.block(&stmt.finalbody, body, &mut inside)?;
            if inside.reachable {
                after.assigned.extend(inside.assigned);
            } else {
                after.reachable = false;
            }
            statements
        };
        *flow = after;
        Ok(Statement::Try { body: try_body, handlers, finally, otherwise, label })
    }
}

impl Analyser<'_> {
    /// Whether the error `name` is a KeyError, or an error class of the
    /// app's that is a kind of one.
    fn is_key_error(&self, name: &str) -> bool {
        if name == "KeyError" {
            return true;
        }
        let mut class = self.classes_by_name(name);
        while let Some(found) = class {
            if found.parent_error.as_deref() == Some("KeyError") {
                return true;
            }
            class = found.base.clone();
        }
        false
    }

    /// An error name `raise` and `except` accept: Python's, or an error
    /// class of the app's, by the name it was defined with.
    pub(super) fn error_name(&self, name: &str, at: TextSize) -> Result<String, CompileError> {
        if let Some(class) = self.class_named(name) {
            if class.form == super::classes::Form::Error {
                return Ok(class.name.clone());
            }
            return Err(CompileError::new(
                ErrorKind::RecordClass { problem: format!("`{name}` is raised, but is not an error: inherit from one, `class {name}(Exception)`") },
                at,
            ));
        }
        if ERRORS.contains(&name) {
            Ok(name.to_string())
        } else {
            Err(CompileError::new(ErrorKind::UnknownError { name: name.to_string(), supported: ERRORS.join(", ") }, at))
        }
    }
}

/// The name a change is made to, for its error message.
fn name_of(target: &PyExpr) -> String {
    match target {
        PyExpr::Name(name) => name.id.to_string(),
        _ => "...".to_string(),
    }
}

/// The names in `a, b`, if every part is a name.
fn names(elts: &[PyExpr]) -> Option<Vec<String>> {
    elts.iter()
        .map(|elt| match elt {
            PyExpr::Name(name) => Some(name.id.to_string()),
            _ => None,
        })
        .collect()
}

/// Every name the statements assign, in order of first appearance: the
/// function's local variables, as Python decides them.
pub(super) fn bound_names(stmts: &[Stmt], out: &mut Vec<String>) {
    fn add(name: &str, out: &mut Vec<String>) {
        if !out.iter().any(|known| known == name) {
            out.push(name.to_string());
        }
    }
    fn targets<'t>(target: &'t PyExpr, found: &mut Vec<&'t str>) {
        match target {
            PyExpr::Name(name) => found.push(name.id.as_str()),
            PyExpr::Tuple(ast::ExprTuple { elts, .. }) | PyExpr::List(ast::ExprList { elts, .. }) => {
                for elt in elts {
                    targets(elt, found);
                }
            }
            PyExpr::Starred(starred) => targets(&starred.value, found),
            _ => {}
        }
    }
    for stmt in stmts {
        let mut found = Vec::new();
        match stmt {
            Stmt::Assign(assign) => assign.targets.iter().for_each(|target| targets(target, &mut found)),
            Stmt::AnnAssign(assign) => targets(&assign.target, &mut found),
            Stmt::AugAssign(aug) => targets(&aug.target, &mut found),
            Stmt::For(stmt_for) => targets(&stmt_for.target, &mut found),
            Stmt::FunctionDef(def) => found.push(def.name.as_str()),
            Stmt::With(with) => {
                for item in &with.items {
                    if let Some(name) = &item.optional_vars {
                        targets(name, &mut found);
                    }
                }
            }
            _ => {}
        }
        for name in found {
            add(name, out);
        }
        match stmt {
            Stmt::With(with) => bound_names(&with.body, out),
            Stmt::If(stmt_if) => {
                bound_names(&stmt_if.body, out);
                for clause in &stmt_if.elif_else_clauses {
                    bound_names(&clause.body, out);
                }
            }
            Stmt::For(stmt_for) => {
                bound_names(&stmt_for.body, out);
                bound_names(&stmt_for.orelse, out);
            }
            Stmt::While(stmt_while) => {
                bound_names(&stmt_while.body, out);
                bound_names(&stmt_while.orelse, out);
            }
            Stmt::Match(stmt_match) => {
                for case in &stmt_match.cases {
                    let mut captured = Vec::new();
                    pattern_names(&case.pattern, &mut captured);
                    for name in captured {
                        add(&name, out);
                    }
                    bound_names(&case.body, out);
                }
            }
            Stmt::Try(stmt_try) => {
                bound_names(&stmt_try.body, out);
                for handler in &stmt_try.handlers {
                    let ast::ExceptHandler::ExceptHandler(handler) = handler;
                    if let Some(name) = &handler.name {
                        add(name.as_str(), out);
                    }
                    bound_names(&handler.body, out);
                }
                bound_names(&stmt_try.finalbody, out);
            }
            _ => {}
        }
    }
}

/// How a helper's statement sets a name, for `float_locals`.
enum Setting<'t> {
    /// `x = value` or `x: float = value`.
    To(&'t PyExpr),
    /// `x += value`: a float stays a float.
    Changed,
    /// A loop's, a `with`'s or an `except`'s name, an unpacking, a `def`:
    /// anything.
    Other,
}

/// Every place `stmts` set a name, outside the functions they define.
fn settings<'t>(stmts: &'t [Stmt], out: &mut Vec<(String, Setting<'t>)>) {
    for stmt in stmts {
        let mut other = Vec::new();
        match stmt {
            Stmt::Assign(assign) if assign.targets.iter().all(|target| matches!(target, PyExpr::Name(_))) => {
                for target in &assign.targets {
                    let PyExpr::Name(name) = target else { unreachable!("checked") };
                    out.push((name.id.to_string(), Setting::To(&assign.value)));
                }
            }
            Stmt::Assign(assign) => assign.targets.iter().for_each(|target| collect_names(target, &mut other)),
            Stmt::AnnAssign(assign) => match (assign.target.as_ref(), assign.value.as_deref()) {
                (PyExpr::Name(name), Some(value)) => out.push((name.id.to_string(), Setting::To(value))),
                (target, Some(_)) => collect_names(target, &mut other),
                _ => {}
            },
            Stmt::AugAssign(aug) => match aug.target.as_ref() {
                PyExpr::Name(name) => out.push((name.id.to_string(), Setting::Changed)),
                target => collect_names(target, &mut other),
            },
            Stmt::For(stmt_for) => collect_names(&stmt_for.target, &mut other),
            Stmt::With(with) => {
                for item in &with.items {
                    if let Some(target) = &item.optional_vars {
                        collect_names(target, &mut other);
                    }
                }
            }
            Stmt::FunctionDef(def) => other.push(def.name.to_string()),
            Stmt::ClassDef(class) => other.push(class.name.to_string()),
            Stmt::Try(stmt_try) => {
                for handler in &stmt_try.handlers {
                    let ast::ExceptHandler::ExceptHandler(handler) = handler;
                    if let Some(name) = &handler.name {
                        other.push(name.to_string());
                    }
                }
            }
            Stmt::Match(stmt_match) => {
                for case in &stmt_match.cases {
                    pattern_names(&case.pattern, &mut other);
                }
            }
            _ => {}
        }
        out.extend(other.into_iter().map(|name| (name, Setting::Other)));
        for block in nested_blocks(stmt) {
            settings(block, out);
        }
    }
}

impl Analyser<'_> {
    /// A helper's locals that hold a float wherever they are read: each is
    /// set only to floats (`total = 0.0`, `total += price`, `mean = s / n`),
    /// counting the others of these as floats. `candidates` are the locals it
    /// may set; `locals` every name of its own, its parameters too.
    pub(super) fn float_locals(&self, body: &[Stmt], candidates: &[String], locals: &[String]) -> Vec<String> {
        let mut set = Vec::new();
        settings(body, &mut set);
        let mut floats: Vec<String> = candidates
            .iter()
            .filter(|local| {
                let mine = || set.iter().filter(|(name, _)| name == *local);
                mine().any(|(_, setting)| matches!(setting, Setting::To(_)))
                    && !mine().any(|(_, setting)| matches!(setting, Setting::Other))
            })
            .cloned()
            .collect();
        // Take every candidate for a float, then drop those set to anything
        // else, until none drops: `x = y + 1` is a float when `y` is.
        loop {
            let kept: Vec<String> = floats
                .iter()
                .filter(|local| {
                    set.iter().all(|(name, setting)| match setting {
                        Setting::To(value) if name == *local => self.python_floaty(value, locals, &floats),
                        _ => true,
                    })
                })
                .cloned()
                .collect();
            if kept.len() == floats.len() {
                return kept;
            }
            floats = kept;
        }
    }

    /// Whether every value a helper returns is a float, read before any
    /// body is: `return total / n`. Returning nothing gives `None`, which
    /// is shown the same either way.
    pub(super) fn float_returns(&self, func: &ast::StmtFunctionDef) -> bool {
        fn returns<'t>(stmts: &'t [Stmt], out: &mut Vec<Option<&'t PyExpr>>) {
            for stmt in stmts {
                if let Stmt::Return(ret) = stmt {
                    out.push(ret.value.as_deref());
                }
                for block in nested_blocks(stmt) {
                    returns(block, out);
                }
            }
        }
        let mut found = Vec::new();
        returns(&func.body, &mut found);
        let parameters = &func.parameters;
        let params: Vec<String> = parameters
            .posonlyargs
            .iter()
            .chain(&parameters.args)
            .chain(&parameters.kwonlyargs)
            .map(|param| param.parameter.name.to_string())
            .chain(parameters.vararg.iter().chain(&parameters.kwarg).map(|param| param.name.to_string()))
            .collect();
        let mut locals = Vec::new();
        bound_names(&func.body, &mut locals);
        walrus_names(&func.body, &mut locals);
        let mut rebound = Vec::new();
        nonlocal_names(&func.body, &mut rebound);
        walrus_names(&func.body, &mut rebound);
        let candidates: Vec<String> =
            locals.iter().filter(|name| !rebound.contains(name) && !params.contains(name)).cloned().collect();
        let scope: Vec<String> = locals.iter().chain(&params).cloned().collect();
        let floats = self.float_locals(&func.body, &candidates, &scope);
        found.iter().any(Option::is_some)
            && found.iter().flatten().all(|value| self.python_floaty(value, &scope, &floats))
    }

    /// `floaty` for a helper's Python expression, before it is analysed:
    /// `locals` are the helper's, `floats` those of them taken as floats.
    fn python_floaty(&self, expr: &PyExpr, locals: &[String], floats: &[String]) -> bool {
        let floaty = |expr: &PyExpr| self.python_floaty(expr, locals, floats);
        let builtin = |name: &str| !locals.iter().any(|local| local == name) && self.definition(name).is_none();
        match expr {
            PyExpr::NumberLiteral(number) => matches!(number.value, ast::Number::Float(_)),
            PyExpr::BinOp(binop) => binop.op == ast::Operator::Div || floaty(&binop.left) || floaty(&binop.right),
            PyExpr::UnaryOp(unary) => matches!(unary.op, ast::UnaryOp::USub | ast::UnaryOp::UAdd) && floaty(&unary.operand),
            PyExpr::If(cond) => floaty(&cond.body) && floaty(&cond.orelse),
            PyExpr::Name(name) => {
                let id = name.id.as_str();
                if locals.iter().any(|local| local == id) {
                    floats.iter().any(|float| float == id)
                } else {
                    matches!(self.definition(id), Some(Signature { defines: Defines::Constant(_, true), .. }))
                }
            }
            PyExpr::Attribute(attribute) => self.module_of(&attribute.value).is_some_and(|module| {
                LIBRARY_CONSTANTS.iter().any(|constant| {
                    constant.module == module
                        && constant.name == attribute.attr.as_str()
                        && match constant.value {
                            ConstantValue::Float(_) => true,
                            ConstantValue::Num(text) => text.contains('.'),
                            _ => false,
                        }
                })
            }),
            PyExpr::Call(call) => {
                let args = &call.arguments.args;
                match call.func.as_ref() {
                    PyExpr::Name(name) if name.id.as_str() == "float" && builtin("float") => true,
                    PyExpr::Name(name) if name.id.as_str() == "abs" && builtin("abs") => {
                        args.len() == 1 && floaty(&args[0])
                    }
                    PyExpr::Name(name) if name.id.as_str() == "round" && builtin("round") => {
                        args.len() == 2 && !args[1].is_none_literal_expr() && floaty(&args[0])
                    }
                    // A helper of the file whose every `return` is a float.
                    PyExpr::Name(name) if !locals.iter().any(|local| local == name.id.as_str()) => {
                        matches!(self.definition(name.id.as_str()), Some(Signature { defines: Defines::Function(true, _), .. }))
                    }
                    _ => self.library_function(call).is_some_and(|function| kinds::FLOAT_FUNCTIONS.contains(&function.runtime)),
                }
            }
            _ => false,
        }
    }
}

/// The blocks of statements inside `stmt`, not counting a function's own:
/// an `if`'s, a loop's, a `try`'s, a `match`'s, a `with`'s.
fn nested_blocks(stmt: &Stmt) -> Vec<&[Stmt]> {
    match stmt {
        Stmt::If(stmt_if) => {
            let mut blocks = vec![stmt_if.body.as_slice()];
            blocks.extend(stmt_if.elif_else_clauses.iter().map(|clause| clause.body.as_slice()));
            blocks
        }
        Stmt::For(stmt_for) => vec![&stmt_for.body, &stmt_for.orelse],
        Stmt::While(stmt_while) => vec![&stmt_while.body, &stmt_while.orelse],
        Stmt::Try(stmt_try) => {
            let mut blocks = vec![stmt_try.body.as_slice(), &stmt_try.orelse, &stmt_try.finalbody];
            for handler in &stmt_try.handlers {
                let ast::ExceptHandler::ExceptHandler(handler) = handler;
                blocks.push(&handler.body);
            }
            blocks
        }
        Stmt::Match(stmt_match) => stmt_match.cases.iter().map(|case| case.body.as_slice()).collect(),
        Stmt::With(with) => vec![&with.body],
        _ => Vec::new(),
    }
}

/// The functions a function defines inside itself, at any depth of its
/// blocks but not inside each other.
fn nested_defs<'s>(stmts: &'s [Stmt], out: &mut Vec<&'s ast::StmtFunctionDef>) {
    for stmt in stmts {
        if let Stmt::FunctionDef(def) = stmt {
            out.push(def);
        }
        for block in nested_blocks(stmt) {
            nested_defs(block, out);
        }
    }
}

/// The names `global` declares anywhere in a function, the functions it
/// defines inside itself included, and where.
pub(super) fn global_names(stmts: &[Stmt], out: &mut Vec<(String, TextSize)>) {
    for stmt in stmts {
        match stmt {
            Stmt::Global(global) => {
                out.extend(global.names.iter().map(|name| (name.to_string(), name.range().start())));
            }
            Stmt::FunctionDef(def) => global_names(&def.body, out),
            _ => {}
        }
        for block in nested_blocks(stmt) {
            global_names(block, out);
        }
    }
}

/// The names a function declares `nonlocal` or `global`: not its own.
/// Every name `nonlocal` declares anywhere inside a function, in the
/// functions it defines too, at any depth.
fn nonlocal_names(stmts: &[Stmt], out: &mut Vec<String>) {
    struct Names<'n>(&'n mut Vec<String>);
    impl<'s> ruff_python_ast::visitor::Visitor<'s> for Names<'_> {
        fn visit_stmt(&mut self, stmt: &'s Stmt) {
            if let Stmt::Nonlocal(nonlocal) = stmt {
                self.0.extend(nonlocal.names.iter().map(ToString::to_string));
            }
            ruff_python_ast::visitor::walk_stmt(self, stmt);
        }
    }
    let mut names = Names(out);
    for stmt in stmts {
        ruff_python_ast::visitor::Visitor::visit_stmt(&mut names, stmt);
    }
}

fn declared_outer(stmts: &[Stmt], out: &mut Vec<String>) {
    for stmt in stmts {
        match stmt {
            Stmt::Nonlocal(nonlocal) => out.extend(nonlocal.names.iter().map(ToString::to_string)),
            Stmt::Global(global) => out.extend(global.names.iter().map(ToString::to_string)),
            _ => {}
        }
        for block in nested_blocks(stmt) {
            declared_outer(block, out);
        }
    }
}

/// The names a `case` pattern binds: `x`, `*rest`, `**rest` and `as` names.
pub(super) fn pattern_names(pattern: &ast::Pattern, out: &mut Vec<String>) {
    let add = |name: &ast::Identifier| {
        if !out.iter().any(|known| known == name.as_str()) {
            out.push(name.to_string());
        }
    };
    match pattern {
        ast::Pattern::MatchValue(_) | ast::Pattern::MatchSingleton(_) => {}
        ast::Pattern::MatchStar(star) => star.name.iter().for_each(add),
        ast::Pattern::MatchAs(matched) => {
            matched.name.iter().for_each(add);
            if let Some(inner) = &matched.pattern {
                pattern_names(inner, out);
            }
        }
        ast::Pattern::MatchMapping(mapping) => {
            mapping.rest.iter().for_each(add);
            mapping.patterns.iter().for_each(|inner| pattern_names(inner, out));
        }
        ast::Pattern::MatchSequence(sequence) => sequence.patterns.iter().for_each(|inner| pattern_names(inner, out)),
        ast::Pattern::MatchOr(or) => or.patterns.iter().for_each(|inner| pattern_names(inner, out)),
        ast::Pattern::MatchClass(class) => {
            class.arguments.patterns.iter().for_each(|inner| pattern_names(inner, out));
            class.arguments.keywords.iter().for_each(|keyword| pattern_names(&keyword.pattern, out));
        }
    }
}

/// The names `:=` sets anywhere in the statements, a comprehension's
/// included, as Python decides: they are the function's locals too.
pub(super) fn walrus_names(stmts: &[Stmt], out: &mut Vec<String>) {
    use ruff_python_ast::visitor::{self, Visitor};
    struct Walrus<'o>(&'o mut Vec<String>);
    impl<'a> Visitor<'a> for Walrus<'_> {
        fn visit_stmt(&mut self, stmt: &'a Stmt) {
            // A nested function or class has names of its own.
            if !matches!(stmt, Stmt::FunctionDef(_) | Stmt::ClassDef(_)) {
                visitor::walk_stmt(self, stmt);
            }
        }
        fn visit_expr(&mut self, expr: &'a PyExpr) {
            if let PyExpr::Named(named) = expr
                && let PyExpr::Name(name) = named.target.as_ref()
                && !self.0.iter().any(|known| known == name.id.as_str())
            {
                self.0.push(name.id.to_string());
            }
            // So has a lambda.
            if !matches!(expr, PyExpr::Lambda(_)) {
                visitor::walk_expr(self, expr);
            }
        }
    }
    let mut walrus = Walrus(out);
    for stmt in stmts {
        walrus.visit_stmt(stmt);
    }
}

/// The locals every assignment of which makes a new list, or a new dict:
/// the values the function owns, and may change in place.
pub(super) fn made_here(stmts: &[Stmt], locals: &[String], makes_dict: &dyn Fn(&ast::ExprCall) -> Option<Made>) -> BTreeMap<String, Made> {
    let mut seen: BTreeMap<String, Option<Made>> = BTreeMap::new();
    fn note(name: &str, made: Option<Made>, seen: &mut BTreeMap<String, Option<Made>>) {
        let entry = seen.entry(name.to_string()).or_insert(made);
        if *entry != made {
            *entry = None;
        }
    }
    fn walk(stmts: &[Stmt], seen: &mut BTreeMap<String, Option<Made>>, makes_dict: &dyn Fn(&ast::ExprCall) -> Option<Made>) {
        for stmt in stmts {
            match stmt {
                Stmt::Assign(assign) => match assign.targets.as_slice() {
                    [PyExpr::Name(name)] => {
                        let made = copied(&assign.value, seen).or_else(|| fresh(&assign.value, makes_dict));
                        note(name.id.as_str(), made, seen);
                    }
                    targets => {
                        let mut found = Vec::new();
                        for target in targets {
                            collect_names(target, &mut found);
                        }
                        for name in found {
                            note(&name, None, seen);
                        }
                    }
                },
                Stmt::AnnAssign(assign) => {
                    if let (PyExpr::Name(name), Some(value)) = (assign.target.as_ref(), assign.value.as_deref()) {
                        note(name.id.as_str(), fresh(value, makes_dict), seen);
                    }
                }
                // `rows += more` makes a new list from a list, so it stays one.
                Stmt::AugAssign(_) => {}
                Stmt::For(stmt_for) => {
                    let mut found = Vec::new();
                    collect_names(&stmt_for.target, &mut found);
                    for name in found {
                        note(&name, None, seen);
                    }
                    walk(&stmt_for.body, seen, makes_dict);
                    walk(&stmt_for.orelse, seen, makes_dict);
                }
                Stmt::Match(stmt_match) => {
                    for case in &stmt_match.cases {
                        let mut captured = Vec::new();
                        pattern_names(&case.pattern, &mut captured);
                        for name in captured {
                            note(&name, None, seen);
                        }
                        walk(&case.body, seen, makes_dict);
                    }
                }
                Stmt::If(stmt_if) => {
                    walk(&stmt_if.body, seen, makes_dict);
                    for clause in &stmt_if.elif_else_clauses {
                        walk(&clause.body, seen, makes_dict);
                    }
                }
                Stmt::While(stmt_while) => {
                    walk(&stmt_while.body, seen, makes_dict);
                    walk(&stmt_while.orelse, seen, makes_dict);
                }
                Stmt::Try(stmt_try) => {
                    walk(&stmt_try.body, seen, makes_dict);
                    for handler in &stmt_try.handlers {
                        let ast::ExceptHandler::ExceptHandler(handler) = handler;
                        if let Some(name) = &handler.name {
                            note(name.as_str(), None, seen);
                        }
                        walk(&handler.body, seen, makes_dict);
                    }
                    walk(&stmt_try.finalbody, seen, makes_dict);
                }
                Stmt::With(with) => {
                    for item in &with.items {
                        if let Some(target) = &item.optional_vars {
                            let mut found = Vec::new();
                            collect_names(target, &mut found);
                            for name in found {
                                note(&name, None, seen);
                            }
                        }
                    }
                    walk(&with.body, seen, makes_dict);
                }
                _ => {}
            }
        }
    }
    walk(stmts, &mut seen, makes_dict);
    seen.into_iter()
        .filter(|(name, _)| locals.contains(name))
        .filter_map(|(name, made)| made.map(|made| (name, made)))
        .collect()
}

fn collect_names(target: &PyExpr, found: &mut Vec<String>) {
    match target {
        PyExpr::Name(name) => found.push(name.id.to_string()),
        PyExpr::Tuple(ast::ExprTuple { elts, .. }) | PyExpr::List(ast::ExprList { elts, .. }) => {
            for elt in elts {
                collect_names(elt, found);
            }
        }
        PyExpr::Starred(starred) => collect_names(&starred.value, found),
        _ => {}
    }
}

/// Whether a value is certainly a new list or dict: one nothing else holds.
/// The dicts a function made whose every value it made too: each is made
/// empty, or of new values (`{}`, `{"a": []}`, `defaultdict(list)`), and
/// every value later put in it is new or one of its own lists, dicts or
/// sets. A value in one of them is the function's own, so it may change.
pub(super) fn deep_owned(stmts: &[Stmt], made: &BTreeMap<String, Made>) -> BTreeSet<String> {
    use ruff_python_ast::visitor::{self, Visitor};
    let own = |value: &PyExpr| -> bool {
        match value {
            PyExpr::Name(name) => made.contains_key(name.id.as_str()),
            PyExpr::List(list) => list.elts.is_empty(),
            PyExpr::Dict(dict) => dict.items.is_empty(),
            PyExpr::Set(_) | PyExpr::ListComp(_) | PyExpr::SetComp(_) | PyExpr::DictComp(_) => true,
            PyExpr::Call(call) => matches!(call.func.as_ref(), PyExpr::Name(name)
                if matches!(name.id.as_str(), "list" | "dict" | "set" | "sorted") ),
            other => fresh(other, &|_| None).is_some(),
        }
    };
    // How each dict is made.
    struct Filling<'m, F: Fn(&PyExpr) -> bool> {
        own: &'m F,
        candidates: BTreeMap<String, bool>,
    }
    impl<'a, F: Fn(&PyExpr) -> bool> Visitor<'a> for Filling<'_, F> {
        fn visit_stmt(&mut self, stmt: &'a Stmt) {
            match stmt {
                Stmt::FunctionDef(_) | Stmt::ClassDef(_) => return,
                Stmt::Assign(assign) => {
                    for target in &assign.targets {
                        match target {
                            PyExpr::Name(name) => {
                                let made_of_own = match assign.value.as_ref() {
                                    PyExpr::Dict(dict) => dict.items.iter().all(|item| item.key.is_some() && (self.own)(&item.value)),
                                    PyExpr::DictComp(comp) => (self.own)(&comp.value),
                                    PyExpr::Call(call) => match (call.func.as_ref(), call.arguments.args.as_ref()) {
                                        (PyExpr::Name(name), []) => name.id.as_str() == "dict" && call.arguments.keywords.is_empty(),
                                        // `defaultdict(list)`: each missing value made new.
                                        (PyExpr::Name(name), [PyExpr::Name(factory)]) => {
                                            name.id.as_str() == "defaultdict"
                                                && matches!(factory.id.as_str(), "list" | "dict" | "set")
                                        }
                                        _ => false,
                                    },
                                    _ => false,
                                };
                                let entry = self.candidates.entry(name.id.to_string()).or_insert(true);
                                *entry &= made_of_own;
                            }
                            // `groups[key] = value`: the value must be new.
                            PyExpr::Subscript(subscript) => {
                                if let PyExpr::Name(name) = subscript.value.as_ref()
                                    && !(self.own)(&assign.value)
                                {
                                    self.candidates.insert(name.id.to_string(), false);
                                }
                            }
                            _ => {}
                        }
                    }
                }
                Stmt::AugAssign(aug) => {
                    if let PyExpr::Name(name) = aug.target.as_ref() {
                        self.candidates.insert(name.id.to_string(), false);
                    }
                }
                _ => {}
            }
            visitor::walk_stmt(self, stmt);
        }
        fn visit_expr(&mut self, expr: &'a PyExpr) {
            // `groups.update(other)`, `groups.setdefault(key, value)` of a value not new.
            if let PyExpr::Call(call) = expr
                && let PyExpr::Attribute(attribute) = call.func.as_ref()
                && let PyExpr::Name(name) = attribute.value.as_ref()
            {
                let taints = match attribute.attr.as_str() {
                    "update" | "__setitem__" => true,
                    "setdefault" => call.arguments.args.get(1).is_some_and(|value| !(self.own)(value)),
                    _ => false,
                };
                if taints {
                    self.candidates.insert(name.id.to_string(), false);
                }
            }
            if !matches!(expr, PyExpr::Lambda(_)) {
                visitor::walk_expr(self, expr);
            }
        }
    }
    let mut seen = Filling { own: &own, candidates: BTreeMap::new() };
    for stmt in stmts {
        seen.visit_stmt(stmt);
    }
    seen.candidates
        .into_iter()
        .filter(|(name, all_own)| *all_own && made.get(name) == Some(&Made::Dict))
        .map(|(name, _)| name)
        .collect()
}

/// `mine.copy()` of a list, dict or set this function made: another of its own.
fn copied(value: &PyExpr, seen: &BTreeMap<String, Option<Made>>) -> Option<Made> {
    let PyExpr::Call(call) = value else { return None };
    let PyExpr::Attribute(attribute) = call.func.as_ref() else { return None };
    let PyExpr::Name(name) = attribute.value.as_ref() else { return None };
    if attribute.attr.as_str() != "copy" || !call.arguments.is_empty() {
        return None;
    }
    seen.get(name.id.as_str()).copied().flatten()
}

pub(super) fn fresh(value: &PyExpr, makes_dict: &dyn Fn(&ast::ExprCall) -> Option<Made>) -> Option<Made> {
    match value {
        PyExpr::List(_) | PyExpr::ListComp(_) => Some(Made::List),
        PyExpr::Dict(_) | PyExpr::DictComp(_) => Some(Made::Dict),
        PyExpr::Set(_) | PyExpr::SetComp(_) => Some(Made::Set),
        // These copy, or build a new list.
        PyExpr::Call(call) => match call.func.as_ref() {
            PyExpr::Name(name)
                if matches!(name.id.as_str(), "list" | "sorted" | "reversed" | "range" | "enumerate" | "zip") =>
            {
                Some(Made::List)
            }
            PyExpr::Name(name) if name.id.as_str() == "set" => Some(Made::Set),
            _ => makes_dict(call),
        },
        // `list(items) if items else []`: new either way.
        PyExpr::If(choice) => {
            let made = fresh(&choice.body, makes_dict)?;
            (fresh(&choice.orelse, makes_dict) == Some(made)).then_some(made)
        }
        // `[] + items` is a new list.
        PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::Add) => {
            if fresh(&binop.left, makes_dict) == Some(Made::List) || fresh(&binop.right, makes_dict) == Some(Made::List) {
                Some(Made::List)
            } else {
                None
            }
        }
        // `{"a": 1} | more` is a new dict, and `{1} | more` a new set.
        PyExpr::BinOp(binop)
            if matches!(binop.op, ast::Operator::BitOr | ast::Operator::BitAnd | ast::Operator::BitXor) =>
        {
            [&binop.left, &binop.right]
                .into_iter()
                .filter_map(|side| fresh(side, makes_dict))
                .find(|made| matches!(made, Made::Dict | Made::Set))
        }
        _ => None,
    }
}

/// Whether `value` reads the local `name` where it might not be set yet:
/// `guard` made that read a `pyBound`.
fn unbound_read(value: &Expr, name: &str) -> bool {
    match value {
        Expr::Call { function, args } if function == "pyBound" && matches!(args.get(1), Some(Expr::Str(read)) if read == name) => {
            true
        }
        other => other.children().into_iter().any(|child| unbound_read(child, name)),
    }
}

/// Replace each read of an `unsure` local with `pyBound(name)`, which raises
/// `UnboundLocalError` if it is not set. Names a comprehension or lambda
/// binds are its own, so they are left alone inside it.
fn guard(expr: &mut Expr, unsure: &BTreeSet<&str>) {
    match expr {
        Expr::VarRead(name) if unsure.contains(name.as_str()) => {
            let name = name.clone();
            *expr = Expr::Call { function: "pyBound".into(), args: vec![Expr::VarRead(name.clone()), Expr::Str(name)] };
        }
        Expr::Comprehension { elt, var, unpack, source, conditions } => {
            guard(source, unsure);
            let inner: BTreeSet<&str> = unsure
                .iter()
                .copied()
                .filter(|name| *name != var.as_str() && !unpack.iter().any(|part| part == name))
                .collect();
            guard(elt, &inner);
            for condition in conditions {
                guard(condition, &inner);
            }
        }
        Expr::Lambda { param, body } => {
            let inner: BTreeSet<&str> = unsure.iter().copied().filter(|name| *name != param.as_str()).collect();
            guard(body, &inner);
        }
        other => {
            for child in other.children_mut() {
                guard(child, unsure);
            }
        }
    }
}

/// What `on_mount()`, `on_cleanup()`, `every()` or `after()` does, and how to
/// start a timer later than the component.
fn lifecycle_fix(name: &str) -> String {
    match name {
        "on_mount" => "it runs once, when the component appears".to_string(),
        "on_cleanup" => "it runs once, when the component leaves".to_string(),
        _ => {
            let shown = if name == "every" { "Stopwatch() if running else None" } else { "UndoBar(on_done=finish) if pending else None" };
            format!(
                "it starts when the component appears and stops when it leaves. To start one later, \
                 such as a while after a click, have the handler show a component with `{name}()` in its \
                 body: `{shown}`"
            )
        }
    }
}
