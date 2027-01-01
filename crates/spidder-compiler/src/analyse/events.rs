//! Event handlers: `on_click=lambda: ...` and the like, and the actions a
//! handler may take (set state, call a callback, start a request).

use super::*;

impl<'a> Analyser<'a> {
    /// Analyse an element's `on_click=lambda: set_count(count + 1)`, its
    /// `on_input=lambda text: set_name(text)`, or `on_click=on_save` passing
    /// on a callback prop.
    /// `files` says the element is a file input, whose `on_change` and
    /// `on_input` give the files picked, as a drop's does.
    pub(super) fn handler(&self, name: &str, tag: &str, files: bool, value: &PyExpr) -> Result<Handler, CompileError> {
        let offset = value.range().start();
        let event = name.trim_start_matches("on_").to_string();
        let has_value = gives_value(&event, tag);
        // What was typed or picked only exists on a form control.
        if matches!(event.as_str(), "input" | "change") && !FORM_CONTROLS.contains(&tag) {
            return Err(CompileError::new(
                ErrorKind::ValueEventOnElement { name: name.to_string(), tag: tag.to_string() },
                offset,
            ));
        }

        let (callback, gives_value) = match value {
            PyExpr::Lambda(lambda) => {
                let count = lambda.parameters.as_ref().map_or(0, |params| params.len());
                if count > 1 {
                    return Err(CompileError::new(
                        ErrorKind::HandlerTooManyParams { name: name.to_string() },
                        offset,
                    ));
                }
                if count == 1 && !has_value {
                    return Err(CompileError::new(
                        ErrorKind::HandlerParams {
                            name: name.to_string(),
                            more: value_events_more(tag),
                        },
                        offset,
                    ));
                }
                // Files come as a list (see the codegen's `__rt.files`), and
                // a loaded image's size as a dict.
                let given = if event == "drop" || (files && matches!(event.as_str(), "change" | "input")) {
                    Some(Kind::List)
                } else if tag == "img" && event == "load" {
                    Some(Kind::Dict)
                } else {
                    None
                };
                let (params, action) = self.lambda_given(name, lambda, given)?;
                let gives = !params.is_empty();
                let at = lambda.body.range().start().to_u32();
                (Callback::Lambda { params, action, at }, gives)
            }
            PyExpr::Name(callee)
                if self.prop(callee.id.as_str())
                    .is_some_and(|prop| prop.role == PropRole::Callback) =>
            {
                let prop = self.prop(callee.id.as_str()).expect("checked");
                // A value event hands its value on, unless the callback is
                // declared to take none; other events hand on nothing.
                let wants = if has_value { 1 } else { 0 };
                match prop.arity {
                    Some(arity) if arity > wants || (!has_value && arity != 0) => {
                        return Err(CompileError::new(
                            ErrorKind::CallbackArity {
                                name: prop.name.clone(),
                                expected: arity,
                                found: wants,
                            },
                            offset,
                        ));
                    }
                    _ => {}
                }
                let gives = has_value && prop.arity != Some(0);
                (Callback::Forward(callee.id.to_string()), gives)
            }
            // `on_input=set_text`: the setter gets the event's value.
            PyExpr::Name(callee) if self.is_setter(callee.id.as_str()) || self.is_copier(callee.id.as_str()) => {
                if !has_value {
                    return Err(CompileError::new(
                        ErrorKind::SetterNeedsValue { setter: callee.id.to_string(), event: name.to_string() },
                        offset,
                    ));
                }
                (Callback::Forward(callee.id.to_string()), true)
            }
            // `on_click=upload.cancel`.
            PyExpr::Attribute(attr) => match self.cancel(attr, true) {
                Some(action) => {
                    let at = attr.range().start().to_u32();
                    (Callback::Lambda { params: Vec::new(), action, at }, false)
                }
                None => {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedHandler { name: name.to_string() },
                        offset,
                    ));
                }
            },
            // `on_click=save`, `on_input=search`: a function the component
            // defines, given the event's value if it takes one.
            PyExpr::Name(callee) if self.own_fn(callee.id.as_str()).is_some() => {
                let own = self.own_fn(callee.id.as_str()).expect("checked");
                let (least, most) = own.takes();
                let wants = usize::from(has_value);
                if least > wants {
                    let kind = if has_value {
                        ErrorKind::DefHandlerTooManyParams { name: name.to_string(), function: own.name.clone() }
                    } else {
                        ErrorKind::DefHandlerParams { name: name.to_string(), function: own.name.clone(), more: value_events_more(tag) }
                    };
                    return Err(CompileError::new(kind, offset));
                }
                (Callback::Forward(own.name.clone()), has_value && most >= 1)
            }
            // `on_click=reload`: takes nothing, so gets nothing.
            PyExpr::Name(callee) if self.is_function(callee.id.as_str()) => {
                (Callback::Forward(callee.id.to_string()), false)
            }
            // `on_submit=send(...)`, `on_click=save()`: called while the page
            // is built, where the function itself was meant.
            PyExpr::Call(call) if self.handler_called(name, call, has_value).is_some() => {
                return Err(self.handler_called(name, call, has_value).expect("checked"));
            }
            _ => {
                return Err(CompileError::new(
                    ErrorKind::UnsupportedHandler { name: name.to_string() },
                    offset,
                ));
            }
        };
        Ok(Handler { event, callback, gives_value })
    }

    /// `on_submit=send(...)` or `on_click=save()`, where the call is to a
    /// setter, a callback prop or a function of the component's: the error
    /// that says to pass the function, not what it gives.
    pub(super) fn handler_called(&self, name: &str, call: &ast::ExprCall, has_value: bool) -> Option<CompileError> {
        let PyExpr::Name(callee) = call.func.as_ref() else { return None };
        let callee = callee.id.as_str();
        let callable = self.is_setter(callee)
            || self.prop(callee).is_some_and(|prop| prop.role == PropRole::Callback)
            || self.own_fn(callee).is_some()
            || self.is_function(callee);
        if !callable {
            return None;
        }
        let (args, fix) = if has_value && self.is_setter(callee) {
            (
                if call.arguments.is_empty() { "" } else { "..." },
                format!("Pass the setter itself, which gets the event's value: `{name}={callee}`, or `{name}=lambda value: {callee}(...)`"),
            )
        } else if call.arguments.is_empty() {
            ("", format!("Pass the function itself: `{name}={callee}`"))
        } else {
            ("...", format!("Wrap the call in a lambda, `{name}=lambda: {callee}(...)`, or call it in a `def` and pass that"))
        };
        Some(CompileError::new(
            ErrorKind::HandlerCalled { name: name.to_string(), callee: callee.to_string(), args, fix },
            call.range().start(),
        ))
    }

    /// Analyse `lambda a, b: set_x(...)` or `lambda: on_select(...)`.
    ///
    /// `name` is the handler or callback prop it is passed to, for errors.
    /// Parameters are plain values inside the body.
    pub(super) fn lambda(&self, name: &str, lambda: &ast::ExprLambda) -> Result<(Vec<String>, Action), CompileError> {
        self.lambda_given(name, lambda, None)
    }

    /// `lambda`, its one parameter given a value of a known kind.
    fn lambda_given(
        &self,
        name: &str,
        lambda: &ast::ExprLambda,
        given: Option<Kind>,
    ) -> Result<(Vec<String>, Action), CompileError> {
        let offset = lambda.range().start();
        let unsupported =
            || CompileError::new(ErrorKind::UnsupportedHandler { name: name.to_string() }, offset);

        let mut params = Vec::new();
        let mut scope = self.clone();
        scope.in_lambda = true;
        if let Some(parameters) = &lambda.parameters {
            if parameters.vararg.is_some()
                || parameters.kwarg.is_some()
                || !parameters.posonlyargs.is_empty()
                || !parameters.kwonlyargs.is_empty()
                || parameters.args.iter().any(|param| param.default.is_some())
            {
                return Err(unsupported());
            }
            for param in &parameters.args {
                let param = param.parameter.name.to_string();
                scope = scope.with_local(&param, LocalKind::Value);
                if let Some(kind) = given {
                    scope.kinds_here.push((param.clone(), kind));
                }
                params.push(param);
            }
        }

        let action = scope.action(name, &lambda.body, offset)?;
        Ok((params, action))
    }

    /// Analyse a lambda's body: a call, a tuple of calls, or a call under
    /// `if ... else`.
    pub(super) fn action(&self, name: &str, body: &PyExpr, offset: TextSize) -> Result<Action, CompileError> {
        let unsupported =
            || CompileError::new(ErrorKind::UnsupportedHandler { name: name.to_string() }, offset);
        let call = match body {
            PyExpr::Call(call) => call,
            // `(add(), set_text(""))`.
            PyExpr::Tuple(tuple) if !tuple.elts.is_empty() => {
                let actions = tuple
                    .elts
                    .iter()
                    .map(|elt| self.action(name, elt, elt.range().start()))
                    .collect::<Result<_, _>>()?;
                return Ok(Action::Sequence(actions));
            }
            // `add() if ready else None`.
            PyExpr::If(cond) => {
                let test = self.truthy(self.expr(&cond.test)?);
                let then = Box::new(self.action(name, &cond.body, cond.body.range().start())?);
                let otherwise = match cond.orelse.as_ref() {
                    PyExpr::NoneLiteral(_) => None,
                    other => Some(Box::new(self.action(name, other, other.range().start())?)),
                };
                return Ok(Action::If { test, then, otherwise });
            }
            _ => return Err(unsupported()),
        };
        let scope = self;
        // `lambda: requests.post(url)`: not in the browser.
        if let Some(err) = scope.import_error(&call.func) {
            return Err(err);
        }
        // `lambda: todos.append(x)` is the classic bug; explain it.
        if let Some(err) = scope.mutation_error(call) {
            return Err(err);
        }
        // `lambda: shuffle(cards)` is the same bug: say what to do instead.
        if scope.library_function(call).is_some_and(|function| function.runtime == "pyRandomShuffle") {
            return Err(scope.expr(body).expect_err("shuffle() is never a value"));
        }
        // `upload.cancel()`.
        if let PyExpr::Attribute(attr) = call.func.as_ref() {
            return scope.cancel(attr, call.arguments.is_empty()).ok_or_else(unsupported);
        }
        let PyExpr::Name(callee) = call.func.as_ref() else {
            return Err(unsupported());
        };
        // `lambda: delete("/api/x")`: a request is declared in the body.
        if let Some(error) = scope.request_misplaced(call) {
            return Err(error);
        }
        // `navigate("/users/" + id)`, `navigate(url, replace=True)`.
        if callee.id.as_str() == "navigate" {
            return scope.navigate(call);
        }
        // `focus(tab_id)`, unless the app has a `focus` of its own.
        if callee.id.as_str() == "focus" && scope.spidders("focus") {
            let [id] = call.arguments.args.as_ref() else {
                return Err(CompileError::new(ErrorKind::FocusArity, call.range().start()));
            };
            if !call.arguments.keywords.is_empty() {
                return Err(CompileError::new(ErrorKind::FocusArity, call.range().start()));
            }
            return Ok(Action::Focus { id: scope.expr(id)? });
        }
        // `set_theme("dark")`, unless the app has a `set_theme` of its own.
        if callee.id.as_str() == "set_theme" && !scope.builtin_yields("set_theme") {
            return match scope.expr(body)? {
                Expr::Call { mut args, .. } => Ok(Action::SetTheme { choice: args.remove(0) }),
                _ => unreachable!("set_theme(choice) is a call"),
            };
        }
        // `copy_text(text)`: a JavaScript function declared with `@js`.
        if let Some(function) = scope.js_of(call) {
            let args = scope.js_args(call, function)?;
            return Ok(Action::Call { callback: function.name.clone(), args });
        }
        if !call.arguments.keywords.is_empty() {
            return Err(unsupported());
        }
        let callee_at = callee.range().start();
        let callee = callee.id.to_string();
        let args = call
            .arguments
            .args
            .iter()
            .map(|arg| scope.expr(arg))
            .collect::<Result<Vec<_>, _>>()?;

        if let Some(prop) = scope.prop(&callee).filter(|prop| prop.role == PropRole::Callback) {
            if let Some(expected) = prop.arity
                && args.len() != expected {
                    return Err(CompileError::new(
                        ErrorKind::CallbackArity { name: callee, expected, found: args.len() },
                        call.range().start(),
                    ));
                }
            return Ok(Action::Call { callback: callee, args });
        }
        // `save()`, `add(item)`: a function the component defines.
        if let Some(own) = scope.own_fn(&callee) {
            let (least, most) = own.takes();
            if args.len() < least || args.len() > most {
                return Err(CompileError::new(
                    ErrorKind::CallbackArity { name: callee, expected: most, found: args.len() },
                    call.range().start(),
                ));
            }
            return Ok(Action::Call { callback: callee, args });
        }
        // `reload()`, `create({"text": text})`.
        if let Some(arity) = scope.function_arity(&callee) {
            // `copy()`: of what?
            if args.len() > arity || args.is_empty() && scope.is_copier(&callee) {
                return Err(CompileError::new(
                    ErrorKind::CallbackArity { name: callee, expected: arity, found: args.len() },
                    call.range().start(),
                ));
            }
            return Ok(Action::Call { callback: callee, args });
        }
        if scope.local(&callee).is_none()
            && scope.signals.iter().any(|signal| signal.setter == callee)
        {
            let [arg] = <[Expr; 1]>::try_from(args).map_err(|_| unsupported())?;
            return Ok(Action::Set { setter: callee, arg });
        }
        // `sign_in("Ada")`: a helper of the file's, or one it imports.
        if scope.local(&callee).is_none()
            && scope.definition(&callee).is_some_and(|definition| matches!(definition.defines, Defines::Function(..)))
        {
            return Err(CompileError::new(ErrorKind::HelperAsAction { name: callee }, callee_at));
        }
        // At the name, so a misspelling can be replaced: `set_cuont`.
        let mut known: Vec<&str> = scope.signals.iter().map(|signal| signal.setter.as_str()).collect();
        known.extend(scope.functions.iter().map(|(name, _)| name.as_str()));
        let suggestion = crate::error::closest(&callee, known);
        Err(CompileError::new(ErrorKind::UnknownSetter { setter: callee }, callee_at).suggest(suggestion))
    }

    /// `upload.cancel()`, with no arguments, on a function from `post`,
    /// `put`, `patch` or `delete`.
    pub(super) fn cancel(&self, attr: &ast::ExprAttribute, no_arguments: bool) -> Option<Action> {
        let PyExpr::Name(function) = attr.value.as_ref() else { return None };
        let function = function.id.as_str();
        (attr.attr.as_str() == "cancel"
            && no_arguments
            && self.local(function).is_none()
            && self.senders.iter().any(|sender| sender == function))
        .then(|| Action::Cancel { function: function.to_string() })
    }

    /// `navigate(path)` in a handler, with `replace=` and `scroll=`.
    fn navigate(&self, call: &ast::ExprCall) -> Result<Action, CompileError> {
        let offset = call.range().start();
        let [to] = call.arguments.args.as_ref() else {
            return Err(CompileError::new(ErrorKind::NavigateArity { found: call.arguments.args.len() }, offset));
        };
        let (mut replace, mut scroll) = (false, true);
        for keyword in &call.arguments.keywords {
            match (keyword.arg.as_ref().map(|id| id.as_str()), &keyword.value) {
                (Some("replace"), PyExpr::BooleanLiteral(value)) => replace = value.value,
                (Some("scroll"), PyExpr::BooleanLiteral(value)) => scroll = value.value,
                _ => return Err(CompileError::new(ErrorKind::NavigateKeyword, keyword.range().start())),
            }
        }
        Ok(Action::Navigate { to: self.expr(to)?, replace, scroll })
    }

    // --- Values ---------------------------------------------------------

}

/// Besides the events every element has, those on `tag` whose handler gets
/// a value, for a message that lists them.
fn value_events_more(tag: &str) -> &'static str {
    match tag {
        "video" | "audio" => {
            "; on a video or an audio, `on_timeupdate`, `on_seeking` and `on_seeked` \
             (where it is), `on_loadedmetadata` and `on_durationchange` (how long it \
             is), `on_volumechange`, `on_ratechange`, `on_progress` (how far it has \
             loaded) and `on_error` (what went wrong)"
        }
        "img" => "; on an image, `on_load` (its size)",
        _ => "",
    }
}
