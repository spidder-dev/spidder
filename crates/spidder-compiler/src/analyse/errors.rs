//! Error messages that need to look at what was written, to say what is
//! wrong and what to write instead.

use super::statements::Made;
use super::*;

/// Python's way to wait for a server, which a component has no need of: what
/// to write instead.
pub(super) const ASYNC_DEF: &str = "an `async def`: write a plain `def`, as nothing here waits. Load with \
    `data, loading, error = fetch(url)`, send with `send, sending, error = post(url)`, and the values arrive by themselves";
pub(super) const AWAIT: &str = "`await`, as nothing here waits. Load with `data, loading, error = fetch(url)`, \
    send with `send, sending, error = post(url)`, and the values arrive by themselves";

pub(super) fn stmt_label(stmt: &Stmt) -> &'static str {
    match stmt {
        Stmt::ClassDef(_) => "a class: define it at the top of the file",
        Stmt::Import(_) | Stmt::ImportFrom(_) => "an import inside a component",
        Stmt::Expr(line) if matches!(line.value.as_ref(), PyExpr::Await(_)) => AWAIT,
        Stmt::Expr(_) => {
            "a call on a line of its own. A component's body works out values: \
             call this in a handler, or set a name to what it gives"
        }
        _ => "this statement",
    }
}

/// `call` as written, for a message: its name and each argument that is a
/// name, a dotted name, a string, a number, `True`, `False` or `None`;
/// anything else is `...`.
pub(super) fn written_call(call: &ast::ExprCall) -> String {
    let arg = |expr: &PyExpr| match expr {
        PyExpr::StringLiteral(text) => format!("{:?}", text.value.to_str()),
        PyExpr::NumberLiteral(_) | PyExpr::BooleanLiteral(_) | PyExpr::NoneLiteral(_) => written_literal(expr),
        _ => expr::dotted(expr).unwrap_or_else(|| "...".to_string()),
    };
    let mut args: Vec<String> = call.arguments.args.iter().map(arg).collect();
    args.extend(call.arguments.keywords.iter().map(|keyword| match &keyword.arg {
        Some(name) => format!("{name}={}", arg(&keyword.value)),
        None => "**...".to_string(),
    }));
    format!("{}({})", expr::dotted(&call.func).unwrap_or_else(|| "...".to_string()), args.join(", "))
}

fn written_literal(expr: &PyExpr) -> String {
    match expr {
        PyExpr::NumberLiteral(number) => match &number.value {
            ast::Number::Int(int) => int.to_string(),
            ast::Number::Float(float) => float.to_string(),
            ast::Number::Complex { .. } => "...".to_string(),
        },
        PyExpr::BooleanLiteral(value) => if value.value { "True" } else { "False" }.to_string(),
        _ => "None".to_string(),
    }
}

pub(super) fn expr_label(expr: &PyExpr) -> &'static str {
    match expr {
        PyExpr::Call(_) => "a function call",
        PyExpr::Attribute(_) => "an attribute access (use `item[\"field\"]` for dicts)",
        // A `partial()`, read as a lambda: its body starts where it does.
        PyExpr::Lambda(lambda) if lambda.body.range().start() == lambda.range.start() => {
            "`partial()` here: it goes where a lambda goes, as a handler, a callback, a `key=` or `map()`'s function"
        }
        PyExpr::Lambda(_) => "a lambda",
        PyExpr::Set(_) | PyExpr::SetComp(_) => "a set",
        PyExpr::Tuple(_) => "a tuple",
        PyExpr::BinOp(_) => "an operator other than `+`",
        PyExpr::BytesLiteral(_) => "a bytes literal: strings here are text, `\"...\"`",
        PyExpr::NumberLiteral(_) => "a complex number",
        PyExpr::Await(_) => AWAIT,
        PyExpr::Yield(_) | PyExpr::YieldFrom(_) => "`yield`",
        PyExpr::Starred(_) => "`*` here: spread a list inside a list, `[*items, item]`",
        PyExpr::Slice(_) => "a slice outside `[...]`",
        PyExpr::EllipsisLiteral(_) => "`...`",
        PyExpr::FString(_) | PyExpr::TString(_) => "this f-string",
        _ => "this expression",
    }
}

