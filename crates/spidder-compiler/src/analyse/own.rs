//! A component's body beyond its state, requests and plain computed values:
//! the functions it defines (`def save(): ...`, `inc = lambda: ...`), its
//! blocks (an `if`, a loop, a `try`, an unpacking, a change to a list of
//! its own), and names it sets more than once (`total += tax`).
//!
//! The body still runs once. A block is a function that works its names
//! out, called by one computed value, so it runs again only when what it
//! reads changes, and each name it sets is a computed value of its own, so
//! a reader is told only when that name changes. A name set again is a new
//! computed value under a new JavaScript name (`total$2`); what was
//! written before reads the value it had then, as in Python.

use std::collections::BTreeSet;
use std::rc::Rc;

use ruff_python_ast::visitor::{self, Visitor};

use super::errors::ASYNC_DEF;
use super::statements::{bound_names, walrus_names, Made};
use super::*;
use crate::ir::{OwnFunction, Statement};

/// A function a component defines in its body.
#[derive(Clone)]
pub(super) struct Own {
    pub(super) name: String,
    pub(super) params: Rc<Vec<Param>>,
    /// Whether it changes state, or calls what does: then it runs only
    /// from a handler, never while a value is worked out.
    pub(super) changes: bool,
}

impl Own {
    /// How many arguments it takes: at least, and at most.
    pub(super) fn takes(&self) -> (usize, usize) {
        (self.params.iter().filter(|param| param.default.is_none()).count(), self.params.len())
    }
}

/// The list, dict and set methods that change their object.
const CHANGERS: &[&str] = &[
    "append", "extend", "insert", "pop", "remove", "clear", "sort", "reverse", "update", "setdefault", "popitem",
    "subtract", "add", "discard",
];

impl<'a> Analyser<'a> {
    /// The function of the component's own by this name, unless a local
    /// name hides it.
    pub(super) fn own_fn(&self, name: &str) -> Option<&Own> {
        if self.local(name).is_some() {
            return None;
        }
        self.own.iter().find(|own| own.name == name)
    }

    /// The JavaScript name of the latest value of a name the component set
    /// more than once.
    pub(super) fn version_of(&self, name: &str) -> Option<String> {
        self.versions.iter().rev().find(|(set, _)| set == name).map(|(_, js)| js.clone())
    }

    /// The JavaScript name a new value of `name` takes in the body: the name
    /// itself the first time, `name$2` and so on after. Only a computed
    /// value can be set again.
    pub(super) fn rebind(&self, name: &str, at: TextSize) -> Result<String, CompileError> {
        if self.current.and_then(|current| current.param(name)).is_some() {
            return Err(CompileError::new(ErrorKind::ComputedShadowsProp { name: name.to_string() }, at));
        }
        if self.own.iter().any(|own| own.name == name)
            || self.functions.iter().any(|(function, _)| function == name)
            || self.signals.iter().any(|signal| signal.setter == name)
        {
            return Err(CompileError::new(ErrorKind::ComputedRedefined { name: name.to_string() }, at));
        }
        let current = self.version_of(name).unwrap_or_else(|| name.to_string());
        match self.signals.iter().rev().find(|signal| signal.name == current) {
            None => Ok(name.to_string()),
            Some(signal) if signal.origin == Origin::Computed => {
                let set = self.versions.iter().filter(|(set, _)| set == name).count();
                Ok(format!("{name}${}", set + 2))
            }
            Some(signal) if !signal.setter.is_empty() => Err(CompileError::new(
                ErrorKind::StateSetInBody { name: name.to_string(), setter: signal.setter.clone() },
                at,
            )),
            Some(_) => Err(CompileError::new(ErrorKind::ComputedRedefined { name: name.to_string() }, at)),
        }
    }

    /// Record `js` as the latest value of `name`.
    pub(super) fn bound(&mut self, name: &str, js: &str) {
        self.partial.retain(|(set, _)| set != name);
        if js != name {
            self.versions.push((name.to_string(), js.to_string()));
        }
    }

    /// A computed value of the body, under its JavaScript name.
    fn push_computed(&mut self, name: &str, js: String, initial: Expr, at: TextSize) {
        self.signals.push(Signal { name: js.clone(), setter: String::new(), origin: Origin::Computed, initial, saved: None, at: at.to_u32() });
        self.bound(name, &js);
    }

