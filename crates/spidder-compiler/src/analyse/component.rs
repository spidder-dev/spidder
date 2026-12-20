//! A component's body: its state, computed values, requests (`fetch`,
//! `post` and the rest) and lifecycle hooks, then the view it returns.

use super::*;

impl<'a> Analyser<'a> {
    pub(super) fn component(
        mut self,
        func: &ast::StmtFunctionDef,
        signature: &'a Signature,
    ) -> Result<ComponentIR, CompileError> {
        self.current = Some(signature);
        let mut root = None;
        let mut fetches = Vec::new();
        let mut sends = Vec::new();
        let mut lifecycle = Vec::new();
        let mut ids = Vec::new();

        for stmt in &func.body {
            if root.is_some() {
                return Err(CompileError::new(
                    ErrorKind::UnreachableStatement,
                    stmt.range().start(),
                ));
            }
            match stmt {
                // `count, set_count = state(0)` declares a signal.
                Stmt::Assign(assign) if is_state_call(&assign.value) => {
                    let signal = self.signal(assign)?;
                    for name in [&signal.name, &signal.setter] {
                        if signature.param(name).is_some() {
                            return Err(CompileError::new(
                                ErrorKind::PropShadowed { name: name.clone() },
                                assign.range().start(),
                            ));
                        }
                    }
                    self.signals.push(signal);
                }
                // `path, query = location()`: the URL, live.
                Stmt::Assign(assign) if call_to(&assign.value, "location").is_some() => {
                    for signal in self.location(assign)? {
                        if signature.param(&signal.name).is_some() {
                            return Err(CompileError::new(
                                ErrorKind::PropShadowed { name: signal.name.clone() },
                                assign.range().start(),
                            ));
                        }
                        self.signals.push(signal);
                    }
                }
                // `users, loading, error = fetch(url)`.
                Stmt::Assign(assign) if call_to(&assign.value, "fetch").is_some() => {
                    let fetch = self.fetch(assign, signature)?;
                    fetches.push(fetch);
                }
                // `create, creating, error = post(url)`.
                Stmt::Assign(assign)
                    if SENDERS.iter().any(|(name, _)| call_to(&assign.value, name).is_some()) =>
                {
                    let send = self.send(assign, signature)?;
                    sends.push(send);
                }
                // `field = unique_id("field")`: an id for this copy.
                Stmt::Assign(assign)
                    if call_to(&assign.value, "unique_id").is_some() && self.spidders("unique_id") =>
                {
                    let id = self.unique_id(assign, signature, &ids)?;
                    self.locals.push((id.name.clone(), LocalKind::Value));
                    ids.push(id);
                }
                // `total = sum(...)`: a computed value.
                Stmt::Assign(assign) => {
                    let [target] = assign.targets.as_slice() else {
                        return Err(CompileError::new(ErrorKind::ComputedTarget, assign.range().start()));
                    };
                    let computed = self.computed(target, &assign.value, signature)?;
                    self.signals.push(computed);
                }
                // `total: float = sum(...)`.
                Stmt::AnnAssign(assign) if assign.value.is_some() => {
                    let value = assign.value.as_deref().expect("checked");
                    let computed = self.computed(&assign.target, value, signature)?;
                    self.signals.push(computed);
                }
                // `on_mount(lambda: ...)`, `every(1, lambda: ...)`, ...
                Stmt::Expr(expr)
                    if LIFECYCLE.iter().any(|name| call_to(&expr.value, name).is_some()) =>
                {
                    lifecycle.push(self.lifecycle(&expr.value, signature)?);
                }
                Stmt::Return(ret) => {
                    let value = ret.value.as_ref().ok_or_else(|| {
                        CompileError::new(
                            ErrorKind::MissingReturn { name: func.name.to_string() },
                            ret.range().start(),
                        )
                    })?;
                    root = Some(self.node(value)?);
                }
                // A docstring or other bare literal is harmless; skip it.
                Stmt::Expr(expr) if matches!(expr.value.as_ref(), PyExpr::StringLiteral(_)) => {}
                other => {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedStatement { found: stmt_label(other) },
                        other.range().start(),
                    ));
                }
            }
        }

        let root = root.ok_or_else(|| {
            CompileError::new(
                ErrorKind::MissingReturn { name: func.name.to_string() },
                func.range().start(),
            )
        })?;

        Ok(ComponentIR {
            name: func.name.to_string(),
            at: func.name.range().start().to_u32(),
            props: signature.props(),
            ids,
            // Shared values stay, so `explain` can show what reading one
            // writes; the file that defines them makes them. A setter alone
            // has nothing to show, and a shared name the component uses for
            // its own value is hidden by it.
            signals: {
                let own: Vec<&str> = self
                    .signals
                    .iter()
                    .filter(|signal| signal.origin != Origin::Shared)
                    .flat_map(|signal| [signal.name.as_str(), signal.setter.as_str()])
                    .collect();
                let hidden: Vec<bool> = self
                    .signals
                    .iter()
                    .map(|signal| {
                        signal.origin == Origin::Shared
                            && (signal.name.is_empty() || own.contains(&signal.name.as_str()))
                    })
                    .collect();
                self.signals.into_iter().zip(hidden).filter(|(_, hidden)| !hidden).map(|(signal, _)| signal).collect()
            },
            fetches,
            sends,
            lifecycle,
            root,
        })
    }

    /// Analyse `field = unique_id()` or `field = unique_id("field")`: one
    /// name, and at most a string to start the id with.
    fn unique_id(
        &self,
        assign: &ast::StmtAssign,
        signature: &Signature,
        ids: &[UniqueId],
    ) -> Result<UniqueId, CompileError> {
        let offset = assign.range().start();
        let [PyExpr::Name(target)] = assign.targets.as_slice() else {
            return Err(CompileError::new(ErrorKind::UniqueIdTarget, offset));
        };
        let call = call_to(&assign.value, "unique_id").expect("checked");
        if !call.arguments.keywords.is_empty() || call.arguments.args.len() > 1 {
            return Err(CompileError::new(ErrorKind::UniqueIdArgs, call.range().start()));
        }
        let prefix = match call.arguments.args.first() {
            None => String::new(),
            Some(PyExpr::StringLiteral(text)) => text.value.to_str().to_string(),
            Some(other) => return Err(CompileError::new(ErrorKind::UniqueIdArgs, other.range().start())),
        };
        let name = target.id.to_string();
        let at = target.range().start();
        if signature.param(&name).is_some() {
            return Err(CompileError::new(ErrorKind::PropShadowed { name }, at));
        }
        if self.signals.iter().any(|signal| signal.name == name || signal.setter == name)
            || self.is_function(&name)
            || ids.iter().any(|id| id.name == name)
        {
            return Err(CompileError::new(ErrorKind::ComputedRedefined { name }, at));
        }
        Ok(UniqueId { name, prefix, at: at.to_u32() })
    }

    /// Analyse `data, loading, error = fetch(url)`, with an optional fourth
    /// name for a function that fetches again.
    pub(super) fn fetch(&mut self, assign: &ast::StmtAssign, signature: &Signature) -> Result<Fetch, CompileError> {
        let offset = assign.range().start();
        let binding = || CompileError::new(ErrorKind::FetchBinding, offset);
        let [PyExpr::Tuple(target)] = assign.targets.as_slice() else { return Err(binding()) };
        let names: Vec<String> = target
            .elts
            .iter()
            .map(|elt| match elt {
                PyExpr::Name(name) => Ok(name.id.to_string()),
                _ => Err(binding()),
            })
            .collect::<Result<_, _>>()?;
        if !(3..=4).contains(&names.len()) {
            return Err(binding());
        }
        for name in &names {
            if signature.param(name).is_some() {
                return Err(CompileError::new(ErrorKind::PropShadowed { name: name.clone() }, offset));
            }
        }

        let call = call_to(&assign.value, "fetch").expect("caller checked");
        let [url] = call.arguments.args.as_ref() else {
            return Err(CompileError::new(ErrorKind::FetchArguments, call.range().start()));
        };
        // The URL is read again whenever what it reads changes.
        let url = self.expr(url)?;
        let (options, _) = self.request_keywords("fetch", call, false)?;

        let at = offset.to_u32();
        let value = |name: &String, initial: Expr| Signal {
            name: name.clone(),
            setter: String::new(),
            origin: Origin::Fetch,
            initial,
            at,
        };
        // `loading` starts True: the request is made straight away.
        self.signals.push(value(&names[0], Expr::None));
        self.signals.push(value(&names[1], Expr::Bool(true)));
        self.signals.push(value(&names[2], Expr::None));
        let reload = names.get(3).cloned();
        if let Some(reload) = &reload {
            self.functions.push((reload.clone(), 0));
        }
        Ok(Fetch {
            url,
            data: names[0].clone(),
            loading: names[1].clone(),
            error: names[2].clone(),
            reload,
            options,
            at,
        })
    }

    /// Analyse `create, creating, error = post(url, then=..., headers=...)`,
    /// and `put`, `patch` and `delete`, with an optional fourth name for the
    /// server's answer and a fifth for how much of the body has gone.
    pub(super) fn send(&mut self, assign: &ast::StmtAssign, signature: &Signature) -> Result<Send, CompileError> {
        let offset = assign.range().start();
        let (python, method) = SENDERS
            .iter()
            .find(|(name, _)| call_to(&assign.value, name).is_some())
            .expect("caller checked");
        let binding = || CompileError::new(ErrorKind::SendBinding { name: python.to_string() }, offset);
        let [PyExpr::Tuple(target)] = assign.targets.as_slice() else { return Err(binding()) };
        let names: Vec<String> = target
            .elts
            .iter()
            .map(|elt| match elt {
                PyExpr::Name(name) => Ok(name.id.to_string()),
                _ => Err(binding()),
            })
            .collect::<Result<_, _>>()?;
        if !(3..=5).contains(&names.len()) {
            return Err(binding());
        }
        for name in &names {
            if signature.param(name).is_some() {
                return Err(CompileError::new(ErrorKind::PropShadowed { name: name.clone() }, offset));
            }
        }

        let call = call_to(&assign.value, python).expect("caller checked");
        let [url] = call.arguments.args.as_ref() else {
            return Err(CompileError::new(
                ErrorKind::SendArguments { name: python.to_string() },
                call.range().start(),
            ));
        };
        // Read when the function is called: a row's `delete(f"/api/todos/{todo['id']}")`
        // deletes that row's item.
        let url = self.expr(url)?;
        let (options, then) = self.request_keywords(python, call, true)?;
        let then = then.map(|(then, _)| then);

        let at = offset.to_u32();
        let value = |name: &String, initial: Expr| Signal {
            name: name.clone(),
            setter: String::new(),
            origin: Origin::Send,
            initial,
            at,
        };
        // Nothing is pending until the function is called.
        self.signals.push(value(&names[1], Expr::Bool(false)));
        self.signals.push(value(&names[2], Expr::None));
        if let Some(result) = names.get(3) {
            self.signals.push(value(result, Expr::None));
        }
        if let Some(progress) = names.get(4) {
            self.signals.push(value(progress, Expr::Num("0".to_string())));
        }
        self.functions.push((names[0].clone(), 1));
        self.senders.push(names[0].clone());
        Ok(Send {
            method: method.to_string(),
            url,
            function: names[0].clone(),
            pending: names[1].clone(),
            error: names[2].clone(),
            result: names.get(3).cloned(),
            progress: names.get(4).cloned(),
            then,
            options,
            at,
        })
    }

    /// `headers=` and `credentials=` on `fetch` or a sending function, and
    /// `then=` where `allow_then` (sending functions only).
    #[allow(clippy::type_complexity)]
    pub(super) fn request_keywords(
        &self,
        function: &str,
        call: &ast::ExprCall,
        allow_then: bool,
    ) -> Result<(RequestOptions, Option<(Callback, TextSize)>), CompileError> {
        let mut options = RequestOptions::default();
        let mut then = None;
        let takes = if allow_then {
            "`headers=`, `credentials=` and `then=`"
        } else {
            "`headers=` and `credentials=`"
        };
        for keyword in &call.arguments.keywords {
            let at = keyword.range().start();
            let Some(name) = keyword.arg.as_ref().map(|id| id.as_str()) else {
                return Err(CompileError::new(
                    ErrorKind::RequestKeyword { function: function.into(), name: "**".into(), takes },
                    at,
                ));
            };
            match name {
                "headers" => options.headers = Some(self.expr(&keyword.value)?),
                "credentials" => match &keyword.value {
                    PyExpr::StringLiteral(text)
                        if matches!(text.value.to_str(), "omit" | "same-origin" | "include") =>
                    {
                        options.credentials = Some(text.value.to_str().to_string());
                    }
                    _ => return Err(CompileError::new(ErrorKind::RequestCredentials, at)),
                },
                "then" if allow_then => {
                    let callback = match &keyword.value {
                        PyExpr::Lambda(lambda) => {
                            if lambda.parameters.as_ref().is_some_and(|params| params.len() > 1) {
                                return Err(CompileError::new(ErrorKind::ThenExpected, at));
                            }
                            let (params, action) = self.lambda("then", lambda)?;
                            Callback::Lambda { params, action, at: lambda.body.range().start().to_u32() }
                        }
                        // `then=set_user`: the setter gets the server's answer.
                        PyExpr::Name(callee)
                            if self.is_function(callee.id.as_str())
                                || self.is_setter(callee.id.as_str())
                                || self.prop(callee.id.as_str())
                                    .is_some_and(|prop| prop.role == PropRole::Callback) =>
                        {
                            Callback::Forward(callee.id.to_string())
                        }
                        _ => return Err(CompileError::new(ErrorKind::ThenExpected, at)),
                    };
                    then = Some((callback, at));
                }
                "then" => return Err(CompileError::new(ErrorKind::FetchThen, at)),
                other => {
                    return Err(CompileError::new(
                        ErrorKind::RequestKeyword { function: function.into(), name: other.into(), takes },
                        at,
                    ));
                }
            }
        }
        Ok((options, then))
    }

    /// Analyse `on_mount(lambda: ...)`, `on_cleanup(lambda: ...)`,
    /// `every(seconds, lambda: ...)` or `after(seconds, lambda: ...)`.
    pub(super) fn lifecycle(&self, value: &PyExpr, signature: &Signature) -> Result<Lifecycle, CompileError> {
        let PyExpr::Call(call) = value else { unreachable!("caller checked") };
        let PyExpr::Name(callee) = call.func.as_ref() else { unreachable!("caller checked") };
        let name = callee.id.to_string();
        let offset = call.range().start();
        if signature.param(&name).is_some() {
            return Err(CompileError::new(ErrorKind::ReservedProp { name }, offset));
        }
        let timed = matches!(name.as_str(), "every" | "after");
        let wrong = || CompileError::new(ErrorKind::LifecycleArguments { name: name.clone() }, offset);
        if !call.arguments.keywords.is_empty() {
            return Err(wrong());
        }
        let (seconds, function) = match (timed, call.arguments.args.as_ref()) {
            (false, [function]) => (None, function),
            (true, [seconds, function]) => (Some(self.expr(seconds)?), function),
            _ => return Err(wrong()),
        };
        let PyExpr::Lambda(lambda) = function else { return Err(wrong()) };
        if lambda.parameters.as_ref().is_some_and(|params| !params.is_empty()) {
            return Err(wrong());
        }
        let (_, action) = self.lambda(&name, lambda)?;
        let kind = match (name.as_str(), seconds) {
            ("on_mount", _) => LifecycleKind::Mount,
            ("on_cleanup", _) => LifecycleKind::Cleanup,
            ("every", Some(seconds)) => LifecycleKind::Every(seconds),
            (_, Some(seconds)) => LifecycleKind::After(seconds),
            _ => unreachable!("matched above"),
        };
        Ok(Lifecycle { kind, action, at: offset.to_u32() })
    }

    /// Analyse `value, setter = state(initial)`.
    pub(super) fn signal(&self, assign: &ast::StmtAssign) -> Result<Signal, CompileError> {
        let offset = assign.range().start();

        let [PyExpr::Tuple(target)] = assign.targets.as_slice() else {
            return Err(CompileError::new(ErrorKind::StateBinding, offset));
        };
        let [PyExpr::Name(value), PyExpr::Name(setter)] = target.elts.as_slice() else {
            return Err(CompileError::new(ErrorKind::StateBinding, offset));
        };

        let PyExpr::Call(call) = assign.value.as_ref() else {
            return Err(CompileError::new(ErrorKind::StateBinding, offset));
        };
        if call.arguments.args.len() != 1 {
            return Err(CompileError::new(
                ErrorKind::StateArity { found: call.arguments.args.len() },
                offset,
            ));
        }

        Ok(Signal {
            at: offset.to_u32(),
            origin: Origin::State,
            name: value.id.to_string(),
            setter: setter.id.to_string(),
            initial: self.expr(&call.arguments.args[0])?,
        })
    }

    /// `path, query = location()`: two live values, the URL's path within
    /// the app (a string) and its query string (a dict of strings).
    fn location(&self, assign: &ast::StmtAssign) -> Result<[Signal; 2], CompileError> {
        let offset = assign.range().start();
        let binding = || CompileError::new(ErrorKind::LocationBinding, offset);
        let [PyExpr::Tuple(target)] = assign.targets.as_slice() else { return Err(binding()) };
        let [PyExpr::Name(path), PyExpr::Name(query)] = target.elts.as_slice() else { return Err(binding()) };
        let call = call_to(&assign.value, "location").expect("caller checked");
        if !call.arguments.is_empty() {
            return Err(binding());
        }
        let at = offset.to_u32();
        let value = |name: &ast::ExprName, origin, initial| Signal {
            name: name.id.to_string(),
            setter: String::new(),
            origin,
            initial,
            at,
        };
        Ok([
            value(path, Origin::UrlPath, Expr::Str(String::new())),
            value(query, Origin::UrlQuery, Expr::Dict(Vec::new())),
        ])
    }

    /// `total = sum(...)` in a component body: a value worked out from the
    /// values above it, recalculated when they change. As in Python, it can
    /// only use names defined above it.
    pub(super) fn computed(
        &self,
        target: &PyExpr,
        value: &PyExpr,
        signature: &Signature,
    ) -> Result<Signal, CompileError> {
        let PyExpr::Name(name) = target else {
            return Err(CompileError::new(ErrorKind::ComputedTarget, target.range().start()));
        };
        let id = name.id.to_string();
        let at = target.range().start();
        if signature.param(&id).is_some() {
            return Err(CompileError::new(ErrorKind::ComputedShadowsProp { name: id }, at));
        }
        if self.signals.iter().any(|signal| signal.name == id || signal.setter == id)
            || self.is_function(&id)
        {
            return Err(CompileError::new(ErrorKind::ComputedRedefined { name: id }, at));
        }
        // Python's would be used up by the first read; this one would not.
        if matches!(value, PyExpr::Generator(_)) {
            return Err(CompileError::new(
                ErrorKind::UnsupportedExpr {
                    found: "a generator expression kept in a name: spidder makes its whole list at once, so write a list comprehension, `[...]`",
                },
                value.range().start(),
            ));
        }
        Ok(Signal {
            name: id,
            setter: String::new(),
            origin: Origin::Computed,
            initial: self.expr(value)?,
            at: at.to_u32(),
        })
    }

    // --- View nodes -----------------------------------------------------

}