impl<'a> Analyser<'a> {
    /// `PEOPLE.sort()` on a line of its own in a component's body, where
    /// `PEOPLE` is a constant of the file: the error that says to work out a
    /// new value from it instead.
    pub(super) fn constant_changed(&self, line: &PyExpr) -> Option<CompileError> {
        let PyExpr::Call(call) = line else { return None };
        let PyExpr::Attribute(attribute) = call.func.as_ref() else { return None };
        let PyExpr::Name(name) = attribute.value.as_ref() else { return None };
        let (name, method) = (name.id.as_str(), attribute.attr.as_str());
        if !MUTATORS.contains(&method) || self.local(name).is_some() || self.definition(name).is_none() {
            return None;
        }
        let mine = if name.to_lowercase() != name { name.to_lowercase() } else { format!("my_{name}") };
        let fix = match changed(name, method, call, self.what_holds(name)) {
            Some(new) => format!("`{mine} = {new}`"),
            None => format!("`{mine} = ...`, made from `{name}`"),
        };
        Some(CompileError::new(
            ErrorKind::ConstantChanged { what: format!("{name}.{method}()"), name: name.to_string(), fix },
            call.range().start(),
        ))
    }

    /// If `call` mutates a value in place, explain the immutable alternative.
    pub(super) fn mutation_error(&self, call: &ast::ExprCall) -> Option<CompileError> {
        let PyExpr::Attribute(attribute) = call.func.as_ref() else {
            return None;
        };
        let method = attribute.attr.as_str();
        if !MUTATORS.contains(&method) {
            return None;
        }
        let target = match attribute.value.as_ref() {
            PyExpr::Name(name) => name.id.to_string(),
            _ => "value".to_string(),
        };
        // A test changes a list it made as a line of its own; in a lambda,
        // what it wants is most likely a callback's calls.
        if self.in_test {
            return Some(CompileError::new(
                ErrorKind::MutationInTest { target, method: method.to_string() },
                call.range().start(),
            ));
        }
        // In a helper there is no setter: a value it did not make is the
        // caller's. A component's own function has the component's setters.
        if self.in_helper && self.own_function.is_none() {
            return Some(self.changed_outside(&target, call));
        }
        // Shared state's setter is a signal of its own, so a value without
        // one here falls back to the usual name.
        let setter = self
            .signals
            .iter()
            .rev()
            .find(|signal| signal.name == target)
            .map(|signal| signal.setter.clone())
            .filter(|setter| !setter.is_empty())
            .unwrap_or_else(|| format!("set_{target}"));
        let new = changed(&target, method, call, self.what_holds(&target)).unwrap_or_else(|| "new_value".to_string());
        let hint = format!("`{setter}({new})`");
        Some(CompileError::new(
            ErrorKind::Mutation { target, method: method.to_string(), hint },
            call.range().start(),
        ))
    }

    /// The error for `rows.pop()` in a function that did not make `rows`:
    /// change a copy, made as what `rows` is.
    pub(super) fn changed_outside(&self, target: &str, call: &ast::ExprCall) -> CompileError {
        let method = match call.func.as_ref() {
            PyExpr::Attribute(attribute) => attribute.attr.as_str(),
            _ => "",
        };
        // Without a type, the method says what it can be.
        let made = self.made_like(target).or(match method {
            "add" | "discard" => Some(Made::Set),
            "update" | "setdefault" | "popitem" | "subtract" => Some(Made::Dict),
            "appendleft" | "popleft" | "extendleft" | "rotate" => Some(Made::Deque),
            "pop" if takes_key(call) => Some(Made::Dict),
            // `rows.pop(x)`: a list's place, or a dict's key.
            "pop" if call.arguments.args.first().is_some_and(|given| whole_number(given).is_none()) => None,
            _ => Some(Made::List),
        });
        CompileError::new(
            ErrorKind::ChangeOutside { what: format!("{target}.{method}()"), target: target.to_string(), copy: copy_of(target, made) },
            call.range().start(),
        )
    }

