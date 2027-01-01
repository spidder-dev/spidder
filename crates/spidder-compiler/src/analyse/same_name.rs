//! A name that a component's body gives to two things, where one of them is
//! a state, a request or another of spidder's own: `a, _ = state(1)` and
//! then `b, _ = state(2)`.
//!
//! In Python the second takes the name over. The values behind them live as
//! long as the component, so here each needs a name of its own. When
//! nothing reads the name, as with `_`, it is given one. When something
//! does, the name is refused: of two `loading`s, the page could show one.

use std::borrow::Cow;

use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{Comprehension, ExprContext, Parameters};

use super::statements::bound_names;
use super::*;

/// The names a statement gives to what `state()`, `location()`, a request
/// or `unique_id()` makes. None for any other statement.
fn made_names(stmt: &Stmt, spidders: impl Fn(&str) -> bool) -> &[PyExpr] {
    let Stmt::Assign(assign) = stmt else { return &[] };
    let made = is_state_call(&assign.value)
        || ["location", "fetch", "read_text", "saved_state", "unique_id"]
            .iter()
            .chain(SENDERS.iter().map(|(name, _)| name))
            .any(|name| {
                call_to(&assign.value, name).is_some()
                    && (!matches!(*name, "read_text" | "saved_state" | "unique_id" | "download") || spidders(name))
            });
    match assign.targets.as_slice() {
        [PyExpr::Tuple(target)] if made => &target.elts,
        target @ [PyExpr::Name(_)] if made => target,
        _ => &[],
    }
}

impl<'a> Analyser<'a> {
    /// The body of a component with each name that is given twice and never
    /// read, `_` most often, told apart from the others.
    pub(super) fn tell_apart<'s>(&self, body: &'s [Stmt]) -> Cow<'s, [Stmt]> {
        let made: Vec<&str> = body
            .iter()
            .flat_map(|stmt| made_names(stmt, |name| self.spidders(name)))
            .filter_map(|target| target.as_name_expr())
            .map(|name| name.id.as_str())
            .collect();
        let mut unread: Vec<String> = Vec::new();
        for name in &made {
            let times = times_given(body, name);
            // `set_count = 1` under `count, set_count = state(0)` is a
            // mistake, which has its own message. `_ = 1` isn't.
            let meant = name.chars().all(|c| c == '_') || times == made.iter().filter(|other| *other == name).count();
            if times > 1 && meant && !unread.iter().any(|known| known == name) && !is_read(body, name) {
                unread.push(name.to_string());
            }
        }
        if unread.is_empty() {
            return Cow::Borrowed(body);
        }
        let mut body = body.to_vec();
        let mut count = 0;
        for stmt in &mut body {
            if made_names(stmt, |name| self.spidders(name)).is_empty() {
                continue;
            }
            let Stmt::Assign(assign) = stmt else { continue };
            let targets = match assign.targets.as_mut_slice() {
                [PyExpr::Tuple(target)] => target.elts.as_mut_slice(),
                targets => targets,
            };
            for target in targets {
                if let PyExpr::Name(name) = target
                    && unread.iter().any(|unread| unread == name.id.as_str())
                {
                    // No name in Python has a `$`.
                    count += 1;
                    name.id = format!("$unread{count}").into();
                }
            }
        }
        Cow::Owned(body)
    }

    /// Refuse a statement that gives a state or a request a name the
    /// component already gave to something else.
    pub(super) fn check_names(&self, stmt: &Stmt, ids: &[UniqueId]) -> Result<(), CompileError> {
        let names: Vec<&ast::ExprName> =
            made_names(stmt, |name| self.spidders(name)).iter().filter_map(|target| target.as_name_expr()).collect();
        let taken = |name: &str| {
            self.signals.iter().any(|signal| signal.origin != Origin::Shared && (signal.name == name || signal.setter == name))
                || self.functions.iter().any(|(function, _)| function == name)
                || self.own.iter().any(|own| own.name == name)
                || ids.iter().any(|id| id.name == name)
        };
        for (i, name) in names.iter().enumerate() {
            let id = name.id.as_str();
            if !taken(id) && !names[..i].iter().any(|other| other.id == name.id) {
                continue;
            }
            // `posts, loading, error = fetch(...)`: `posts_loading`, and
            // `size, set_count = state(1)`: `set_size`.
            let first = names[0].id.as_str();
            let own = if id.starts_with("set_") { format!("set_{first}") } else { format!("{first}_{id}") };
            let plain = |name: &str| !name.starts_with(['_', '$']);
            let hint = if i > 0 && plain(first) && plain(id) && own != id && !taken(&own) {
                format!(", such as `{own}`")
            } else {
                String::new()
            };
            return Err(CompileError::new(ErrorKind::NameTaken { name: id.to_string(), hint }, name.range().start()));
        }
        Ok(())
    }
}

