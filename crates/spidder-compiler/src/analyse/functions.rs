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

    /// Whether a call produces a value rather than a view: a builtin, a
    /// method, a function imported from Python's library, or a helper.
    pub(super) fn is_value_call(&self, call: &ast::ExprCall) -> bool {
        is_python_function(call)
            || is_method_call(call)
            || self.library_of(call).is_some()
            || self.helper_of(call).is_some()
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

    /// Analyse a helper function's body: assignments, then `return`.
    pub(super) fn helper(
        mut self,
        func: &ast::StmtFunctionDef,
        signature: &Signature,
    ) -> Result<Definition, CompileError> {
        for param in &signature.params {
            self.locals.push((param.name.clone(), LocalKind::Value));
        }
        let mut body = Vec::new();
        let mut result = None;
        for (index, stmt) in func.body.iter().enumerate() {
            let bad = |found| Err(CompileError::new(ErrorKind::HelperStatement { found }, stmt.range().start()));
            if result.is_some() {
                return bad("code after `return`");
            }
            match stmt {
                // A docstring.
                Stmt::Expr(expr) if index == 0 && matches!(expr.value.as_ref(), PyExpr::StringLiteral(_)) => {}
                Stmt::Assign(assign) => {
                    let [PyExpr::Name(target)] = assign.targets.as_slice() else {
                        return bad("an assignment to anything but one name");
                    };
                    let value = self.expr(&assign.value)?;
                    let name = target.id.to_string();
                    if self.local(&name).is_none() {
                        self.locals.push((name.clone(), LocalKind::Value));
                    }
                    body.push((name, value));
                }
                Stmt::Return(ret) => {
                    result = Some(match ret.value.as_deref() {
                        Some(value) => self.expr(value)?,
                        None => Expr::None,
                    });
                }
                Stmt::If(_) => return bad("an `if` statement"),
                Stmt::For(_) | Stmt::While(_) => {
                    return bad("a loop (build lists with `[x for x in items]`)");
                }
                _ => return bad("this statement"),
            }
        }
        let Some(result) = result else {
            return Err(CompileError::new(
                ErrorKind::HelperStatement { found: "a body without a final `return`" },
                func.name.range().start(),
            ));
        };
        let params = signature
            .params
            .iter()
            .map(|param| (param.name.clone(), param.default.clone()))
            .collect();
        Ok(Definition::Function { name: signature.name.clone(), params, body, result })
    }

}