    /// What `name` holds, as far as it is known: the type a function's
    /// parameter is given, a state's first value, a prop's type or a
    /// constant's value. Only for what an error suggests: a type hint and a
    /// first value promise nothing.
    fn what_holds(&self, name: &str) -> Kind {
        if let Some((_, kind)) = self.hinted.iter().rev().find(|(hinted, _)| hinted == name) {
            return *kind;
        }
        if self.signals.iter().any(|signal| signal.name == name) {
            return self.kind(&Expr::SignalRead(name.to_string()));
        }
        if let Some(prop) = self.prop(name) {
            return prop.kind;
        }
        match self.definition(name).map(|definition| definition.defines) {
            Some(Defines::Constant(kind, _) | Defines::SharedValue(kind)) if self.local(name).is_none() => kind,
            _ => Kind::Unknown,
        }
    }

    /// What `what_holds` says, when it is a list, a dict or a set.
    pub(super) fn made_like(&self, name: &str) -> Option<Made> {
        match self.what_holds(name) {
            Kind::List => Some(Made::List),
            Kind::Dict => Some(Made::Dict),
            Kind::Set => Some(Made::Set),
            Kind::Scalar | Kind::Tuple | Kind::Unknown => None,
        }
    }

    /// The error for `fetch()`, `read_text()`, `clipboard()` or a sender called anywhere but
    /// on a line of a component's body, where each is declared once: in a
    /// handler, in a function outside the component, under an `if`, or in
    /// the middle of a value.
    pub(super) fn request_misplaced(&self, call: &ast::ExprCall) -> Option<CompileError> {
        let PyExpr::Name(callee) = call.func.as_ref() else { return None };
        let name = callee.id.as_str();
        let request = matches!(name, "fetch" | "read_text" | "clipboard") || SENDERS.iter().any(|(sender, _)| *sender == name);
        if !request || !self.spidders(name) {
            return None;
        }
        if name == "clipboard" {
            let place = if self.own_function.is_some() || self.in_lambda {
                "not in a handler"
            } else if self.in_block {
                "not under an `if` or in a loop"
            } else if self.in_helper && self.current.is_none() {
                "not in a function outside it"
            } else {
                "with names for what it gives"
            };
            let fix = "`copy, copied, error = clipboard()` declares it, and a handler calls `copy(text)`".to_string();
            return Some(CompileError::new(ErrorKind::RequestMisplaced { name: name.to_string(), place, fix }, call.range().start()));
        }
        let url = match call.arguments.args.first() {
            Some(PyExpr::StringLiteral(url)) => format!("{:?}", url.value.to_str()),
            _ => "...".to_string(),
        };
        let line = |given: &str| match name {
            "fetch" => format!("`data, loading, error, reload = fetch({given})`"),
            "read_text" => format!("`text, reading, error = read_text({given})`"),
            _ => format!("`send, sending, error = {name}({given})`"),
        };
        let (place, fix) = if self.own_function.is_some() || self.in_lambda {
            let fix = match name {
                "fetch" => format!("{} loads it, and a handler calls `reload()` to load it again", line(&url)),
                "read_text" => format!("{} reads `file`, a state the handler sets", line("file")),
                _ => format!("{} declares the request once, and the handler calls `send(...)` to make it", line(&url)),
            };
            ("not in a handler", fix)
        } else if self.in_block {
            let fix = match name {
                "fetch" => format!("to load only at times, fetch `None` at the others: {}", line("url if ready else None")),
                "read_text" => format!("to read only at times, read `None` at the others: {}", line("file if ready else None")),
                _ => format!("{} declares the request, and nothing is sent until a handler calls `send(...)`", line(&url)),
            };
            ("not under an `if` or in a loop", fix)
        } else if self.in_helper && self.current.is_none() {
            let call = self.helper_call.as_deref().unwrap_or("address()");
            let fix = match name {
                "read_text" => format!("have the function take the text, and read the file in the component: {}", line("file")),
                _ => format!("have the function return the address, `return {url}`, and use it in the component: {}", line(call)),
            };
            ("not in a function outside it", fix)
        } else {
            let fix = match name {
                "fetch" => format!("{} loads it, and `data` is what the view shows", line(&url)),
                "read_text" => format!("{} reads it, and `text` is what the view shows", line("file")),
                _ => format!("{} declares the request, and a handler calls `send(...)` to make it", line(&url)),
            };
            ("with names for what it gives", fix)
        };
        Some(CompileError::new(ErrorKind::RequestMisplaced { name: name.to_string(), place, fix }, call.range().start()))
    }

