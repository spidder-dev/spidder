//! Calls to other components inside a view: each argument checked against
//! the called component's signature, and `children=`, or the extra
//! positional arguments a `*children` parameter takes, passed as a slot.

use super::*;

impl<'a> Analyser<'a> {
    /// Analyse `Badge("New", tone="green")`: bind the arguments to the
    /// component's parameters the way Python would, and check each one.
    pub(super) fn component_call<'c>(
        &self,
        call: &'c ast::ExprCall,
    ) -> Result<(Node, Option<&'c ast::Keyword>), CompileError> {
        let offset = call.range().start();
        let PyExpr::Name(callee) = call.func.as_ref() else {
            return Err(self.call_error(call));
        };
        let signature = self.signature(callee.id.as_str()).expect("caller checked");
        let component = signature.name.clone();

        // Positional arguments bind to parameters in order, skipping the
        // keyword-only ones; a `*children` parameter takes the rest.
        let positional: Vec<&Param> =
            signature.params.iter().filter(|param| !param.keyword_only).collect();
        let rest = signature.params.iter().find(|param| param.collects == Collects::Positional);
        // `Card("T", *rows)` for a component with `*children`: the list goes
        // in as it is, `Card("T", rows)`.
        if let Some(spread) = call.arguments.args.iter().find(|arg| matches!(arg, PyExpr::Starred(_)))
            && rest.is_some()
        {
            return Err(CompileError::new(ErrorKind::SpreadChildren { call: component }, spread.range().start()));
        }
        let (declared, extra) =
            call.arguments.args.split_at(call.arguments.args.len().min(positional.len()));
        if !extra.is_empty() && rest.is_none() {
            return Err(CompileError::new(
                ErrorKind::TooManyArgs {
                    component,
                    max: positional.len(),
                    found: call.arguments.args.len(),
                },
                extra[0].range().start(),
            ));
        }
        let mut bound: Vec<(&Param, &PyExpr)> = positional.into_iter().zip(declared.iter()).collect();

        let mut key = None;
        for keyword in &call.arguments.keywords {
            let Some(name) = keyword.arg.as_ref().map(|id| id.as_str()) else {
                return Err(CompileError::new(
                    ErrorKind::UnsupportedExpr { found: "**kwargs" },
                    keyword.range().start(),
                ));
            };
            if name == "key" {
                key = Some(keyword);
                continue;
            }
            let Some(param) = signature.param(name) else {
                let params: Vec<&str> =
                    signature.params.iter().map(|param| param.name.as_str()).collect();
                let suggestion = crate::error::closest(name, params.iter().copied());
                return Err(CompileError::new(
                    ErrorKind::UnknownProp {
                        component,
                        name: name.to_string(),
                        params: if params.is_empty() {
                            "no arguments".into()
                        } else {
                            params.join(", ")
                        },
                    },
                    keyword.range().start(),
                )
                .suggest(suggestion));
            };
            // As in Python, `*children` is filled by position only.
            if param.collects == Collects::Positional {
                return Err(CompileError::new(
                    ErrorKind::RestByName { component, name: name.to_string() },
                    keyword.range().start(),
                ));
            }
            if bound.iter().any(|(existing, _)| existing.name == name) {
                return Err(CompileError::new(
                    ErrorKind::DuplicateProp { component, name: name.to_string() },
                    keyword.range().start(),
                ));
            }
            bound.push((param, &keyword.value));
        }

        for param in &signature.params {
            if param.default.is_none() && !bound.iter().any(|(bound, _)| bound.name == param.name)
            {
                return Err(CompileError::new(
                    ErrorKind::MissingProp { component, name: param.name.clone() },
                    offset,
                ));
            }
        }

        // Keep the parameters' order, so generated code reads like the
        // signature.
        bound.sort_by_key(|(param, _)| {
            signature.params.iter().position(|candidate| candidate.name == param.name)
        });
        // `on_close=None` or `children=None` where the parameter defaults to
        // nothing means the same as leaving it out.
        bound.retain(|(param, value)| {
            !(matches!(value, PyExpr::NoneLiteral(_))
                && param.role != PropRole::Value
                && param.default.is_some())
        });
        let mut args: Vec<(String, Arg)> = bound
            .into_iter()
            .map(|(param, value)| Ok((param.name.clone(), self.argument(&component, param, value)?)))
            .collect::<Result<_, CompileError>>()?;

        // The extra positional arguments, in order, as one set of children:
        // `Card("Title", p("a"), [p("b"), p("c")])` places all three.
        if let Some(rest) = rest.filter(|_| !extra.is_empty()) {
            let mut children = Vec::new();
            for value in extra {
                match value {
                    // Nothing to place, as `children=None` places nothing.
                    PyExpr::NoneLiteral(_) => {}
                    other => {
                        if !self.child_list(other, &mut children)? {
                            children.push(self.node(other)?);
                        }
                    }
                }
            }
            // In the signature's order, so generated code reads like it.
            let order = |name: &str| signature.params.iter().position(|param| param.name == name);
            let at = args.iter().take_while(|(name, _)| order(name) < order(&rest.name)).count();
            args.insert(at, (rest.name.clone(), Arg::Children(children)));
        }

        Ok((Node::Component { at: offset.to_u32(), name: component, args }, key))
    }

    /// Analyse one argument to a component, according to the parameter's role.
    pub(super) fn argument(&self, component: &str, param: &Param, value: &PyExpr) -> Result<Arg, CompileError> {
        let offset = value.range().start();
        match param.role {
            PropRole::Children => Ok(Arg::Children(match value {
                // Nothing to place, not the text "None".
                PyExpr::NoneLiteral(_) => Vec::new(),
                other => {
                    let mut children = Vec::new();
                    if !self.child_list(other, &mut children)? {
                        children.push(self.node(other)?);
                    }
                    children
                }
            })),

            PropRole::Callback => match value {
                PyExpr::Lambda(lambda) => {
                    // Arity first: a wrong count is the likelier mistake.
                    let found = lambda.parameters.as_ref().map_or(0, |params| params.len());
                    if let Some(expected) = param.arity.filter(|expected| *expected != found) {
                        return Err(CompileError::new(
                            ErrorKind::CallbackArity { name: param.name.clone(), expected, found },
                            offset,
                        ));
                    }
                    let (params, action) = self.lambda(&param.name, lambda)?;
                    let at = lambda.body.range().start().to_u32();
                    Ok(Arg::Callback(Callback::Lambda { params, action, at }))
                }
                PyExpr::Name(name)
                    if self.prop(name.id.as_str())
                        .is_some_and(|prop| prop.role == PropRole::Callback) =>
                {
                    let forwarded = self.prop(name.id.as_str()).expect("checked");
                    if let (Some(expected), Some(found)) = (param.arity, forwarded.arity)
                        && expected != found {
                            return Err(CompileError::new(
                                ErrorKind::CallbackArity {
                                    name: param.name.clone(),
                                    expected,
                                    found,
                                },
                                offset,
                            ));
                        }
                    Ok(Arg::Callback(Callback::Forward(name.id.to_string())))
                }
                // `Picker(on_pick=set_size)`: the setter takes one value, and so
                // does the `copy` of a `clipboard()`.
                PyExpr::Name(name) if self.is_setter(name.id.as_str()) || self.is_copier(name.id.as_str()) => {
                    if let Some(expected) = param.arity.filter(|expected| *expected != 1) {
                        return Err(CompileError::new(
                            ErrorKind::CallbackArity { name: param.name.clone(), expected, found: 1 },
                            offset,
                        ));
                    }
                    Ok(Arg::Callback(Callback::Forward(name.id.to_string())))
                }
                // `Editor(on_save=save)`: a function the component defines.
                PyExpr::Name(name) if self.own_fn(name.id.as_str()).is_some() => {
                    let own = self.own_fn(name.id.as_str()).expect("checked");
                    let (least, most) = own.takes();
                    if let Some(expected) = param.arity.filter(|expected| *expected < least || *expected > most) {
                        return Err(CompileError::new(
                            ErrorKind::CallbackArity { name: param.name.clone(), expected, found: most },
                            offset,
                        ));
                    }
                    Ok(Arg::Callback(Callback::Forward(name.id.to_string())))
                }
                // `Button("Cancel", on_click=upload.cancel)`, as on an element's event.
                PyExpr::Attribute(attr) if self.cancel(attr, true).is_some() => {
                    if let Some(expected) = param.arity.filter(|expected| *expected != 0) {
                        return Err(CompileError::new(
                            ErrorKind::CallbackArity { name: param.name.clone(), expected, found: 0 },
                            offset,
                        ));
                    }
                    let action = self.cancel(attr, true).expect("checked");
                    Ok(Arg::Callback(Callback::Lambda { params: Vec::new(), action, at: attr.range().start().to_u32() }))
                }
                // `Button("Reload", on_click=reload)`.
                PyExpr::Name(name) if self.is_function(name.id.as_str()) => {
                    if let Some(expected) = param.arity.filter(|expected| *expected != 0) {
                        return Err(CompileError::new(
                            ErrorKind::CallbackArity { name: param.name.clone(), expected, found: 0 },
                            offset,
                        ));
                    }
                    Ok(Arg::Callback(Callback::Forward(name.id.to_string())))
                }
                // `Saver(on_save=saved)`, in a test: `saved = calls()` keeps
                // what it is called with, however many values that is.
                PyExpr::Name(name) if matches!(self.local(name.id.as_str()), Some(LocalKind::Recorder)) => {
                    Ok(Arg::Callback(Callback::Forward(name.id.to_string())))
                }
                // `Button("Back", on_click=go(step - 1))`: called while the
                // page is built, as on an element's event.
                PyExpr::Call(call)
                    if self.handler_called(&param.name, call, param.arity.is_some_and(|n| n >= 1)).is_some() =>
                {
                    Err(self.handler_called(&param.name, call, param.arity.is_some_and(|n| n >= 1)).expect("checked"))
                }
                _ if self.in_test => Err(CompileError::new(
                    ErrorKind::CallbackExpectedInTest { name: param.name.clone() },
                    offset,
                )),
                _ => Err(CompileError::new(
                    ErrorKind::CallbackExpected { name: param.name.clone() },
                    offset,
                )),
            },

            PropRole::Builder => match value {
                PyExpr::Lambda(lambda) => self.builder_lambda(param, lambda),
                PyExpr::Name(name) if self.builder_prop(name.id.as_str()).is_some() => {
                    let forwarded = self.builder_prop(name.id.as_str()).expect("checked");
                    if let (Some(expected), Some(found)) = (param.arity, forwarded.arity)
                        && expected != found
                    {
                        return Err(CompileError::new(
                            ErrorKind::BuilderArity { name: param.name.clone(), expected, found },
                            offset,
                        ));
                    }
                    Ok(Arg::Builder(Builder::Forward(name.id.to_string())))
                }
                _ => Err(CompileError::new(ErrorKind::BuilderExpected { name: param.name.clone() }, offset)),
            },

            PropRole::Value => {
                match value {
                    PyExpr::Lambda(_) => {
                        return Err(CompileError::new(
                            ErrorKind::NotACallback { name: param.name.clone() },
                            offset,
                        ));
                    }
                    PyExpr::Call(call) if self.renders(call) => {
                        return Err(CompileError::new(
                            ErrorKind::ElementsInValueProp { name: param.name.clone() },
                            offset,
                        ));
                    }
                    _ => {}
                }
                let expr = self.expr(value)?;
                let found = self.kind(&expr);
                if param.kind != Kind::Unknown && found != Kind::Unknown && found != param.kind {
                    return Err(CompileError::new(
                        ErrorKind::PropKind {
                            component: component.to_string(),
                            expected: match &param.hint {
                                Some(hint) => format!("`{}: {hint}`", param.name),
                                None => format!("`{}` to be {}", param.name, param.kind.describe()),
                            },
                            found: found.describe(),
                        },
                        offset,
                    ));
                }
                // `label: str` given `5` or `date(2027, 1, 5)`: Python's own
                // checkers refuse it. A warning, not an error: a component
                // that only shows the value shows it right, and only one that
                // uses it as text (`value[:4]`) fails in the page.
                if let Some(hint) = param.hint.as_deref().filter(|hint| only_text(hint))
                    && let Some((found, fix)) = self.not_text(&expr, value)
                    && let Some(warnings) = self.warnings
                {
                    warnings.borrow_mut().push(Warning {
                        at: offset.to_u32(),
                        len: None,
                        code: "prop-not-text",
                        message: format!(
                            "`{component}()` expects `{}: {hint}`, found {found}: give it as text, {fix}",
                            param.name
                        ),
                        suggestion: None,
                    });
                }
                Ok(Arg::Value(expr))
            }
        }
    }

    /// Whether a call builds view nodes (an element or a component) rather
    /// than computing a value.
    pub(super) fn renders(&self, call: &ast::ExprCall) -> bool {
        match call.func.as_ref() {
            PyExpr::Name(name) => {
                self.is_element(name.id.as_str()) || self.signature(name.id.as_str()).is_some()
            }
            _ => false,
        }
    }

    /// The current component's prop named `name`, if it builds elements.
    pub(super) fn builder_prop(&self, name: &str) -> Option<&'a Param> {
        self.prop(name).filter(|prop| prop.role == PropRole::Builder)
    }

    /// A caller's `lambda row, key: ...` for a prop that builds elements.
    /// Its parameters are live, like a list row's item; its body may choose
    /// between branches with `a if test else b`, and `None` is a branch.
    fn builder_lambda(&self, param: &Param, lambda: &ast::ExprLambda) -> Result<Arg, CompileError> {
        let offset = lambda.range().start();
        let mut names = Vec::new();
        if let Some(parameters) = &lambda.parameters {
            if !parameters.posonlyargs.is_empty()
                || parameters.vararg.is_some()
                || parameters.kwarg.is_some()
                || !parameters.kwonlyargs.is_empty()
                || parameters.args.iter().any(|arg| arg.default.is_some())
            {
                return Err(CompileError::new(ErrorKind::BuilderExpected { name: param.name.clone() }, offset));
            }
            names.extend(parameters.args.iter().map(|arg| arg.parameter.name.to_string()));
        }
        if let Some(expected) = param.arity.filter(|expected| *expected != names.len()) {
            return Err(CompileError::new(
                ErrorKind::BuilderArity { name: param.name.clone(), expected, found: names.len() },
                offset,
            ));
        }
        let mut scope = self.clone();
        for name in &names {
            scope = scope.with_local(name, LocalKind::Row);
        }
        let choice = scope.choice(&lambda.body)?;
        Ok(Arg::Builder(Builder::Lambda { params: names, choice }))
    }

    fn choice(&self, expr: &PyExpr) -> Result<Choice, CompileError> {
        // `cell(row, key) or other`, with this component's own prop: when
        // both give `None`, so does the lambda.
        if let Some((call, other)) = self.builder_call(expr) {
            let (at, builder, args) = self.given(call)?;
            let otherwise = Box::new(other.map_or(Ok(Choice::Nothing), |other| self.choice(other))?);
            return Ok(Choice::Given { at, builder, args, otherwise });
        }
        match expr {
            _ if super::view::renders_nothing(expr) => Ok(Choice::Nothing),
            PyExpr::If(cond) => Ok(Choice::When {
                test: self.condition(&cond.test)?,
                then: Box::new(self.choice(&cond.body)?),
                otherwise: Box::new(self.choice(&cond.orelse)?),
            }),
            other => Ok(Choice::Build(Box::new(self.node(other)?))),
        }
    }

    /// Where a component calls its own prop that builds elements,
    /// `cell(row, key)`: the call's place, the prop, and what it is given.
    pub(super) fn given(&self, call: &ast::ExprCall) -> Result<(u32, String, Vec<Expr>), CompileError> {
        let offset = call.range().start();
        let PyExpr::Name(name) = call.func.as_ref() else { unreachable!("checked") };
        let builder = self.builder_prop(name.id.as_str()).expect("checked");
        let problem = |problem: String| {
            CompileError::new(ErrorKind::BuilderCall { name: builder.name.clone(), problem }, offset)
        };
        if !call.arguments.keywords.is_empty() {
            return Err(problem("takes its arguments by position".into()));
        }
        if let Some(arg) = call.arguments.args.iter().find(|arg| matches!(arg, PyExpr::Starred(_))) {
            return Err(CompileError::new(
                ErrorKind::BuilderCall { name: builder.name.clone(), problem: "takes its arguments one by one, not unpacked with `*`".into() },
                arg.range().start(),
            ));
        }
        let given = call.arguments.args.len();
        if let Some(expected) = builder.arity.filter(|expected| *expected != given) {
            return Err(problem(format!("takes {expected} argument(s), as its hint says, found {given}")));
        }
        let args = call.arguments.args.iter().map(|arg| self.expr(arg)).collect::<Result<_, _>>()?;
        Ok((offset.to_u32(), builder.name.clone(), args))
    }

    /// Whether `name` is the current component's `children`.
    pub(super) fn is_slot(&self, name: &str) -> bool {
        self.prop(name).is_some_and(|prop| prop.role == PropRole::Children)
    }

}

