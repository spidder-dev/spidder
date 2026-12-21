//! `match` in a helper: a chain of `if`s on the subject, worked out once.
//!
//! Each `case` is one test. The pattern's checks come first, in Python's
//! order, and the names it binds are set as the test reaches them, so a
//! guard (`case [x, y] if x < y:`) reads them. A pattern compiles to:
//!
//! - a value, `case 1:` or `case Color.RED:`, as `==`; `None`, `True` and
//!   `False` the same, which spidder's `==` keeps apart from `0` and `1`;
//! - a sequence, `case [a, b, *rest]:`, matching a list or tuple, never a
//!   str, of that length;
//! - a mapping, `case {"type": "click", **rest}:`, matching a dict with
//!   those keys;
//! - a class, `case int(n):` or `case Point(x=0, y=y):`, as `isinstance`,
//!   with a builtin's one sub-pattern matched against the subject itself and
//!   a `@dataclass`'s against its fields, positional ones in field order
//!   (more of them than it has fields is a compile error, where Python
//!   raises `TypeError` when an instance reaches the case);
//! - `case x:` binding, `case _:` matching anything, `|` and `as`.

use super::*;
use crate::ir::Statement;
use super::statements::{Body, Flow};

impl<'a> Analyser<'a> {
    pub(super) fn match_statement(
        &self,
        stmt: &ast::StmtMatch,
        body: &mut Body,
        flow: &mut Flow,
    ) -> Result<Statement, CompileError> {
        // The subject, worked out once, in a local no Python code can name.
        body.labels += 1;
        let subject = format!("__subject{}", body.labels);
        let value = self.value(&stmt.subject, body, flow)?;
        body.locals.push(subject.clone());
        flow.assigned.insert(subject.clone());
        let read = Expr::VarRead(subject.clone());

        let mut cases = Vec::new();
        // Where the cases meet after the `match`: each case's end, and the
        // start too unless the last case matches anything.
        let catches_all =
            stmt.cases.last().is_some_and(|case| case.guard.is_none() && irrefutable(&case.pattern));
        let mut after: Option<Flow> = (!catches_all).then(|| flow.clone());
        for (index, case) in stmt.cases.iter().enumerate() {
            // As Python: a case that matches anything leaves the rest unreachable.
            if case.guard.is_none() && irrefutable(&case.pattern) && index + 1 < stmt.cases.len() {
                return Err(CompileError::new(
                    ErrorKind::HelperStatement {
                        found: "a `case` that matches anything before other cases: put `case _:` last",
                    },
                    case.pattern.range().start(),
                ));
            }
            let mut bound = Vec::new();
            let mut checks = Vec::new();
            self.pattern(&case.pattern, &read, &mut checks, &mut bound)?;
            let mut inside = flow.clone();
            inside.assigned.extend(bound.iter().cloned());
            if let Some(guard) = &case.guard {
                checks.push(self.test(guard, body, &inside)?);
            }
            let statements = self.block(&case.body, body, &mut inside)?;
            after = Some(match after {
                Some(other) => Flow::join(other, inside),
                None => inside,
            });
            cases.push((all(checks), statements));
        }
        if let Some(after) = after {
            *flow = after;
        }
        // The last case first, each earlier one an `if` with the rest as its `else`.
        let mut chain: Vec<Statement> = Vec::new();
        for (test, then) in cases.into_iter().rev() {
            if matches!(test, Expr::Bool(true)) && chain.is_empty() {
                chain = then;
                continue;
            }
            chain = vec![Statement::If { test, then, otherwise: chain }];
        }
        // The subject, then the chain.
        let mut statements = vec![Statement::Assign { target: subject, value }];
        statements.extend(chain);
        Ok(Statement::Block(statements))
    }