    /// Find the functions the body defines, before any of it is read, so a
    /// handler may name one defined below it. Which change state is worked
    /// out from what they call.
    pub(super) fn find_own(&mut self, body: &[Stmt]) -> Result<(), CompileError> {
        // What a handler calls to change something.
        let mut acts: BTreeSet<String> = self.signals.iter().map(|signal| signal.setter.clone()).collect();
        acts.insert("navigate".into());
        if self.spidders("focus") {
            acts.insert("focus".into());
        }
        if !self.builtin_yields("set_theme") {
            acts.insert("set_theme".into());
        }
        if let Some(current) = self.current {
            acts.extend(current.params.iter().filter(|param| param.role == PropRole::Callback).map(|param| param.name.clone()));
        }
        for stmt in body {
            if let Stmt::Assign(assign) = stmt {
                let requests = ["fetch", "read_text"]
                    .iter()
                    .chain(SENDERS.iter().map(|(name, _)| name))
                    .filter(|name| **name != "download" || self.spidders(name));
                if is_state_call(&assign.value)
                    || ["saved_state", "clipboard"].iter().any(|name| call_to(&assign.value, name).is_some() && self.spidders(name))
                    || requests.into_iter().any(|name| call_to(&assign.value, name).is_some()) {
                    let mut names = Vec::new();
                    for target in &assign.targets {
                        target_names(target, &mut names);
                    }
                    acts.extend(names);
                }
            }
        }
        let mut found: Vec<(Own, Calls)> = Vec::new();
        for stmt in body {
            let (name, params, calls, at) = match stmt {
                Stmt::FunctionDef(def) => {
                    let mut calls = Calls::default();
                    for inner in &def.body {
                        calls.visit_stmt(inner);
                    }
                    (def.name.to_string(), self.own_params(&def.parameters, def.range().start())?, calls, def.range().start())
                }
                Stmt::Assign(assign) => match (assign.targets.as_slice(), assign.value.as_ref()) {
                    ([PyExpr::Name(name)], PyExpr::Lambda(lambda)) => {
                        let mut calls = Calls::default();
                        calls.visit_expr(&lambda.body);
                        let params = match &lambda.parameters {
                            Some(parameters) => self.own_params(parameters, lambda.range().start())?,
                            None => Vec::new(),
                        };
                        (name.id.to_string(), params, calls, assign.range().start())
                    }
                    _ => continue,
                },
                _ => continue,
            };
            if found.iter().any(|(own, _)| own.name == name) {
                return Err(CompileError::new(ErrorKind::ComputedRedefined { name }, at));
            }
            let changes = calls.cancels || calls.names.iter().any(|called| acts.contains(called));
            found.push((Own { name, params: Rc::new(params), changes }, calls));
        }
        // A function that calls one that changes state changes it too.
        loop {
            let changing: BTreeSet<String> =
                found.iter().filter(|(own, _)| own.changes).map(|(own, _)| own.name.clone()).collect();
            let mut more = false;
            for (own, calls) in &mut found {
                if !own.changes && calls.names.iter().any(|called| changing.contains(called)) {
                    own.changes = true;
                    more = true;
                }
            }
            if !more {
                break;
            }
        }
        self.own = found.into_iter().map(|(own, _)| own).collect();
        Ok(())
    }

    /// The parameters of a function the component defines: names, with
    /// defaults if wanted.
    fn own_params(&self, parameters: &ast::Parameters, at: TextSize) -> Result<Vec<Param>, CompileError> {
        if parameters.vararg.is_some() || parameters.kwarg.is_some() || !parameters.kwonlyargs.is_empty() {
            return Err(CompileError::new(
                ErrorKind::UnsupportedStatement {
                    found: "`*args`, `**kwargs` or a keyword-only parameter on a function a component defines: give it plain parameters",
                },
                at,
            ));
        }
        parameters
            .posonlyargs
            .iter()
            .chain(&parameters.args)
            .map(|param| {
                Ok(Param {
                    name: param.parameter.name.to_string(),
                    role: PropRole::Value,
                    kind: Kind::Unknown,
                    arity: None,
                    hint: None,
                    default: param.default.as_deref().map(|value| self.expr(value)).transpose()?,
                    keyword_only: false,
                    collects: Collects::One,
                })
            })
            .collect()
    }

