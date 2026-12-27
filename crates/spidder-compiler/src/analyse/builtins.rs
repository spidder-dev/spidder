//! `map`, `filter` and `isinstance`: builtins that take a function or a type
//! as an argument, which the rest of Python here never passes as a value.

use super::*;

/// The types `isinstance` can check, by their Python names.
pub(super) const TYPES: &[&str] = &["str", "int", "float", "bool", "list", "tuple", "set", "dict"];

impl<'a> Analyser<'a> {
    /// `map(f, items)` or `filter(f, items)`, as a list comprehension:
    /// `[f(x) for x in items]` and `[x for x in items if f(x)]`. Both give
    /// a list, where Python gives an iterator to turn into one.
    pub(super) fn map_or_filter(&self, call: &ast::ExprCall, filter: bool) -> Result<Expr, CompileError> {
        let offset = call.range().start();
        let name = if filter { "filter" } else { "map" };
        let bad = |problem: &'static str| CompileError::new(ErrorKind::FunctionArgument { function: name, problem }, offset);
        if !call.arguments.keywords.is_empty() {
            return Err(bad("takes no keyword arguments"));
        }
        let [function, items] = call.arguments.args.as_ref() else {
            return Err(bad("takes a function and one list here: `map(str, items)`"));
        };
        // A name no Python code can write, unique per nesting depth.
        let var = format!("__each{}", self.locals.len());
        let source = self.iterable(self.expr(items)?);
        let (var, body) = match function {
            // `filter(None, items)`: the items that are true.
            PyExpr::NoneLiteral(_) if filter => (var.clone(), Expr::VarRead(var)),
            PyExpr::Lambda(lambda) => {
                let params = lambda.parameters.as_deref();
                let param = match params {
                    Some(params)
                        // A default is never used: the argument is given.
                        if params.args.len() == 1
                            && params.vararg.is_none()
                            && params.kwarg.is_none()
                            && params.posonlyargs.is_empty()
                            && params.kwonlyargs.is_empty() =>
                    {
                        params.args[0].parameter.name.to_string()
                    }
                    _ => return Err(bad("takes a lambda of one argument")),
                };
                let body = self.with_local(&param, LocalKind::Value).expr(&lambda.body)?;
                (param, body)
            }
            other => {
                let item = Expr::VarRead(var.clone());
                let body = self.call_value(other, item).ok_or_else(|| {
                    bad("takes a lambda, a builtin such as `str` or `len`, a method such as `str.upper`, or a function of this app")
                })??;
                (var, body)
            }
        };
        Ok(if filter {
            Expr::Comprehension {
                elt: Box::new(Expr::VarRead(var.clone())),
                var,
                unpack: Vec::new(),
                source: Box::new(source),
                conditions: vec![self.truthy(body)],
            }
        } else {
            Expr::Comprehension { elt: Box::new(body), var, unpack: Vec::new(), source: Box::new(source), conditions: Vec::new() }
        })
    }

    /// `function(a, b)` for a function named as a value and given two
    /// arguments: `max` or `min`, or a helper or `@js` function that takes two.
    pub(super) fn call_value_two(&self, function: &PyExpr, args: Vec<Expr>) -> Option<Result<Expr, CompileError>> {
        let PyExpr::Name(name) = function else { return None };
        let id = name.id.as_str();
        if self.local(id) == Some(LocalKind::Function) {
            return Some(Ok(Expr::Helper { name: id.to_string(), args: args.into_iter().map(Some).collect(), theme: false }));
        }
        if self.local(id).is_some() {
            return None;
        }
        if let Some((_, runtime, fewest, most)) =
            FUNCTIONS.iter().find(|(python, ..)| *python == id).filter(|_| !self.builtin_yields(id))
        {
            return (*fewest <= 2 && *most >= 2 && matches!(id, "max" | "min"))
                .then(|| Ok(Expr::Call { function: runtime.to_string(), args }));
        }
        let function = self.definition(id)?;
        if !matches!(function.defines, Defines::Function(..) | Defines::Js(..)) {
            return None;
        }
        let positional = function.params.iter().take_while(|param| !param.keyword_only).count();
        if positional < 2 || function.params.iter().skip(2).any(|param| param.default.is_none()) {
            return Some(Err(CompileError::new(
                ErrorKind::HelperArguments { name: id.to_string(), problem: "is given two values here, so it must take two arguments".into() },
                name.range().start(),
            )));
        }
        let mut given: Vec<Option<Expr>> = args.into_iter().map(Some).collect();
        if matches!(function.defines, Defines::Js(..)) {
            given.extend(function.params.iter().skip(2).map(|param| param.default.clone()));
        }
        Some(Ok(Expr::Helper { name: id.to_string(), args: given, theme: reads_theme(function) }))
    }