    /// The error for using what an import gave, if `expr` starts with a name
    /// from a package or a file that isn't there: `pd` in
    /// `pd.read_csv(url).head()`. A prop, a variable or a function of that
    /// name hides the import, as in Python.
    pub(super) fn import_error(&self, expr: &PyExpr) -> Option<CompileError> {
        let mut first = expr;
        let name = loop {
            // `urllib.parse.quote(text)`, beside `import urllib.request`.
            if self.module_of(first).is_some() {
                return None;
            }
            first = match first {
                PyExpr::Attribute(attribute) => attribute.value.as_ref(),
                PyExpr::Call(call) => call.func.as_ref(),
                PyExpr::Subscript(subscript) => subscript.value.as_ref(),
                PyExpr::Name(name) => break name.id.as_str(),
                _ => return None,
            };
        };
        let hidden = self.local(name).is_some()
            || self.current.is_some_and(|current| current.param(name).is_some())
            || self.signals.iter().any(|signal| signal.name == name || signal.setter == name)
            || self.version_of(name).is_some()
            || self.own_fn(name).is_some()
            || self.is_function(name)
            || self.signature(name).is_some();
        if hidden {
            return None;
        }
        let find = |names: &[(String, String)]| names.iter().find(|(local, _)| local == name).map(|(_, module)| module.clone());
        let kind = if let Some(module) = find(self.packages) {
            ErrorKind::PackageInBrowser { module }
        } else {
            ErrorKind::UnresolvedImport { name: name.to_string(), module: find(self.unresolved)? }
        };
        Some(CompileError::new(kind, first.range().start()))
    }

    /// The error for a call that is neither an element nor a builtin.
    pub(super) fn call_error(&self, call: &ast::ExprCall) -> CompileError {
        let offset = call.range().start();
        if let Some(err) = self.import_error(&call.func) {
            return err;
        }
        match call.func.as_ref() {
            // `str(cell(row))`: what a builder builds goes in the view, not in a value.
            PyExpr::Name(name) if self.builder_prop(name.id.as_str()).is_some() => {
                CompileError::new(ErrorKind::BuilderAsValue { name: name.id.to_string() }, offset)
            }
            // `set_cart(...)` in a helper: only a component sets shared state.
            PyExpr::Name(name)
                if self.local(name.id.as_str()).is_none()
                    && self
                        .definition(name.id.as_str())
                        .is_some_and(|definition| matches!(definition.defines, Defines::SharedSetter)) =>
            {
                CompileError::new(ErrorKind::SharedOutsideComponent { name: name.id.to_string() }, offset)
            }
            // `input(id=unique_id())`: made once, on a line of the body.
            PyExpr::Name(name) if name.id.as_str() == "unique_id" && self.spidders("unique_id") => {
                CompileError::new(ErrorKind::UniqueIdPlace, offset)
            }
            // `focus(...)` outside a handler: it moves focus when something happens.
            PyExpr::Name(name) if name.id.as_str() == "focus" && self.spidders("focus") => {
                CompileError::new(ErrorKind::FocusPlace, offset)
            }
            // `location()` in a handler, a helper or the view: declared once, in the body.
            PyExpr::Name(name) if name.id.as_str() == "location" && self.spidders("location") => {
                CompileError::new(ErrorKind::LocationPlace, offset)
            }
            // `put(...)` in a handler or a helper: a request is declared in the body.
            PyExpr::Name(_) if self.request_misplaced(call).is_some() => {
                self.request_misplaced(call).expect("checked")
            }
            PyExpr::Name(name) => {
                CompileError::new(ErrorKind::UnsupportedCall { name: name.id.to_string() }, offset)
            }
            PyExpr::Attribute(attribute) => CompileError::new(
                ErrorKind::UnsupportedCall { name: format!(".{}", attribute.attr) },
                offset,
            ),
            // `Card["p-4"](...)`: brackets are an element's way to give classes.
            PyExpr::Subscript(subscript)
                if matches!(subscript.value.as_ref(), PyExpr::Name(name)
                    if self.signature(name.id.as_str()).is_some_and(|signature| signature.is_component())) =>
            {
                let PyExpr::Name(name) = subscript.value.as_ref() else { unreachable!("matched") };
                CompileError::new(ErrorKind::ComponentBrackets { name: name.id.to_string() }, offset)
            }
            _ => CompileError::new(ErrorKind::UnsupportedExpr { found: "a function call" }, offset),
        }
    }
}