    /// Read the bodies of the functions the component defines, once every
    /// value of the body is known: they run later, so they read each value
    /// as the body left it.
    pub(super) fn own_bodies(&self, body: &[Stmt]) -> Result<Vec<OwnFunction>, CompileError> {
        let mut functions = Vec::new();
        for stmt in body {
            match stmt {
                Stmt::FunctionDef(def) => {
                    let at = def.range().start();
                    if def.is_async {
                        return Err(CompileError::new(ErrorKind::UnsupportedStatement { found: ASYNC_DEF }, at));
                    }
                    if !def.decorator_list.is_empty() {
                        return Err(CompileError::new(
                            ErrorKind::UnsupportedStatement { found: "a decorator on a function a component defines" },
                            at,
                        ));
                    }
                    let own = self.own_fn(def.name.as_str()).cloned().expect("found before");
                    let mut inner = self.clone();
                    inner.own_function = Some(own.name.clone());
                    for param in own.params.iter() {
                        inner.locals.push((param.name.clone(), LocalKind::Value));
                    }
                    let names: Vec<String> = own.params.iter().map(|param| param.name.clone()).collect();
                    let (locals, statements) = inner.helper_body(def, &names)?;
                    functions.push(OwnFunction {
                        name: own.name.clone(),
                        params: own.params.iter().map(|param| (param.name.clone(), param.default.clone())).collect(),
                        locals,
                        body: statements,
                        at: at.to_u32(),
                    });
                }
                Stmt::Assign(assign) => {
                    let ([PyExpr::Name(name)], PyExpr::Lambda(lambda)) = (assign.targets.as_slice(), assign.value.as_ref()) else {
                        continue;
                    };
                    let own = self.own_fn(name.id.as_str()).cloned().expect("found before");
                    let mut inner = self.clone();
                    inner.own_function = Some(own.name.clone());
                    let body = if own.changes {
                        let (_, action) = inner.lambda(&own.name, lambda)?;
                        vec![Statement::Action(action)]
                    } else {
                        for param in own.params.iter() {
                            inner.locals.push((param.name.clone(), LocalKind::Value));
                        }
                        vec![Statement::Return(inner.expr(&lambda.body)?)]
                    };
                    functions.push(OwnFunction {
                        name: own.name.clone(),
                        params: own.params.iter().map(|param| (param.name.clone(), param.default.clone())).collect(),
                        locals: Vec::new(),
                        body,
                        at: lambda.body.range().start().to_u32(),
                    });
                }
                _ => {}
            }
        }
        Ok(functions)
    }

    /// `total = sum(prices)`, or a name set again: a computed value.
    pub(super) fn body_assign(&mut self, stmt: &Stmt, target: &PyExpr, value: &PyExpr) -> Result<(), CompileError> {
        let PyExpr::Name(name) = target else {
            return Err(CompileError::new(ErrorKind::ComputedTarget, target.range().start()));
        };
        let at = target.range().start();
        let js = self.rebind(name.id.as_str(), at)?;
        // Python's would be used up by the first read; this one would not.
        if matches!(value, PyExpr::Generator(_)) {
            return Err(CompileError::new(
                ErrorKind::UnsupportedExpr {
                    found: "a generator expression kept in a name: spidder makes its whole list at once, so write a list comprehension, `[...]`",
                },
                value.range().start(),
            ));
        }
        // Read before the name is set again: `total = total + tax` reads the old one.
        let initial = self.expr(value)?;
        if initial.dependencies().is_empty() {
            self.constants_set.push((js.clone(), stmt.clone()));
        }
        self.push_computed(name.id.as_str(), js, initial, at);
        Ok(())
    }