    /// `function(item)` for a function named as a value: a builtin (`str`,
    /// `len`), a `str` method (`str.upper`), a helper or a `@js` function.
    /// `None` if `function` is none of those.
    pub(super) fn call_value(&self, function: &PyExpr, item: Expr) -> Option<Result<Expr, CompileError>> {
        let offset = function.range().start();
        match function {
            // `str.upper`: the method, on the item.
            PyExpr::Attribute(attribute)
                if matches!(attribute.value.as_ref(), PyExpr::Name(name) if name.id.as_str() == "str") =>
            {
                let (_, runtime, fewest, _) =
                    METHODS.iter().find(|(method, ..)| *method == attribute.attr.as_str())?;
                (*fewest == 0).then(|| Ok(Expr::Call { function: runtime.to_string(), args: vec![item] }))
            }
            PyExpr::Name(name) => {
                let id = name.id.as_str();
                // A function this helper defined inside itself, given one item.
                if self.local(id) == Some(LocalKind::Function) {
                    return Some(Ok(Expr::Helper { name: id.to_string(), args: vec![Some(item)], theme: false }));
                }
                if self.local(id).is_some() {
                    return None;
                }
                let builtin = match id {
                    "len" => Some(Builtin::Len),
                    "list" => Some(Builtin::List),
                    "reversed" => Some(Builtin::Reversed),
                    "sorted" => Some(Builtin::Sorted),
                    _ => None,
                };
                if let Some(func) = builtin {
                    return Some(Ok(Expr::Builtin { func, arg: Box::new(item) }));
                }
                if let Some((_, runtime, fewest, most)) =
                    FUNCTIONS.iter().find(|(python, ..)| *python == id).filter(|_| !self.builtin_yields(id))
                {
                    return (*fewest <= 1 && *most >= 1)
                        .then(|| Ok(Expr::Call { function: runtime.to_string(), args: vec![item] }));
                }
                let function = self.definition(id)?;
                match function.defines {
                    Defines::Function(..) | Defines::Js(..) => {}
                    _ => return None,
                }
                // A helper that waits for the page is called with `await`,
                // which a function given as a value is not.
                if self.waiting.iter().any(|name| name == id) {
                    return Some(Err(CompileError::new(
                        ErrorKind::TestWaitsInside { name: format!("{id}()"), inside: "a function given as a value" },
                        offset,
                    )));
                }
                // Called with one argument: the rest must have defaults.
                let first = function.params.first().filter(|param| !param.keyword_only);
                let rest_default = function.params.iter().skip(1).all(|param| param.default.is_some());
                if first.is_none() || !rest_default {
                    return Some(Err(CompileError::new(
                        ErrorKind::HelperArguments {
                            name: id.to_string(),
                            problem: "is given one item at a time here, so it must take one argument".into(),
                        },
                        offset,
                    )));
                }
                let mut args = vec![Some(item)];
                if matches!(function.defines, Defines::Js(..)) {
                    // JavaScript cannot see Python's defaults: pass them.
                    args.extend(function.params.iter().skip(1).map(|param| param.default.clone()));
                }
                Some(Ok(Expr::Helper { name: id.to_string(), args, theme: reads_theme(function) }))
            }
            _ => None,
        }
    }

    /// `isinstance(value, int)` or `isinstance(value, (int, float))`.
    pub(super) fn isinstance(&self, call: &ast::ExprCall) -> Result<Expr, CompileError> {
        let offset = call.range().start();
        let bad = |problem: &'static str| {
            CompileError::new(ErrorKind::FunctionArgument { function: "isinstance", problem }, offset)
        };
        let [value, types] = call.arguments.args.as_ref() else {
            return Err(bad("takes a value and a type: `isinstance(x, int)`"));
        };
        if !call.arguments.keywords.is_empty() {
            return Err(bad("takes no keyword arguments"));
        }
        let names: Vec<&PyExpr> = match types {
            PyExpr::Tuple(tuple) => tuple.elts.iter().collect(),
            one => vec![one],
        };
        let names = names
            .into_iter()
            .map(|name| match name {
                PyExpr::Name(name) if TYPES.contains(&name.id.as_str()) => Ok(Expr::Str(name.id.to_string())),
                // One of the app's classes: the class itself.
                PyExpr::Name(name)
                    if self.class_named(name.id.as_str()).is_some_and(|class| {
                        matches!(class.form, classes::Form::Plain | classes::Form::Record | classes::Form::Enum)
                    }) =>
                {
                    Ok(Expr::VarRead(name.id.to_string()))
                }
                _ => Err(bad("checks str, int, float, bool, list, tuple, set, dict and a class of the app's, or a tuple of them: `(int, float)`")),
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Expr::Call { function: "pyIsinstance".into(), args: vec![self.expr(value)?, Expr::List(names)] })
    }
}