/// How a function makes its own copy of `target`, to change that.
pub(super) fn copy_of(target: &str, made: Option<Made>) -> String {
    match made {
        Some(Made::List) => format!("mine = list({target})"),
        Some(Made::Dict) => format!("mine = {{**{target}}}"),
        Some(Made::Set) => format!("mine = set({target})"),
        Some(Made::Deque) => format!("mine = deque({target})"),
        Some(Made::Object) | None => format!("mine = list({target})` or `mine = {{**{target}}}"),
    }
}

/// What `target.method(...)` leaves, written as a new value of the same
/// kind; `None` where there is no short way to write it.
fn changed(target: &str, method: &str, call: &ast::ExprCall, kind: Kind) -> Option<String> {
    let first = call.arguments.args.first();
    Some(match method {
        "append" => format!("{target} + [item]"),
        "extend" => format!("{target} + more"),
        "sort" => format!("sorted({target})"),
        "reverse" => format!("list(reversed({target}))"),
        "add" => format!("{target} | {{item}}"),
        // Only a set has `discard`.
        "discard" => format!("{target} - {{item}}"),
        "remove" | "pop" if kind == Kind::Set => format!("{target} - {{item}}"),
        "remove" => format!("[x for x in {target} if x != item]"),
        "update" if kind == Kind::Set => format!("{target} | more"),
        "update" => format!("{{**{target}, \"key\": value}}"),
        "setdefault" => format!("{{\"key\": value, **{target}}}"),
        "clear" => match kind {
            Kind::Set => "set()".to_string(),
            Kind::Dict => "{}".to_string(),
            _ => "[]".to_string(),
        },
        "pop" if kind == Kind::Dict || (kind != Kind::List && takes_key(call)) => {
            format!("{{k: v for k, v in {target}.items() if k != key}}")
        }
        "pop" => match first.map(whole_number) {
            None | Some(Some(-1)) => format!("{target}[:-1]"),
            Some(Some(0)) => format!("{target}[1:]"),
            // `enumerate` counts from the start.
            Some(Some(back)) if back < 0 => format!("[x for i, x in enumerate({target}) if i != len({target}) - {}]", -back),
            Some(_) => format!("[x for i, x in enumerate({target}) if i != index]"),
        },
        _ => return None,
    })
}

/// Whether `prices.pop(...)` is a dict's: `pop("a")`, or `pop(key, None)`.
fn takes_key(call: &ast::ExprCall) -> bool {
    call.arguments.args.len() > 1 || matches!(call.arguments.args.first(), Some(PyExpr::StringLiteral(_)))
}

/// A whole number written out, `2` or `-1`.
fn whole_number(expr: &PyExpr) -> Option<i64> {
    match expr {
        PyExpr::NumberLiteral(number) => match &number.value {
            ast::Number::Int(int) => int.as_i64(),
            _ => None,
        },
        PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::USub) => whole_number(&unary.operand).map(|number| -number),
        _ => None,
    }
}
