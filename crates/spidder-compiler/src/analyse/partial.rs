//! `functools.partial(f, *args, **kwargs)`, read as the lambda it stands
//! for before anything else reads the file: `partial(save, row)` is
//! `lambda: save(row)` when `save` takes one argument, and `lambda value:
//! save(row, value)` when it takes two. So a partial goes wherever a lambda
//! goes (a handler, a `key=`, a callback prop, `map()`), and costs nothing
//! when it runs. As a lambda's, its arguments are read when it is called.
//!
//! The function must be one whose parameters are known here: one the file
//! defines, at its top or inside the function the partial is in, a setter
//! of `state()`, or a parameter typed `Callable[[...], ...]`.

use std::cell::RefCell;

use ruff_python_ast::visitor::transformer::{Transformer, walk_expr, walk_stmt};
use ruff_python_ast::{self as ast, AtomicNodeIndex, Expr as PyExpr, ExprContext, Stmt};
use ruff_text_size::{Ranged, TextRange};

use crate::error::{CompileError, ErrorKind};

/// A function's parameters: each one's name and default, if it has one.
#[derive(Clone)]
struct Params(Vec<(String, Option<PyExpr>)>);

/// The functions a scope knows: each one's name, and its parameters when
/// they are known.
type Scope = Vec<(String, Option<Params>)>;

