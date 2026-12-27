//! Calls to the plain functions a file defines (helpers): checked against
//! their signature, and inlined where they build part of a view.

use super::*;

impl<'a> Analyser<'a> {
    /// The helper function a call calls, unless a local name shadows it.
    pub(super) fn helper_of(&self, call: &ast::ExprCall) -> Option<&'a Signature> {
        let PyExpr::Name(name) = call.func.as_ref() else { return None };
        let id = name.id.as_str();
        if self.local(id).is_some()
            || self.current.is_some_and(|current| current.param(id).is_some())
            || self.signals.iter().any(|signal| signal.name == id || signal.setter == id)
        {
            return None;
        }
        self.definition(id).filter(|signature| matches!(signature.defines, Defines::Function(..)))
    }

    /// The JavaScript function (`@js`) a call calls, unless a local name
    /// shadows it.
    pub(super) fn js_of(&self, call: &ast::ExprCall) -> Option<&'a Signature> {
        let PyExpr::Name(name) = call.func.as_ref() else { return None };
        let id = name.id.as_str();
        if self.local(id).is_some()
            || self.current.is_some_and(|current| current.param(id).is_some())
            || self.signals.iter().any(|signal| signal.name == id || signal.setter == id)
        {
            return None;
        }
        self.definition(id).filter(|signature| matches!(signature.defines, Defines::Js(..)))
    }

    /// `format_date(ts)`: a call to a JavaScript function declared with `@js`.
    pub(super) fn js_call(&self, call: &ast::ExprCall, function: &Signature) -> Result<Expr, CompileError> {
        let args = self.js_args(call, function)?.into_iter().map(Some).collect();
        Ok(Expr::Helper { name: function.name.clone(), args, theme: false })
    }

    /// A JavaScript call's arguments, in parameter order, checked like a
    /// helper's. Every parameter gets a value: a default written in Python
    /// is passed, since the JavaScript function cannot see it.
    pub(super) fn js_args(&self, call: &ast::ExprCall, function: &Signature) -> Result<Vec<Expr>, CompileError> {
        let value = |param: Option<&Param>, arg: &PyExpr| match param {
            Some(param) if param.role == PropRole::Callback => self.js_callback(param, arg),
            // A handler given where no `Callable` hint says one goes. A def
            // that only works out a value is passed as the value it is.
            Some(param)
                if matches!(arg, PyExpr::Lambda(_))
                    || matches!(arg, PyExpr::Name(name) if self.own_fn(name.id.as_str()).is_some_and(|own| own.changes)) =>
            {
                Err(CompileError::new(
                    ErrorKind::JsCallbackHint { function: function.name.clone(), param: param.name.clone() },
                    arg.range().start(),
                ))
            }
            _ => self.expr(arg),
        };
        let mut given = self.bind_args_by(call, &function.name, &function.params, value)?.into_iter();
        Ok(function
            .params
            .iter()
            .map(|param| given.next().flatten().or_else(|| param.default.clone()).unwrap_or(Expr::None))
            .collect())
    }

    /// Whether a call produces a value rather than a view: a builtin, a
    /// method, a function imported from Python's library, a helper, one a dict
    /// holds, or a JavaScript function.
    pub(super) fn is_value_call(&self, call: &ast::ExprCall) -> bool {
        (is_python_function(call) && !matches!(call.func.as_ref(), PyExpr::Name(name) if self.builtin_yields(name.id.as_str())))
            || is_method_call(call)
            || self.library_of(call).is_some()
            || self.helper_of(call).is_some()
            || self.js_of(call).is_some()
            || self.record_of(call).is_some()
            || self.dataclass_function(call).is_some()
            || self.held_function(call).is_some()
            || matches!(call.func.as_ref(), PyExpr::Name(name) if self.own_fn(name.id.as_str()).is_some())
    }

    /// A helper call's arguments, in parameter order. A trailing argument
    /// left out is dropped; one in the middle is `None`, for its default.
    pub(super) fn helper_args(
        &self,
        call: &ast::ExprCall,
        helper: &Signature,
    ) -> Result<Vec<Option<Expr>>, CompileError> {
        self.bind_args(call, &helper.name, &helper.params)
    }

    /// `arg`, given to a JavaScript function's `Callable` parameter: a lambda
    /// or a `def` of the component's runs as an event handler does; anything
    /// else, a setter among them, is the value it is.
    fn js_callback(&self, param: &Param, arg: &PyExpr) -> Result<Expr, CompileError> {
        let offset = arg.range().start();
        let arity = |found: usize| match param.arity.filter(|expected| *expected != found) {
            Some(expected) => Err(CompileError::new(ErrorKind::CallbackArity { name: param.name.clone(), expected, found }, offset)),
            None => Ok(()),
        };
        match arg {
            PyExpr::Lambda(lambda) => {
                arity(lambda.parameters.as_ref().map_or(0, |params| params.len()))?;
                let (params, action) = self.lambda(&param.name, lambda)?;
                let at = lambda.body.range().start().to_u32();
                Ok(Expr::Handler(Box::new(Callback::Lambda { params, action, at })))
            }
            PyExpr::Name(name) if self.own_fn(name.id.as_str()).is_some() => {
                let own = self.own_fn(name.id.as_str()).expect("checked");
                let (least, most) = own.takes();
                if let Some(expected) = param.arity.filter(|expected| *expected < least || *expected > most) {
                    return Err(CompileError::new(ErrorKind::CallbackArity { name: param.name.clone(), expected, found: least }, offset));
                }
                Ok(Expr::Handler(Box::new(Callback::Forward(own.name.clone()))))
            }
            _ => self.expr(arg),
        }
    }

    /// A call's arguments, in the order of `params`, the function's.
    pub(super) fn bind_args(
        &self,
        call: &ast::ExprCall,
        name: &str,
        params: &[Param],
    ) -> Result<Vec<Option<Expr>>, CompileError> {
        self.bind_args_by(call, name, params, |_, arg| self.expr(arg))
    }

    /// As `bind_args`, with `work_out` working out each argument, given the
    /// parameter it fills (none for `*args` and `**kwargs`).
    fn bind_args_by(
        &self,
        call: &ast::ExprCall,
        name: &str,
        params: &[Param],
        work_out: impl Fn(Option<&Param>, &PyExpr) -> Result<Expr, CompileError>,
    ) -> Result<Vec<Option<Expr>>, CompileError> {
        let offset = call.range().start();
        let problem = |problem: String| {
            CompileError::new(ErrorKind::HelperArguments { name: name.to_string(), problem }, offset)
        };
        let positional = params.iter().filter(|param| !param.keyword_only).count();
        let rest = params.iter().position(|param| param.collects == Collects::Positional);
        let keywords = params.iter().position(|param| param.collects == Collects::Keywords);
        let mut args: Vec<Option<Expr>> = vec![None; params.len()];
        let given = &call.arguments.args;
        for (index, arg) in given.iter().enumerate() {
            if index >= positional {
                // The rest, `*xs` among them, are `*args`.
                if let Some(rest) = rest {
                    let extra = self.items(&given[index..])?;
                    args[rest] = Some(Expr::Call { function: "tuple".into(), args: vec![extra] });
                    break;
                }
                if matches!(arg, PyExpr::Starred(_)) {
                    return Err(problem("cannot take `*args` here: pass each argument".into()));
                }
                return Err(problem(format!(
                    "takes {positional} positional argument{} but {} were given",
                    if positional == 1 { "" } else { "s" },
                    given.len()
                )));
            }
            if matches!(arg, PyExpr::Starred(_)) {
                return Err(problem("cannot take `*xs` before its named parameters are given: pass each argument".into()));
            }
            args[index] = Some(work_out(params.get(index), arg)?);
        }
        // Keywords no parameter is named for are `**kwargs`.
        let mut extra = Vec::new();
        for keyword in &call.arguments.keywords {
            let filled = keyword
                .arg
                .as_ref()
                .and_then(|name| params.iter().find(|param| param.name == name.as_str() && param.collects == Collects::One));
            let value = work_out(filled, &keyword.value)?;
            let Some(name) = &keyword.arg else {
                if keywords.is_none() {
                    return Err(problem("cannot take `**kwargs` here: pass each argument".into()));
                }
                extra.push(DictEntry::Spread(value));
                continue;
            };
            let named = params.iter().position(|param| param.name == name.as_str() && param.collects == Collects::One);
            let Some(index) = named else {
                // As Python, a positional-only name may still be a `**kwargs` key.
                if keywords.is_some() {
                    extra.push(DictEntry::Pair(name.to_string(), value));
                    continue;
                }
                if params.iter().any(|param| param.name == name.as_str() && param.collects == Collects::ByPosition) {
                    return Err(problem(format!("takes `{name}` by position only: pass it without `{name}=`")));
                }
                return Err(problem(format!("has no parameter `{name}`")));
            };
            if args[index].is_some() {
                return Err(problem(format!("got two values for `{name}`")));
            }
            args[index] = Some(value);
        }
        if let Some(keywords) = keywords
            && !extra.is_empty()
        {
            args[keywords] = Some(Expr::Dict(extra));
        }
        for (param, arg) in params.iter().zip(&args) {
            if arg.is_none() && param.default.is_none() {
                return Err(problem(format!("is missing its argument `{}`", param.name)));
            }
        }
        while args.last().is_some_and(Option::is_none) {
            args.pop();
        }
        Ok(args)
    }

    /// Analyse a helper function: its parameters, then its body
    /// (`statements.rs`).
    pub(super) fn helper(
        mut self,
        func: &ast::StmtFunctionDef,
        signature: &Signature,
    ) -> Result<Definition, CompileError> {
        for param in &signature.params {
            self.locals.push((param.name.clone(), LocalKind::Value));
        }
        // In a test file, a helper is test code: it may find, act and
        // `assert`, and is async if it waits.
        self.in_test = self.test_file;
        self.helper_call = Some(format!("{}({})", signature.name, if signature.params.is_empty() { "" } else { "..." }));
        let waits = self.waiting.contains(&signature.name);
        let names: Vec<String> = signature.params.iter().map(|param| param.name.clone()).collect();
        let (locals, body) = self.helper_body(func, &names)?;
        let params = signature
            .params
            .iter()
            .map(|param| (param.name.clone(), param.default.clone()))
            .collect();
        Ok(Definition::Function { name: signature.name.clone(), params, locals, body, at: func.range().start().to_u32(), waits })
    }

}