/// How many times the body gives something `name`. What a function inside it
/// or a comprehension calls `name` is its own.
fn times_given(body: &[Stmt], name: &str) -> usize {
    struct Given<'n>(&'n str, usize);
    impl<'s> Visitor<'s> for Given<'_> {
        fn visit_stmt(&mut self, stmt: &'s Stmt) {
            match stmt {
                Stmt::FunctionDef(def) => self.1 += usize::from(def.name.as_str() == self.0),
                _ => visitor::walk_stmt(self, stmt),
            }
        }
        fn visit_expr(&mut self, expr: &'s PyExpr) {
            match expr {
                PyExpr::Name(name) => self.1 += usize::from(name.ctx == ExprContext::Store && name.id.as_str() == self.0),
                PyExpr::ListComp(_) | PyExpr::SetComp(_) | PyExpr::DictComp(_) | PyExpr::Generator(_) => {}
                _ => visitor::walk_expr(self, expr),
            }
        }
    }
    let mut given = Given(name, 0);
    given.visit_body(body);
    given.1
}

/// Whether anything reads the component's own `name`. A lambda's parameter,
/// a comprehension's variable or a function's local of the same name is
/// another thing.
fn is_read(body: &[Stmt], name: &str) -> bool {
    struct Read<'n>(&'n str, bool);
    impl Read<'_> {
        fn defaults(&mut self, parameters: &Parameters) {
            for default in parameters.iter_non_variadic_params().filter_map(|param| param.default.as_deref()) {
                self.visit_expr(default);
            }
        }
        fn comprehension(&mut self, expr: &PyExpr, generators: &[Comprehension]) {
            let hides = generators.iter().any(|generator| {
                let mut names = Vec::new();
                own::target_names(&generator.target, &mut names);
                names.iter().any(|name| name == self.0)
            });
            if hides {
                // Only what it loops over first is worked out outside it.
                self.visit_expr(&generators[0].iter);
            } else {
                visitor::walk_expr(self, expr);
            }
        }
    }
    impl<'s> Visitor<'s> for Read<'_> {
        fn visit_stmt(&mut self, stmt: &'s Stmt) {
            match stmt {
                Stmt::FunctionDef(def) => {
                    let mut locals = Vec::new();
                    bound_names(&def.body, &mut locals);
                    if def.parameters.includes(self.0) || locals.iter().any(|local| local == self.0) {
                        self.defaults(&def.parameters);
                        return;
                    }
                }
                // `n += 1` reads `n` first.
                Stmt::AugAssign(aug) => {
                    self.1 |= matches!(aug.target.as_ref(), PyExpr::Name(name) if name.id.as_str() == self.0);
                }
                _ => {}
            }
            visitor::walk_stmt(self, stmt);
        }
        fn visit_expr(&mut self, expr: &'s PyExpr) {
            match expr {
                PyExpr::Name(name) => self.1 |= name.ctx != ExprContext::Store && name.id.as_str() == self.0,
                PyExpr::Lambda(lambda) if lambda.parameters.as_ref().is_some_and(|params| params.includes(self.0)) => {
                    self.defaults(lambda.parameters.as_ref().expect("checked"));
                }
                PyExpr::ListComp(made) => self.comprehension(expr, &made.generators),
                PyExpr::SetComp(made) => self.comprehension(expr, &made.generators),
                PyExpr::DictComp(made) => self.comprehension(expr, &made.generators),
                PyExpr::Generator(made) => self.comprehension(expr, &made.generators),
                _ => visitor::walk_expr(self, expr),
            }
        }
    }
    let mut read = Read(name, false);
    read.visit_body(body);
    read.1
}