/// Rewrite every `partial(...)` in `suite` as a lambda. A file that does
/// not import `partial` is left as it is.
pub(super) fn rewrite(suite: &mut [Stmt]) -> Result<(), CompileError> {
    let mut names = Vec::new();
    let mut modules = Vec::new();
    for stmt in suite.iter() {
        match stmt {
            Stmt::ImportFrom(import) if import.module.as_ref().is_some_and(|module| module.as_str() == "functools") => {
                for alias in &import.names {
                    if alias.name.as_str() == "partial" {
                        names.push(alias.asname.as_ref().unwrap_or(&alias.name).to_string());
                    }
                }
            }
            Stmt::Import(import) => {
                for alias in &import.names {
                    if alias.name.as_str() == "functools" {
                        modules.push(alias.asname.as_ref().unwrap_or(&alias.name).to_string());
                    }
                }
            }
            _ => {}
        }
    }
    if names.is_empty() && modules.is_empty() {
        return Ok(());
    }
    let mut top = Vec::new();
    for stmt in suite.iter() {
        defined(stmt, &mut top);
    }
    let rewriter = Rewriter { names, modules, scopes: RefCell::new(vec![top]), error: RefCell::new(None) };
    for stmt in suite.iter_mut() {
        rewriter.visit_stmt(stmt);
    }
    match rewriter.error.into_inner() {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// The functions a statement defines, with their parameters: a `def`,
/// `name = lambda ...`, and the setter of `value, set_value = state(...)`.
fn defined(stmt: &Stmt, out: &mut Scope) {
    match stmt {
        Stmt::FunctionDef(func) => out.push((func.name.to_string(), params_of(&func.parameters))),
        Stmt::Assign(assign) => match (assign.targets.as_slice(), assign.value.as_ref()) {
            ([PyExpr::Name(name)], PyExpr::Lambda(lambda)) => {
                let params = lambda.parameters.as_deref().map_or(Some(Params(Vec::new())), params_of);
                out.push((name.id.to_string(), params));
            }
            ([PyExpr::Tuple(pair)], PyExpr::Call(call))
                if matches!(call.func.as_ref(), PyExpr::Name(name) if matches!(name.id.as_str(), "state" | "saved_state")) =>
            {
                if let [_, PyExpr::Name(setter)] = pair.elts.as_slice() {
                    out.push((setter.id.to_string(), Some(Params(vec![("value".into(), None)]))));
                }
            }
            // Any other name set here hides one of the same name outside.
            (targets, _) => {
                for target in targets {
                    if let PyExpr::Name(name) = target {
                        out.push((name.id.to_string(), None));
                    }
                }
            }
        },
        _ => {}
    }
}

/// A function's parameters, if each is a plain one: no `*args`,
/// `**kwargs`, keyword-only or positional-only parameters.
fn params_of(parameters: &ast::Parameters) -> Option<Params> {
    if parameters.vararg.is_some() || parameters.kwarg.is_some() || !parameters.kwonlyargs.is_empty() || !parameters.posonlyargs.is_empty() {
        return None;
    }
    Some(Params(parameters.args.iter().map(|arg| (arg.parameter.name.to_string(), arg.default.as_deref().cloned())).collect()))
}

/// `Callable[[A, B], R]`: as many parameters as it lists.
fn callable_params(annotation: &PyExpr) -> Option<Params> {
    let PyExpr::Subscript(subscript) = annotation else { return None };
    let named = match subscript.value.as_ref() {
        PyExpr::Name(name) => name.id.as_str() == "Callable",
        PyExpr::Attribute(attribute) => attribute.attr.as_str() == "Callable",
        _ => false,
    };
    let PyExpr::Tuple(parts) = subscript.slice.as_ref() else { return None };
    let (true, [PyExpr::List(args), _]) = (named, parts.elts.as_slice()) else { return None };
    Some(Params((0..args.elts.len()).map(|i| (format!("arg{i}"), None)).collect()))
}

struct Rewriter {
    /// The names `partial` is imported as.
    names: Vec<String>,
    /// The names `functools` is imported as.
    modules: Vec<String>,
    /// The functions known in each enclosing scope, the innermost last.
    scopes: RefCell<Vec<Scope>>,
    error: RefCell<Option<CompileError>>,
}

impl Rewriter {
    fn is_partial(&self, func: &PyExpr) -> bool {
        match func {
            PyExpr::Name(name) => self.names.iter().any(|known| known == name.id.as_str()),
            PyExpr::Attribute(attribute) => {
                attribute.attr.as_str() == "partial"
                    && matches!(attribute.value.as_ref(), PyExpr::Name(module) if self.modules.iter().any(|known| known == module.id.as_str()))
            }
            _ => false,
        }
    }

    /// The parameters of the function `name` names here, if known.
    fn lookup(&self, name: &str) -> Option<Option<Params>> {
        self.scopes.borrow().iter().rev().find_map(|scope| scope.iter().rev().find(|(known, _)| known == name).map(|(_, params)| params.clone()))
    }

    fn fail(&self, problem: String, at: TextRange) {
        let mut error = self.error.borrow_mut();
        if error.is_none() {
            *error = Some(CompileError::new(ErrorKind::Partial { problem }, at.start()));
        }
    }

    /// `partial(f, a)` as `lambda b: f(a, b)`, and `partial(f, b=1)` as
    /// `lambda a: f(a, b=1)`.
    fn lambda(&self, call: &ast::ExprCall) -> Option<PyExpr> {
        let range = call.range();
        let Some((first, given)) = call.arguments.args.split_first() else {
            self.fail("`partial()` takes the function first: `partial(save, row)`".into(), range);
            return None;
        };
        let PyExpr::Name(function) = first else {
            self.fail("`partial()` takes a function by its name: one this file defines, or a setter".into(), first.range());
            return None;
        };
        let name = function.id.as_str();
        let Some(Some(Params(params))) = self.lookup(name) else {
            self.fail(
                format!("`partial({name}, ...)`: spidder needs to know what `{name}` takes. Use a function this file defines, a setter, or write the lambda: `lambda x: {name}(..., x)`"),
                first.range(),
            );
            return None;
        };
        if let Some(arg) = given.iter().find(|arg| matches!(arg, PyExpr::Starred(_))) {
            self.fail("`partial()` takes its arguments written out, not `*args`".into(), arg.range());
            return None;
        }
        if given.len() > params.len() {
            self.fail(format!("`partial({name}, ...)` gives {} arguments, and `{name}` takes {}", given.len(), params.len()), range);
            return None;
        }
        // What `partial()` gives each parameter, and whether by name.
        let mut filled: Vec<Option<(PyExpr, bool)>> = given.iter().cloned().map(|value| Some((value, false))).collect();
        filled.resize(params.len(), None);
        for keyword in &call.arguments.keywords {
            let Some(arg) = &keyword.arg else {
                self.fail("`partial()` takes its arguments written out, not `**kwargs`".into(), keyword.range());
                return None;
            };
            let Some(at) = params.iter().position(|(param, _)| param == arg.as_str()) else {
                self.fail(format!("`{name}` has no parameter `{arg}`"), keyword.range());
                return None;
            };
            if filled[at].is_some() {
                self.fail(format!("`partial({name}, ...)` gives `{arg}` twice"), keyword.range());
                return None;
            }
            filled[at] = Some((keyword.value.clone(), true));
        }
        // CPython's partial passes what it was given by name after the
        // arguments of the call, so the parameters after the first of them
        // can only be given by name: they are not the lambda's.
        let first_named = filled.iter().position(|value| matches!(value, Some((_, true)))).unwrap_or(params.len());
        let node = AtomicNodeIndex::default;
        let identifier = |id: &str| ast::Identifier { id: id.into(), range, node_index: node() };
        let read = |id: &str| PyExpr::Name(ast::ExprName { node_index: node(), range, id: id.into(), ctx: ExprContext::Load });
        let mut lambda_params = Vec::new();
        let mut args = Vec::new();
        let mut keywords = Vec::new();
        for (at, ((param, default), value)) in params.iter().zip(filled).enumerate() {
            match value {
                Some((value, false)) => args.push(value),
                Some((value, true)) => keywords.push(ast::Keyword { range, node_index: node(), arg: Some(identifier(param)), value }),
                None if at < first_named => {
                    let own = format!("__{param}");
                    lambda_params.push(ast::ParameterWithDefault {
                        range,
                        node_index: node(),
                        parameter: ast::Parameter { range, node_index: node(), name: identifier(&own), annotation: None },
                        default: default.clone().map(Box::new),
                    });
                    args.push(read(&own));
                }
                // Its own default.
                None if default.is_some() => {}
                None => {
                    let named = &params[first_named].0;
                    self.fail(
                        format!("`partial({name}, ...)` gives `{named}` by name, so `{param}` after it can only be given by name too: give it in the `partial()`"),
                        range,
                    );
                    return None;
                }
            }
        }
        let body = PyExpr::Call(ast::ExprCall {
            node_index: node(),
            range_start: range.start(),
            func: Box::new(first.clone()),
            arguments: ast::Arguments { range: call.arguments.range, node_index: node(), args: args.into(), keywords: keywords.into() },
        });
        let parameters = (!lambda_params.is_empty()).then(|| {
            Box::new(ast::Parameters {
                range,
                node_index: node(),
                posonlyargs: Default::default(),
                args: lambda_params.into(),
                vararg: None,
                kwonlyargs: Default::default(),
                kwarg: None,
            })
        });
        Some(PyExpr::Lambda(ast::ExprLambda { node_index: node(), range, parameters, body: Box::new(body) }))
    }
}

impl Transformer for Rewriter {
    fn visit_stmt(&self, stmt: &mut Stmt) {
        let Stmt::FunctionDef(func) = stmt else {
            walk_stmt(self, stmt);
            return;
        };
        // Inside a function: its own functions, setters and typed callbacks too.
        let mut scope = Vec::new();
        for param in func.parameters.args.iter().chain(func.parameters.kwonlyargs.iter()) {
            let params = param.parameter.annotation.as_deref().and_then(callable_params);
            scope.push((param.parameter.name.to_string(), params));
        }
        for inner in &func.body {
            defined(inner, &mut scope);
        }
        self.scopes.borrow_mut().push(scope);
        walk_stmt(self, stmt);
        self.scopes.borrow_mut().pop();
    }

    fn visit_expr(&self, expr: &mut PyExpr) {
        walk_expr(self, expr);
        if let PyExpr::Call(call) = expr
            && self.is_partial(&call.func)
            && let Some(lambda) = self.lambda(call)
        {
            *expr = lambda;
        }
    }
}