    /// `total += tax`: a new value of `total`, the old one plus `tax`.
    pub(super) fn body_aug(&mut self, aug: &ast::StmtAugAssign) -> Result<(), CompileError> {
        let PyExpr::Name(name) = aug.target.as_ref() else {
            return self.body_block(std::slice::from_ref(&Stmt::AugAssign(aug.clone())), aug.range().start());
        };
        let at = aug.range().start();
        let current = self.expr(&aug.target)?;
        let js = self.rebind(name.id.as_str(), at)?;
        let right = self.expr(&aug.value)?;
        let value = match aug.op {
            ast::Operator::Add => self.addition(vec![current, right], at)?,
            op => match super::expr::arith_op(op) {
                Some(op) => Expr::Arith { op, left: Box::new(current), right: Box::new(right) },
                None => {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedStatement { found: "this operator in `x op= y` (it can be + - * / // % **)" },
                        at,
                    ));
                }
            },
        };
        self.push_computed(name.id.as_str(), js, value, at);
        Ok(())
    }

    /// Whether this line of the body changes a value of the component's
    /// own in place, `rows.append(row)`, so it is a block.
    pub(super) fn changes_own(&self, stmt: &Stmt) -> bool {
        changed_names(std::slice::from_ref(stmt)).iter().any(|name| self.computed_now(name).is_some())
    }

    /// The JavaScript name of the computed value `name` is now, if it is one.
    fn computed_now(&self, name: &str) -> Option<String> {
        let current = self.version_of(name).unwrap_or_else(|| name.to_string());
        self.signals
            .iter()
            .rev()
            .find(|signal| signal.name == current)
            .filter(|signal| signal.origin == Origin::Computed)
            .map(|signal| signal.name.clone())
    }

    /// An `if`, loop, `try`, `match`, `with`, unpacking or change in place
    /// in the body: a function that works out what it sets, called by a
    /// computed value, and a computed value for each name it sets.
    pub(super) fn body_block(&mut self, stmts: &[Stmt], at: TextSize) -> Result<(), CompileError> {
        let mut check = BlockCheck::default();
        for stmt in stmts {
            check.visit_stmt(stmt);
        }
        if let Some((problem, at)) = check.problem {
            return Err(CompileError::new(problem, at));
        }
        // `groups = {}` above a loop that fills it: the block starts from
        // that line, so `groups` is a dict of its own, as in a function.
        let mut touched = Vec::new();
        bound_names(stmts, &mut touched);
        touched.extend(changed_names(stmts));
        let mut combined: Vec<Stmt> = Vec::new();
        let mut restarted = Vec::new();
        for name in &touched {
            if let Some(js) = self.computed_now(name)
                && let Some((_, line)) = self.constants_set.iter().find(|(set, _)| *set == js)
            {
                restarted.push(name.clone());
                if !combined.iter().any(|known| known == line) {
                    combined.push(line.clone());
                }
            }
        }
        combined.extend(stmts.iter().cloned());
        let stmts = combined.as_slice();
        let mut assigned = Vec::new();
        bound_names(stmts, &mut assigned);
        walrus_names(stmts, &mut assigned);
        let changed = changed_names(stmts);
        // The names it sets or changes; those with a value coming in are
        // its parameters, read where it is called, so its own names never
        // hide them.
        let mut locals = Vec::new();
        let mut inputs = Vec::new();
        for name in &assigned {
            self.rebind(name, at)?;
            locals.push(name.clone());
            if restarted.contains(name) {
                continue;
            }
            if let Some(js) = self.computed_now(name) {
                let read = Expr::SignalRead(js);
                let made = changed.contains(name).then(|| self.copy_kind(&read)).flatten();
                inputs.push((name.clone(), copy_of(read, made), made));
            }
        }
        // A value it only changes, `rows.append(row)`: a copy of its own.
        for name in &changed {
            if assigned.contains(name) {
                continue;
            }
            if let Some(js) = self.computed_now(name) {
                let read = Expr::SignalRead(js);
                let made = self.copy_kind(&read);
                locals.push(name.clone());
                inputs.push((name.clone(), copy_of(read, made), made));
            }
        }
        let super::statements::BlockRead { locals: all_locals, mut statements, certain } =
            self.component_block(stmts, &locals, &inputs)?;
        let outputs: Vec<String> = locals
            .iter()
            .filter(|name| certain.contains(*name) || inputs.iter().any(|(input, _, _)| input == *name))
            .cloned()
            .collect();
        if outputs.is_empty() {
            if locals.is_empty() {
                return Err(CompileError::new(ErrorKind::BlockSetsNothing, at));
            }
            // Set on some paths only: nothing to work out, and a read
            // later says why.
            self.partial.extend(locals.into_iter().map(|name| (name, at)));
            return Ok(());
        }
        let n = self.own_made.len() + 1;
        let function = format!("$block{n}");
        let value = match outputs.as_slice() {
            [one] => Expr::VarRead(one.clone()),
            many => Expr::List(many.iter().map(|name| Expr::VarRead(name.clone())).collect()),
        };
        statements.push(Statement::Return(value));
        let params: Vec<(String, Option<Expr>)> = inputs.iter().map(|(name, _, _)| (name.clone(), None)).collect();
        let own_locals: Vec<String> =
            all_locals.into_iter().filter(|name| !inputs.iter().any(|(input, _, _)| input == name)).collect();
        self.own_made.push(OwnFunction { name: function.clone(), params, locals: own_locals, body: statements, at: at.to_u32() });
        let run = Expr::Own { name: function, args: inputs.into_iter().map(|(_, value, _)| Some(value)).collect() };
        if let [one] = outputs.as_slice() {
            let js = self.rebind(one, at)?;
            self.push_computed(one, js, run, at);
        } else {
            let all = format!("$values{n}");
            self.signals.push(Signal { name: all.clone(), setter: String::new(), origin: Origin::Computed, initial: run, saved: None, at: at.to_u32() });
            for (position, name) in outputs.iter().enumerate() {
                let js = self.rebind(name, at)?;
                let read = Expr::Index { base: Box::new(Expr::SignalRead(all.clone())), index: Index::Part(position as i64) };
                self.push_computed(name, js, read, at);
            }
        }
        for name in locals.iter().filter(|name| !outputs.contains(name)) {
            self.partial.push((name.clone(), at));
        }
        Ok(())
    }

    /// What a value is, when a block may change its own copy of it.
    fn copy_kind(&self, value: &Expr) -> Option<Made> {
        match self.kind(value) {
            Kind::List => Some(Made::List),
            Kind::Dict => Some(Made::Dict),
            Kind::Set => Some(Made::Set),
            _ => None,
        }
    }

    /// Whether this call, a line of a component's function or block,
    /// changes something as a handler does: a setter, a callback, a
    /// request, `navigate`, `focus`, `set_theme`, or a function of the
    /// component's that does.
    pub(super) fn acts(&self, call: &ast::ExprCall) -> bool {
        match call.func.as_ref() {
            PyExpr::Name(name) => {
                let name = name.id.as_str();
                self.is_setter(name)
                    || self.prop(name).is_some_and(|prop| prop.role == PropRole::Callback)
                    || self.function_arity(name).is_some()
                    || self.own_fn(name).is_some_and(|own| own.changes)
                    || (self.local(name).is_none() && name == "navigate")
                    || (self.local(name).is_none() && name == "focus" && self.spidders("focus"))
                    || (name == "set_theme" && !self.builtin_yields("set_theme"))
            }
            PyExpr::Attribute(attribute) => attribute.attr.as_str() == "cancel" && call.arguments.is_empty(),
            _ => false,
        }
    }
}

