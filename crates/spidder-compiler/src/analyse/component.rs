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
        let mut clipboards = Vec::new();
        let mut lifecycle = Vec::new();
        let mut titles = Vec::new();
        let mut ids = Vec::new();
        let body = self.tell_apart(&func.body);
        self.find_own(&body)?;

        for stmt in body.iter() {
            if root.is_some() {
                return Err(CompileError::new(
                    ErrorKind::UnreachableStatement,
                    stmt.range().start(),
                ));
            }
            self.check_names(stmt, &ids)?;
            match stmt {
                // `count, set_count = state(0)` declares a signal.
                // `name, set_name = saved_state("name", "")`, one the browser keeps.
                Stmt::Assign(assign)
                    if is_state_call(&assign.value)
                        || call_to(&assign.value, "saved_state").is_some() && self.spidders("saved_state") =>
                {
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
                // `text, reading, error = read_text(file)`.
                Stmt::Assign(assign)
                    if call_to(&assign.value, "read_text").is_some() && self.spidders("read_text") =>
                {
                    let read = self.read_text(assign, signature)?;
                    fetches.push(read);
                }
                // `create, creating, error = post(url)`.
                Stmt::Assign(assign)
                    if SENDERS.iter().any(|(name, _)| {
                        // An app's own `download()` stays its own.
                        call_to(&assign.value, name).is_some() && (*name != "download" || self.spidders(name))
                    }) =>
                {
                    let send = self.send(assign, signature)?;
                    sends.push(send);
                }
                // `copy, copied, error = clipboard()`.
                Stmt::Assign(assign)
                    if call_to(&assign.value, "clipboard").is_some() && self.spidders("clipboard") =>
                {
                    clipboards.push(self.clipboard(assign, signature)?);
                }
                // `field = unique_id("field")`: an id for this copy.
                Stmt::Assign(assign)
                    if call_to(&assign.value, "unique_id").is_some() && self.spidders("unique_id") =>
                {
                    let id = self.unique_id(assign, signature, &ids)?;
                    self.locals.push((id.name.clone(), LocalKind::Value));
                    ids.push(id);
                }
                // `inc = lambda: set_count(count + 1)`, and `def save(): ...`:
                // functions of the component's own, read once the body is.
                Stmt::Assign(assign)
                    if matches!(
                        (assign.targets.as_slice(), assign.value.as_ref()),
                        ([PyExpr::Name(_)], PyExpr::Lambda(_))
                    ) => {}
                Stmt::FunctionDef(_) => {}
                // `total = sum(...)`: a computed value. Set again, a new one.
                Stmt::Assign(assign) => match assign.targets.as_slice() {
                    [target @ PyExpr::Name(_)] => self.body_assign(stmt, target, &assign.value)?,
                    // `first, *rest = parts`, `counts["a"] = 1`: a block.
                    [_] => self.body_block(std::slice::from_ref(stmt), stmt.range().start())?,
                    _ => return Err(CompileError::new(ErrorKind::ComputedTarget, assign.range().start())),
                },
                // `total: float = sum(...)`.
                Stmt::AnnAssign(assign) if assign.value.is_some() => {
                    let value = assign.value.as_deref().expect("checked");
                    self.body_assign(stmt, &assign.target, value)?;
                }
                // `total += tax`.
                Stmt::AugAssign(aug) => self.body_aug(aug)?,
                // Blocks that work out values, and `rows.append(row)` on a
                // list of the body's own.
                Stmt::If(_) | Stmt::For(_) | Stmt::While(_) | Stmt::Try(_) | Stmt::Match(_) | Stmt::With(_) => {
                    self.body_block(std::slice::from_ref(stmt), stmt.range().start())?;
                }
                Stmt::Expr(_) | Stmt::Delete(_) if self.changes_own(stmt) => {
                    self.body_block(std::slice::from_ref(stmt), stmt.range().start())?;
                }
                // `page_title(f"{unread} unread")`.
                Stmt::Expr(expr) if call_to(&expr.value, "page_title").is_some() && self.spidders("page_title") => {
                    titles.push(self.page_title(&expr.value)?);
                }
                // `on_mount(lambda: ...)`, `every(1, lambda: ...)`, ...
                Stmt::Expr(expr)
                    if LIFECYCLE.iter().any(|name| call_to(&expr.value, name).is_some()) =>
                {
                    lifecycle.push(self.lifecycle(&expr.value, signature)?);
                }
                // `time.sleep(1)`: no page waits.
                Stmt::Expr(expr) if matches!(expr.value.as_ref(), PyExpr::Call(call) if self.is_sleep(call)) => {
                    return Err(sleep_error(expr.range().start()));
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
                // `focus(heading)`: it runs when something happens, or once on the page.
                Stmt::Expr(expr)
                    if ["focus", "navigate", "set_theme"]
                        .iter()
                        .any(|name| call_to(&expr.value, name).is_some() && self.spidders(name)) =>
                {
                    let PyExpr::Call(call) = expr.value.as_ref() else { unreachable!("checked") };
                    let name = expr::dotted(&call.func).unwrap_or_default();
                    return Err(CompileError::new(
                        ErrorKind::HandlerOnlyCall { name, call: written_call(call) },
                        expr.range().start(),
                    ));
                }
                // `title("Inbox")`: SVG's element, most likely meant as the tab's title.
                Stmt::Expr(expr) if call_to(&expr.value, "title").is_some() && self.is_element("title") => {
                    let PyExpr::Call(call) = expr.value.as_ref() else { unreachable!("checked") };
                    let text = match call.arguments.args.first() {
                        Some(PyExpr::StringLiteral(text)) => format!("{:?}", text.value.to_str()),
                        Some(other) => expr::dotted(other).unwrap_or_else(|| "...".to_string()),
                        None => "\"...\"".to_string(),
                    };
                    return Err(CompileError::new(ErrorKind::TitleForTab { text }, expr.range().start()));
                }
                // `PEOPLE.sort()`: the file's constant, changed in place.
                Stmt::Expr(expr) if self.constant_changed(&expr.value).is_some() => {
                    return Err(self.constant_changed(&expr.value).expect("checked"));
                }
                // `plt.show()`: not in the browser.
                Stmt::Expr(expr) if self.import_error(&expr.value).is_some() => {
                    return Err(self.import_error(&expr.value).expect("checked"));
                }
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
        let mut functions = std::mem::take(&mut self.own_made);
        functions.extend(self.own_bodies(&body)?);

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
            clipboards,
            lifecycle,
            titles,
            functions,
            root,
        })
    }

    /// Analyse `page_title(text)`: one value, the title.
    fn page_title(&self, value: &PyExpr) -> Result<PageTitle, CompileError> {
        let call = call_to(value, "page_title").expect("caller checked");
        let at = call.range().start();
        let ([text], []) = (call.arguments.args.as_ref(), call.arguments.keywords.as_ref()) else {
            return Err(CompileError::new(ErrorKind::PageTitleArguments, at));
        };
        Ok(PageTitle { text: self.expr(text)?, at: at.to_u32() })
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
        let options = self.request_keywords("fetch", call, Takes::Loading)?.options;
        // A streamed value is never None: it starts empty, and grows.
        let empty = options.stream.map_or(Expr::None, Stream::empty);

        let at = offset.to_u32();
        let value = |name: &String, initial: Expr| Signal {
            name: name.clone(),
            setter: String::new(),
            origin: Origin::Fetch,
            initial,
            saved: None,
            at,
        };
        // `loading` starts True: the request is made straight away.
        self.signals.push(value(&names[0], empty));
        self.signals.push(value(&names[1], Expr::Bool(true)));
        self.signals.push(value(&names[2], Expr::None));
        let reload = names.get(3).cloned();
        if let Some(reload) = &reload {
            self.functions.push((reload.clone(), 0));
        }
        Ok(Fetch {
            url,
            text: None,
            data: names[0].clone(),
            loading: names[1].clone(),
            error: names[2].clone(),
            reload,
            options,
            at,
        })
    }

    /// Analyse `text, reading, error = read_text(file)`, with an optional
    /// `encoding=`: a picked file's contents, read again when the file
    /// changes. It works as `fetch` does, so it is one.
    pub(super) fn read_text(&mut self, assign: &ast::StmtAssign, signature: &Signature) -> Result<Fetch, CompileError> {
        let offset = assign.range().start();
        let binding = || CompileError::new(ErrorKind::ReadTextBinding, offset);
        let [PyExpr::Tuple(target)] = assign.targets.as_slice() else { return Err(binding()) };
        let names: Vec<String> = target
            .elts
            .iter()
            .map(|elt| match elt {
                PyExpr::Name(name) => Ok(name.id.to_string()),
                _ => Err(binding()),
            })
            .collect::<Result<_, _>>()?;
        if names.len() != 3 {
            return Err(binding());
        }
        for name in &names {
            if signature.param(name).is_some() {
                return Err(CompileError::new(ErrorKind::PropShadowed { name: name.clone() }, offset));
            }
        }
        let call = call_to(&assign.value, "read_text").expect("caller checked");
        let wrong = || CompileError::new(ErrorKind::ReadTextArguments, call.range().start());
        let [file] = call.arguments.args.as_ref() else { return Err(wrong()) };
        let mut encoding = "utf-8".to_string();
        for keyword in &call.arguments.keywords {
            match (keyword.arg.as_ref().map(|id| id.as_str()), &keyword.value) {
                (Some("encoding"), PyExpr::StringLiteral(text)) => encoding = text.value.to_str().to_string(),
                _ => return Err(wrong()),
            }
        }
        // Read again whenever what it reads changes.
        let file = self.expr(file)?;

        let at = offset.to_u32();
        let value = |name: &String, initial: Expr| Signal {
            name: name.clone(),
            setter: String::new(),
            origin: Origin::Fetch,
            initial,
            saved: None,
            at,
        };
        self.signals.push(value(&names[0], Expr::None));
        self.signals.push(value(&names[1], Expr::Bool(false)));
        self.signals.push(value(&names[2], Expr::None));
        Ok(Fetch {
            url: file,
            text: Some(encoding),
            data: names[0].clone(),
            loading: names[1].clone(),
            error: names[2].clone(),
            reload: None,
            options: RequestOptions::default(),
            at,
        })
    }

    /// Analyse `copy, copied, error = clipboard()`.
    fn clipboard(&mut self, assign: &ast::StmtAssign, signature: &Signature) -> Result<Clipboard, CompileError> {
        let offset = assign.range().start();
        let wrong = || CompileError::new(ErrorKind::ClipboardBinding, offset);
        let call = call_to(&assign.value, "clipboard").expect("caller checked");
        let [PyExpr::Tuple(target)] = assign.targets.as_slice() else { return Err(wrong()) };
        let [PyExpr::Name(function), PyExpr::Name(copied), PyExpr::Name(error)] = target.elts.as_slice() else {
            return Err(wrong());
        };
        if !call.arguments.args.is_empty() || !call.arguments.keywords.is_empty() {
            return Err(wrong());
        }
        let [function, copied, error] = [function, copied, error].map(|name| name.id.to_string());
        for name in [&function, &copied, &error] {
            if signature.param(name).is_some() {
                return Err(CompileError::new(ErrorKind::PropShadowed { name: name.clone() }, offset));
            }
        }
        let at = offset.to_u32();
        for (name, initial) in [(&copied, Expr::Bool(false)), (&error, Expr::None)] {
            self.signals.push(Signal {
                name: name.clone(),
                setter: String::new(),
                origin: Origin::Clipboard,
                initial,
                saved: None,
                at,
            });
        }
        self.functions.push((function.clone(), 1));
        self.copiers.push(function.clone());
        Ok(Clipboard { function, copied, error, at })
    }

    /// Analyse `create, creating, error = post(url, then=..., headers=...)`,
    /// and `put`, `patch` and `delete`, with an optional fourth name for the
    /// server's answer and a fifth for how much of the body has gone. And
    /// `save, saving, error = download(url, name=...)`, whose optional fourth
    /// name is the saved file's: it sends nothing.
    pub(super) fn send(&mut self, assign: &ast::StmtAssign, signature: &Signature) -> Result<Send, CompileError> {
        let offset = assign.range().start();
        let (python, method) = SENDERS
            .iter()
            .find(|(name, _)| call_to(&assign.value, name).is_some())
            .expect("caller checked");
        let saves = *python == "download";
        let binding = || {
            let kind = if saves { ErrorKind::DownloadBinding } else { ErrorKind::SendBinding { name: python.to_string() } };
            CompileError::new(kind, offset)
        };
        let [PyExpr::Tuple(target)] = assign.targets.as_slice() else { return Err(binding()) };
        let names: Vec<String> = target
            .elts
            .iter()
            .map(|elt| match elt {
                PyExpr::Name(name) => Ok(name.id.to_string()),
                _ => Err(binding()),
            })
            .collect::<Result<_, _>>()?;
        if !(3..=if saves { 4 } else { 5 }).contains(&names.len()) {
            return Err(binding());
        }
        for name in &names {
            if signature.param(name).is_some() {
                return Err(CompileError::new(ErrorKind::PropShadowed { name: name.clone() }, offset));
            }
        }

        let call = call_to(&assign.value, python).expect("caller checked");
        let [url] = call.arguments.args.as_ref() else {
            let kind = if saves { ErrorKind::DownloadArguments } else { ErrorKind::SendArguments { name: python.to_string() } };
            return Err(CompileError::new(kind, call.range().start()));
        };
        // Read when the function is called: a row's `delete(f"/api/todos/{todo['id']}")`
        // deletes that row's item.
        let url = self.expr(url)?;
        let takes = if saves { Takes::Saving } else { Takes::Sending };
        let Requested { options, then, optimistic, name: saved } = self.request_keywords(python, call, takes)?;
        let then = then.map(|(then, _)| then);
        if options.stream.is_some() && names.len() == 5 {
            return Err(CompileError::new(ErrorKind::StreamProgress, offset));
        }

        let at = offset.to_u32();
        let value = |name: &String, initial: Expr| Signal {
            name: name.clone(),
            setter: String::new(),
            origin: Origin::Send,
            initial,
            saved: None,
            at,
        };
        // Nothing is pending until the function is called.
        self.signals.push(value(&names[1], Expr::Bool(false)));
        self.signals.push(value(&names[2], Expr::None));
        if let Some(result) = names.get(3) {
            self.signals.push(value(result, options.stream.map_or(Expr::None, Stream::empty)));
        }
        if let Some(progress) = names.get(4) {
            self.signals.push(value(progress, Expr::Num("0".to_string())));
        }
        self.functions.push((names[0].clone(), if saves { 0 } else { 1 }));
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
            optimistic,
            saves: saves.then_some(saved),
            options,
            at,
        })
    }

    /// `headers=`, `credentials=` and `retries=` on `fetch` or a sending
    /// function, `stream=` on those whose answer can be long, `then=` on a sending function, `optimistic=` on one that
    /// sends something, and `name=` on `download`.
    pub(super) fn request_keywords(
        &self,
        function: &str,
        call: &ast::ExprCall,
        kind: Takes,
    ) -> Result<Requested, CompileError> {
        let mut options = RequestOptions::default();
        let mut then = None;
        let mut optimistic = None;
        let mut saved = None;
        let takes = match kind {
            // The answer to a `delete` is a word or nothing.
            Takes::Sending if function == "delete" => "`headers=`, `credentials=`, `retries=`, `then=` and `optimistic=`",
            Takes::Sending => "`headers=`, `credentials=`, `retries=`, `stream=`, `then=` and `optimistic=`",
            Takes::Saving => "`name=`, `headers=`, `credentials=`, `retries=` and `then=`",
            Takes::Loading => "`headers=`, `credentials=`, `retries=` and `stream=`",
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
                // `retries=3`: a whole number, or an expression read when
                // the request is made.
                "retries" => {
                    let literal = match &keyword.value {
                        PyExpr::NumberLiteral(number) => Some(matches!(
                            &number.value,
                            ast::Number::Int(int) if int.as_u64().is_some_and(|n| n <= 10)
                        )),
                        // `-1`, or `+1.5`: a number, and not a count.
                        PyExpr::UnaryOp(unary) if matches!(unary.operand.as_ref(), PyExpr::NumberLiteral(_)) => Some(false),
                        _ => None,
                    };
                    if literal == Some(false) {
                        return Err(CompileError::new(ErrorKind::RequestRetries, at));
                    }
                    options.retries = Some(self.expr(&keyword.value)?);
                }
                // Read here, not in the browser: it says which function
                // reads the answer.
                "stream" if kind != Takes::Saving && function != "delete" => match &keyword.value {
                    PyExpr::StringLiteral(text) if text.value.to_str() == "text" => options.stream = Some(Stream::Text),
                    PyExpr::StringLiteral(text) if text.value.to_str() == "jsonl" => options.stream = Some(Stream::Jsonl),
                    _ => return Err(CompileError::new(ErrorKind::RequestStream, at)),
                },
                // `name="sales.csv"`: read as the file is saved.
                "name" if kind == Takes::Saving => saved = Some(self.expr(&keyword.value)?),
                "then" | "optimistic" if kind == Takes::Sending || (kind == Takes::Saving && name == "then") => {
                    let wrong = || {
                        CompileError::new(
                            if name == "then" { ErrorKind::ThenExpected } else { ErrorKind::OptimisticExpected },
                            at,
                        )
                    };
                    let callback = match &keyword.value {
                        PyExpr::Lambda(lambda) => {
                            if lambda.parameters.as_ref().is_some_and(|params| params.len() > 1) {
                                return Err(wrong());
                            }
                            let (params, action) = self.lambda(name, lambda)?;
                            Callback::Lambda { params, action, at: lambda.body.range().start().to_u32() }
                        }
                        // `then=saved`: a function the component defines,
                        // given the answer (or the body) if it takes it.
                        PyExpr::Name(callee) if self.own_fn(callee.id.as_str()).is_some() => {
                            let own = self.own_fn(callee.id.as_str()).expect("checked");
                            if own.takes().0 > 1 {
                                return Err(CompileError::new(
                                    ErrorKind::CallbackArity { name: own.name.clone(), expected: 1, found: own.takes().0 },
                                    keyword.value.range().start(),
                                ));
                            }
                            Callback::Forward(own.name.clone())
                        }
                        // `then=set_user`: the setter gets the server's answer;
                        // `optimistic=add`, the body.
                        PyExpr::Name(callee)
                            if self.is_function(callee.id.as_str())
                                || self.is_setter(callee.id.as_str())
                                || self.prop(callee.id.as_str())
                                    .is_some_and(|prop| prop.role == PropRole::Callback) =>
                        {
                            Callback::Forward(callee.id.to_string())
                        }
                        _ => return Err(wrong()),
                    };
                    if name == "then" {
                        then = Some((callback, at));
                    } else {
                        optimistic = Some(callback);
                    }
                }
                "optimistic" if kind == Takes::Loading => return Err(CompileError::new(ErrorKind::FetchOptimistic, at)),
                "then" => return Err(CompileError::new(ErrorKind::FetchThen, at)),
                other => {
                    return Err(CompileError::new(
                        ErrorKind::RequestKeyword { function: function.into(), name: other.into(), takes },
                        at,
                    ));
                }
            }
        }
        Ok(Requested { options, then, optimistic, name: saved })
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
        let action = match function {
            PyExpr::Lambda(lambda) => {
                if lambda.parameters.as_ref().is_some_and(|params| !params.is_empty()) {
                    return Err(wrong());
                }
                self.lambda(&name, lambda)?.1
            }
            // `every(1, tick)`: a function the component defines, a callback
            // prop or `reload`, called with nothing, as `lambda: tick()` is.
            PyExpr::Name(callee) => {
                let called = callee.id.as_str();
                let needs = if let Some(own) = self.own_fn(called) {
                    own.takes().0
                } else if let Some(prop) = self.prop(called).filter(|prop| prop.role == PropRole::Callback) {
                    prop.arity.unwrap_or(0)
                } else if self.is_function(called) {
                    usize::from(self.is_copier(called))
                } else {
                    return Err(wrong());
                };
                if needs > 0 {
                    return Err(CompileError::new(
                        ErrorKind::CallbackArity { name: called.to_string(), expected: 0, found: needs },
                        callee.range().start(),
                    ));
                }
                Action::Call { callback: called.to_string(), args: Vec::new() }
            }
            _ => return Err(wrong()),
        };
        let kind = match (name.as_str(), seconds) {
            ("on_mount", _) => LifecycleKind::Mount,
            ("on_cleanup", _) => LifecycleKind::Cleanup,
            ("every", Some(seconds)) => LifecycleKind::Every(seconds),
            (_, Some(seconds)) => LifecycleKind::After(seconds),
            _ => unreachable!("matched above"),
        };
        Ok(Lifecycle { kind, action, at: offset.to_u32() })
    }

    /// Analyse `value, setter = state(initial)`, or `saved_state(name, initial)`.
    pub(super) fn signal(&self, assign: &ast::StmtAssign) -> Result<Signal, CompileError> {
        let offset = assign.range().start();
        let saves = call_to(&assign.value, "saved_state");
        let binding = || {
            CompileError::new(if saves.is_some() { ErrorKind::SavedStateBinding } else { ErrorKind::StateBinding }, offset)
        };

        let [PyExpr::Tuple(target)] = assign.targets.as_slice() else { return Err(binding()) };
        let [PyExpr::Name(value), PyExpr::Name(setter)] = target.elts.as_slice() else { return Err(binding()) };
        let made = |initial, saved| Signal {
            at: offset.to_u32(),
            origin: Origin::State,
            name: value.id.to_string(),
            setter: setter.id.to_string(),
            initial,
            saved,
        };
        if let Some(call) = saves {
            let (key, start) = saved_parts(call)?;
            let initial = self.expr(start)?;
            saved_kind(self.kind(&initial), start)?;
            return Ok(made(initial, Some(key)));
        }

        let PyExpr::Call(call) = assign.value.as_ref() else { return Err(binding()) };
        if call.arguments.args.len() != 1 {
            return Err(CompileError::new(
                ErrorKind::StateArity { found: call.arguments.args.len() },
                offset,
            ));
        }

        Ok(made(self.expr(&call.arguments.args[0])?, None))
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
            saved: None,
            at,
        };
        Ok([
            value(path, Origin::UrlPath, Expr::Str(String::new())),
            value(query, Origin::UrlQuery, Expr::Dict(Vec::new())),
        ])
    }

    // --- View nodes -----------------------------------------------------

}

/// The keywords a request is given: `headers=`, `credentials=` and
/// `retries=`, and for a sending function `then=` (with where it is) and
/// `optimistic=`, or `download`'s `name=`.
pub(super) struct Requested {
    pub(super) options: RequestOptions,
    pub(super) then: Option<(Callback, TextSize)>,
    pub(super) optimistic: Option<Callback>,
    pub(super) name: Option<Expr>,
}

/// Which keywords a request takes: `fetch`'s, those of a function that
/// sends (`post`), or those of one that saves (`download`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Takes {
    Loading,
    Sending,
    Saving,
}