/// Whether a type hint takes text and nothing else, `None` aside.
fn only_text(hint: &str) -> bool {
    let hint: String = hint.chars().filter(|c| !c.is_whitespace()).collect();
    matches!(hint.as_str(), "str" | "str|None" | "None|str" | "Optional[str]" | "typing.Optional[str]")
}

/// The runtime names of the `datetime` calls that make each kind of value.
const DATES: &[&str] = &["pyDtDate", "pyDtToday", "pyDtDateFromisoformat", "pyDtDateFromtimestamp", "pyDtFromordinal"];
const DATETIMES: &[&str] = &[
    "pyDtDatetime", "pyDtNow", "pyDtDatetimeToday", "pyDtFromisoformat", "pyDtFromtimestamp", "pyDtStrptime", "pyDtCombine",
];
const TIMES: &[&str] = &["pyDtTime", "pyDtTimeFromisoformat"];

impl Analyser<'_> {
    /// What `expr` surely is when it is surely not text, and how to give it
    /// as text: a number, a bool, a date or time, or an object of one of the
    /// app's classes. `None` when it may be text, or nothing is known.
    fn not_text(&self, expr: &Expr, python: &PyExpr) -> Option<(String, String)> {
        // `str(count)` for a name, `str(5)` for a literal; `str(...)` otherwise.
        let shown = match python {
            PyExpr::Name(name) => name.id.to_string(),
            PyExpr::NumberLiteral(_) | PyExpr::BooleanLiteral(_) => match expr {
                Expr::Num(text) => text.clone(),
                Expr::Bool(value) => if *value { "True" } else { "False" }.to_string(),
                _ => "...".to_string(),
            },
            _ => "...".to_string(),
        };
        let as_str = || if shown == "..." { "with `str()` or an f-string".to_string() } else { format!("`str({shown})` or an f-string") };
        let as_iso = |example: &str| {
            let call = if shown == "..." { "its `.isoformat()`".to_string() } else { format!("`{shown}.isoformat()`") };
            format!("{call} gives it as {example}")
        };
        // `count` of `count, set_count = state(0)`: of its first value's kind.
        if let Expr::SignalRead(name) = expr
            && self.local(name).is_none()
            && let Some(signal) = self.signals.iter().rev().find(|signal| &signal.name == name)
        {
            return match signal.origin {
                crate::ir::Origin::State | crate::ir::Origin::Computed => self.not_text(&signal.initial, python),
                _ => None,
            };
        }
        let number = |expr: &Expr| self.number(expr);
        if let Some(found) = number(expr) {
            return Some((found.to_string(), as_str()));
        }
        match expr {
            Expr::Bool(_) => Some(("a bool".into(), as_str())),
            Expr::Call { function, .. } if DATES.contains(&function.as_str()) => Some(("a date".into(), as_iso("\"2027-01-05\""))),
            Expr::Call { function, .. } if DATETIMES.contains(&function.as_str()) => {
                Some(("a datetime".into(), as_iso("\"2027-01-05T09:30:00\"")))
            }
            Expr::Call { function, .. } if TIMES.contains(&function.as_str()) => Some(("a time".into(), as_iso("\"09:30:00\""))),
            // `Todo(...)`: an object of one of the app's classes, a
            // dataclass's (`make`) or another's (`New`).
            _ if made_class(expr).is_some() => {
                Some((format!("a `{}`", made_class(expr).expect("checked")), "one of its fields, or an f-string".into()))
            }
            _ => None,
        }
    }

    /// "an int" or "a float" when `expr` is surely a number.
    fn number(&self, expr: &Expr) -> Option<&'static str> {
        if self.floaty(expr) {
            return Some("a float");
        }
        match expr {
            Expr::Num(_) => Some("an int"),
            Expr::Builtin { func: Builtin::Len, .. } => Some("an int"),
            Expr::Neg(inner) => self.number(inner),
            Expr::Arith { left, right, .. } => self.number(left).and(self.number(right)).map(|_| "an int"),
            _ => None,
        }
    }
}

/// The class `expr` makes an object of: `Todo` for `Todo("milk")`.
fn made_class(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::New { class, .. } => match class.as_ref() {
            Expr::VarRead(name) => Some(name),
            _ => None,
        },
        Expr::Call { function, args } if function == "make" => match args.first() {
            Some(Expr::VarRead(name)) => Some(name),
            _ => None,
        },
        _ => None,
    }
}