/// `value`, copied when a block may change it.
fn copy_of(value: Expr, made: Option<Made>) -> Expr {
    match made {
        Some(Made::List) => Expr::Builtin { func: Builtin::List, arg: Box::new(value) },
        Some(Made::Dict) => Expr::Dict(vec![DictEntry::Spread(value)]),
        Some(Made::Set) => Expr::Call { function: "set".into(), args: vec![value] },
        _ => value,
    }
}

/// The names a target binds: `a`, and each of `a, (b, *c)`.
pub(super) fn target_names(target: &PyExpr, out: &mut Vec<String>) {
    match target {
        PyExpr::Name(name) => out.push(name.id.to_string()),
        PyExpr::Tuple(ast::ExprTuple { elts, .. }) | PyExpr::List(ast::ExprList { elts, .. }) => {
            for elt in elts {
                target_names(elt, out);
            }
        }
        PyExpr::Starred(starred) => target_names(&starred.value, out),
        _ => {}
    }
}

/// The names whose value statements change in place: `rows.append(x)`,
/// `counts[key] = 1`, `del d[key]`, `point.x = 1`.
fn changed_names(stmts: &[Stmt]) -> Vec<String> {
    #[derive(Default)]
    struct Changed(Vec<String>);
    impl Changed {
        fn base(&mut self, target: &PyExpr) {
            let (PyExpr::Subscript(ast::ExprSubscript { value, .. }) | PyExpr::Attribute(ast::ExprAttribute { value, .. })) =
                target
            else {
                return;
            };
            if let PyExpr::Name(name) = value.as_ref()
                && !self.0.iter().any(|known| known == name.id.as_str())
            {
                self.0.push(name.id.to_string());
            }
        }
    }
    impl<'s> Visitor<'s> for Changed {
        fn visit_stmt(&mut self, stmt: &'s Stmt) {
            match stmt {
                Stmt::Assign(assign) => assign.targets.iter().for_each(|target| self.base(target)),
                Stmt::AugAssign(aug) => self.base(&aug.target),
                Stmt::Delete(delete) => delete.targets.iter().for_each(|target| self.base(target)),
                _ => {}
            }
            visitor::walk_stmt(self, stmt);
        }
        fn visit_expr(&mut self, expr: &'s PyExpr) {
            if let PyExpr::Call(call) = expr
                && let PyExpr::Attribute(attribute) = call.func.as_ref()
                && CHANGERS.contains(&attribute.attr.as_str())
            {
                self.base(call.func.as_ref());
            }
            visitor::walk_expr(self, expr);
        }
    }
    let mut changed = Changed::default();
    for stmt in stmts {
        changed.visit_stmt(stmt);
    }
    changed.0
}

