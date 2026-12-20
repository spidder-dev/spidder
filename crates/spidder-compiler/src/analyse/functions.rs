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
        self.definition(id).filter(|signature| signature.defines == Defines::Function)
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
        self.definition(id).filter(|signature| matches!(signature.defines, Defines::Js(_)))
    }

    /// A JavaScript call's arguments, in parameter order, checked like a
    /// helper's. Every parameter gets a value: a default written in Python
    /// is passed, since the JavaScript function cannot see it.
    pub(super) fn js_args(&self, call: &ast::ExprCall, function: &Signature) -> Result<Vec<Expr>, CompileError> {
        let mut given = self.helper_args(call, function)?.into_iter();
        Ok(function
            .params
            .iter()
            .map(|param| given.next().flatten().or_else(|| param.default.clone()).unwrap_or(Expr::None))
            .collect())
    }

    /// Whether a call produces a value rather than a view: a builtin, a
    /// method, a function imported from Python's library, a helper, or a
    /// JavaScript function.
    pub(super) fn is_value_call(&self, call: &ast::ExprCall) -> bool {
        (is_python_function(call) && !matches!(call.func.as_ref(), PyExpr::Name(name) if self.builtin_yields(name.id.as_str())))
            || is_method_call(call)
            || self.library_of(call).is_some()
            || self.helper_of(call).is_some()
            || self.js_of(call).is_some()
            || self.record_of(call).is_some()
            || self.dataclass_function(call).is_some()
    }

    /// A helper call's arguments, in parameter order. A trailing argument
    /// left out is dropped; one in the middle is `None`, for its default.
    pub(super) fn helper_args(
        &self,
        call: &ast::ExprCall,
        helper: &Signature,
    ) -> Result<Vec<Option<Expr>>, CompileError> {
        let offset = call.range().start();
        let problem = |problem: String| {
            CompileError::new(ErrorKind::HelperArguments { name: helper.name.clone(), problem }, offset)
        };
        let positional = helper.params.iter().filter(|param| !param.keyword_only).count();
        let mut args: Vec<Option<Expr>> = vec![None; helper.params.len()];
        for (index, arg) in call.arguments.args.iter().enumerate() {
            if matches!(arg, PyExpr::Starred(_)) {
                return Err(problem("cannot take `*args` here: pass each argument".into()));
            }
            if index >= positional {
                return Err(problem(format!(
                    "takes {positional} positional argument{} but {} were given",
                    if positional == 1 { "" } else { "s" },
                    call.arguments.args.len()
                )));
            }
            args[index] = Some(self.expr(arg)?);
        }
        for keyword in &call.arguments.keywords {
            let Some(name) = &keyword.arg else {
                return Err(problem("cannot take `**kwargs` here: pass each argument".into()));
            };
            let Some(index) = helper.params.iter().position(|param| param.name == name.as_str()) else {
                return Err(problem(format!("has no parameter `{name}`")));
            };
            if args[index].is_some() {
                return Err(problem(format!("got two values for `{name}`")));
            }
            args[index] = Some(self.expr(&keyword.value)?);
        }
        for (param, arg) in helper.params.iter().zip(&args) {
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