    /// Push the checks that `value` matches `pattern`, in order, and note
    /// the names it binds.
    fn pattern(
        &self,
        pattern: &ast::Pattern,
        value: &Expr,
        checks: &mut Vec<Expr>,
        bound: &mut Vec<String>,
    ) -> Result<(), CompileError> {
        let at = pattern.range().start();
        let bad = |found: &'static str| Err(CompileError::new(ErrorKind::HelperStatement { found }, at));
        let call = |function: &str, args: Vec<Expr>| Expr::Call { function: function.into(), args };
        match pattern {
            ast::Pattern::MatchValue(matched) => {
                let expected = self.expr(&matched.value)?;
                checks.push(call("eq", vec![value.clone(), expected]));
            }
            ast::Pattern::MatchSingleton(singleton) => {
                let expected = match singleton.value {
                    ast::Singleton::None => Expr::None,
                    ast::Singleton::True => Expr::Bool(true),
                    ast::Singleton::False => Expr::Bool(false),
                };
                checks.push(call("eq", vec![value.clone(), expected]));
            }
            ast::Pattern::MatchAs(matched) => {
                if let Some(inner) = &matched.pattern {
                    self.pattern(inner, value, checks, bound)?;
                }
                if let Some(name) = &matched.name {
                    checks.push(bind(name.as_str(), value.clone(), bound));
                }
            }
            ast::Pattern::MatchOr(or) => {
                // As Python: every alternative binds the same names, and
                // only the last may match anything.
                let names = |pattern: &ast::Pattern| {
                    let mut names = Vec::new();
                    super::statements::pattern_names(pattern, &mut names);
                    names.sort();
                    names
                };
                let first = names(&or.patterns[0]);
                if or.patterns.iter().any(|option| names(option) != first) {
                    return bad("alternatives in a pattern that bind different names");
                }
                if or.patterns[..or.patterns.len() - 1].iter().any(irrefutable) {
                    return bad("an alternative that matches anything before another: put it last");
                }
                let mut options = Vec::new();
                for option in &or.patterns {
                    let mut inner = Vec::new();
                    self.pattern(option, value, &mut inner, bound)?;
                    options.push(all(inner));
                }
                checks.push(Expr::Logical { op: LogicalOp::Or, operands: options, native: true });
            }
            ast::Pattern::MatchSequence(sequence) => {
                let star = sequence.patterns.iter().position(|item| matches!(item, ast::Pattern::MatchStar(_)));
                if sequence.patterns.iter().filter(|item| matches!(item, ast::Pattern::MatchStar(_))).count() > 1 {
                    return bad("a sequence pattern with more than one `*`");
                }
                let fixed = sequence.patterns.len() - usize::from(star.is_some());
                checks.push(call(
                    "pyMatchSequence",
                    vec![value.clone(), Expr::Num(fixed.to_string()), Expr::Bool(star.is_some())],
                ));
                let after = star.map_or(0, |star| sequence.patterns.len() - star - 1);
                for (index, item) in sequence.patterns.iter().enumerate() {
                    let item_value = match star {
                        // After the `*`, counted from the end.
                        Some(star) if index > star => {
                            call("pyAt", vec![value.clone(), Expr::Num(format!("-{}", sequence.patterns.len() - index))])
                        }
                        Some(star) if index == star => {
                            let ast::Pattern::MatchStar(rest) = item else { unreachable!("the star") };
                            if let Some(name) = &rest.name {
                                let rest = call(
                                    "pyMatchRest",
                                    vec![value.clone(), Expr::Num(index.to_string()), Expr::Num(after.to_string())],
                                );
                                checks.push(bind(name.as_str(), rest, bound));
                            }
                            continue;
                        }
                        _ => call("pyAt", vec![value.clone(), Expr::Num(index.to_string())]),
                    };
                    self.pattern(item, &item_value, checks, bound)?;
                }
            }
            ast::Pattern::MatchMapping(mapping) => {
                // Python allows literals and dotted names here: `case {1: x, Color.RED: y}:`.
                let keys = mapping.keys.iter().map(|key| self.expr(key)).collect::<Result<Vec<_>, _>>()?;
                checks.push(call("pyMatchMapping", vec![value.clone(), Expr::List(keys.clone())]));
                for (key, item) in keys.iter().zip(mapping.patterns.iter()) {
                    self.pattern(item, &call("pyAt", vec![value.clone(), key.clone()]), checks, bound)?;
                }
                if let Some(rest) = &mapping.rest {
                    let rest_value = call("pyMatchMappingRest", vec![value.clone(), Expr::List(keys)]);
                    checks.push(bind(rest.as_str(), rest_value, bound));
                }
            }
            ast::Pattern::MatchClass(class) => {
                let PyExpr::Name(name) = class.cls.as_ref() else {
                    return bad("this class pattern: match a builtin type or a `@dataclass`, `case Point(x=0):`");
                };
                let id = name.id.as_str();
                // A `@dataclass`'s fields, in order: what its positional
                // sub-patterns match, as Python's `__match_args__`.
                let fields: Option<Vec<&str>> = self
                    .local(id)
                    .is_none()
                    .then(|| self.definition(id))
                    .flatten()
                    .filter(|signature| signature.defines == Defines::Record)
                    .map(|signature| signature.params.iter().map(|param| param.name.as_str()).collect());
                let record = fields.is_some();
                // Any other class of the app's: matched by its attributes' names.
                let object = self
                    .class_named(id)
                    .is_some_and(|class| matches!(class.form, classes::Form::Plain | classes::Form::Enum));
                let kind = if record || object {
                    Expr::VarRead(id.to_string())
                } else if builtins::TYPES.contains(&id) {
                    Expr::Str(id.to_string())
                } else {
                    return bad("this class pattern: match str, int, float, bool, list, tuple, set, dict or a class of the app's");
                };
                checks.push(call("pyIsinstance", vec![value.clone(), Expr::List(vec![kind])]));
                let positional = &class.arguments.patterns;
                if object && !positional.is_empty() {
                    return bad("a positional pattern on a class that is not a `@dataclass`: name the attribute, `case Stack(items=[]):`");
                }
                if !record && positional.len() > 1 {
                    return bad("more than one positional pattern on a builtin type: `case int(n):` matches the value itself");
                }
                if let Some(fields) = &fields
                    && positional.len() > fields.len()
                {
                    return Err(CompileError::new(
                        ErrorKind::HelperStatement {
                            found: "more positional sub-patterns than the `@dataclass` has fields: name the rest, `case Point(x, y=0):`",
                        },
                        positional[fields.len()].range().start(),
                    ));
                }
                for (index, item) in positional.iter().enumerate() {
                    let item_value = match &fields {
                        Some(fields) => call("pyAttr", vec![value.clone(), Expr::Str(fields[index].to_string())]),
                        None => value.clone(),
                    };
                    self.pattern(item, &item_value, checks, bound)?;
                }
                for keyword in &class.arguments.keywords {
                    let attr = Expr::Str(keyword.attr.to_string());
                    checks.push(call("pyMatchHas", vec![value.clone(), attr.clone()]));
                    self.pattern(&keyword.pattern, &call("pyAttr", vec![value.clone(), attr]), checks, bound)?;
                }
            }
            ast::Pattern::MatchStar(_) => return bad("a `*` pattern outside a sequence"),
        }
        Ok(())
    }
}

/// A name the pattern binds, set where the test reaches it.
fn bind(name: &str, value: Expr, bound: &mut Vec<String>) -> Expr {
    if !bound.iter().any(|known| known == name) {
        bound.push(name.to_string());
    }
    Expr::Bind { name: name.to_string(), value: Box::new(value) }
}

/// Every check, in order: true when there are none.
fn all(mut checks: Vec<Expr>) -> Expr {
    match checks.len() {
        0 => Expr::Bool(true),
        1 => checks.pop().expect("one"),
        _ => Expr::Logical { op: LogicalOp::And, operands: checks, native: true },
    }
}

/// Whether a pattern matches any value: `_`, a bare name, or an `|` with one.
fn irrefutable(pattern: &ast::Pattern) -> bool {
    match pattern {
        ast::Pattern::MatchAs(matched) => matched.pattern.as_deref().is_none_or(irrefutable),
        ast::Pattern::MatchOr(or) => or.patterns.iter().any(irrefutable),
        _ => false,
    }
}