/// The names a function's body calls, and whether it cancels a request.
#[derive(Default)]
struct Calls {
    names: BTreeSet<String>,
    cancels: bool,
}

impl<'s> Visitor<'s> for Calls {
    fn visit_expr(&mut self, expr: &'s PyExpr) {
        if let PyExpr::Call(call) = expr {
            match call.func.as_ref() {
                PyExpr::Name(name) => {
                    self.names.insert(name.id.to_string());
                }
                PyExpr::Attribute(attribute) if attribute.attr.as_str() == "cancel" && call.arguments.is_empty() => {
                    self.cancels = true;
                }
                _ => {}
            }
        }
        visitor::walk_expr(self, expr);
    }
}

/// The first statement a block of a component's body may not hold.
#[derive(Default)]
struct BlockCheck {
    problem: Option<(ErrorKind, TextSize)>,
}

impl<'s> Visitor<'s> for BlockCheck {
    fn visit_stmt(&mut self, stmt: &'s Stmt) {
        if self.problem.is_some() {
            return;
        }
        let at = stmt.range().start();
        let found = match stmt {
            Stmt::Return(_) => Some(ErrorKind::BlockReturns),
            Stmt::FunctionDef(_) => Some(ErrorKind::UnsupportedStatement {
                found: "a function defined inside a block: define it at the top of the component's body",
            }),
            Stmt::ClassDef(_) => Some(ErrorKind::UnsupportedStatement { found: "a class: define it at the top of the file" }),
            Stmt::Import(_) | Stmt::ImportFrom(_) => {
                Some(ErrorKind::UnsupportedStatement { found: "an import inside a component" })
            }
            Stmt::Global(_) | Stmt::Nonlocal(_) => Some(ErrorKind::UnsupportedStatement {
                found: "`global` or `nonlocal` in a component's body",
            }),
            _ => None,
        };
        if let Some(problem) = found {
            self.problem = Some((problem, at));
            return;
        }
        visitor::walk_stmt(self, stmt);
    }
    fn visit_expr(&mut self, expr: &'s PyExpr) {
        if self.problem.is_none() && matches!(expr, PyExpr::Yield(_) | PyExpr::YieldFrom(_)) {
            self.problem = Some((ErrorKind::UnsupportedStatement { found: "`yield` in a component's body" }, expr.range().start()));
        }
        visitor::walk_expr(self, expr);
    }
}
