//! The view a component returns: elements, text, conditionals (`a if c else
//! b`) and list comprehensions, which become keyed lists.

use super::*;

impl<'a> Analyser<'a> {
    /// Analyse a view expression into a `Node`.
    pub(super) fn node(&self, expr: &PyExpr) -> Result<Node, CompileError> {
        // `cell(row, key)`: a prop of this component that builds elements.
        // `cell(row, key) or span(row[key])`: this component's own, when the
        // caller's lambda gives `None`.
        if let Some((call, other)) = self.builder_call(expr) {
            let (at, builder, args) = self.given(call)?;
            let fallback = other.map_or(Ok(None), |other| self.branch(other))?;
            return Ok(Node::Pick { at, builder, args, fallback });
        }
        match expr {
            // `len(items)` and friends in child position are text.
            PyExpr::Call(call) if self.is_value_call(call) => {
                Ok(Node::Text(self.shown(self.expr(expr)?)))
            }
            PyExpr::Call(call) => {
                let (node, key) = self.call_node(call)?;
                if let Some(key) = key {
                    return Err(CompileError::new(ErrorKind::KeyOutsideList, key.range().start()));
                }
                Ok(node)
            }
            // `children` in child position: where the caller's elements go.
            PyExpr::Name(name) if self.is_slot(name.id.as_str()) => {
                Ok(Node::Slot(name.id.to_string()))
            }
            // When both branches are plain values (`"On" if x else "Off"`),
            // keep one text node and rewrite it, rather than swapping nodes.
            PyExpr::If(cond)
                if self.is_text_value(&cond.body) && self.is_text_value(&cond.orelse) =>
            {
                Ok(Node::Text(self.shown(self.expr(expr)?)))
            }
            // Otherwise `a if test else b` in child position swaps subtrees.
            PyExpr::If(cond) => Ok(Node::Show {
                at: cond.range().start().to_u32(),
                test: self.condition(&cond.test)?,
                then: self.branch(&cond.body)?,
                otherwise: self.branch(&cond.orelse)?,
            }),
            // `[li(t) for t in todos]` in child position renders a keyed list.
            PyExpr::ListComp(comp) => self.each(comp),
            // `ul(li(t) for t in todos)`: the same, written without brackets.
            PyExpr::Generator(generator) => self.each(&list_comp(generator)),
            // A bare literal or name in child position is text.
            _ => Ok(Node::Text(self.shown(self.expr(expr)?))),
        }
    }

    /// Whether a call is to this component's own prop that builds elements.
    pub(super) fn is_builder_call(&self, call: &ast::ExprCall) -> bool {
        matches!(call.func.as_ref(), PyExpr::Name(name) if self.builder_prop(name.id.as_str()).is_some())
    }

    /// `cell(row, key)` or `cell(row, key) or other`, where `cell` is this
    /// component's own prop that builds elements: the call, and the other.
    pub(super) fn builder_call<'e>(&self, expr: &'e PyExpr) -> Option<(&'e ast::ExprCall, Option<&'e PyExpr>)> {
        let (first, other) = match expr {
            PyExpr::BoolOp(bool_op) if bool_op.op == ast::BoolOp::Or => match bool_op.values.as_slice() {
                [first, other] => (first, Some(other)),
                _ => return None,
            },
            first => (first, None),
        };
        match first {
            PyExpr::Call(call) if self.is_builder_call(call) => Some((call, other)),
            _ => None,
        }
    }

    /// Analyse one branch of a conditional. `None` or `[]` means "render nothing".
    pub(super) fn branch(&self, expr: &PyExpr) -> Result<Option<Box<Node>>, CompileError> {
        if renders_nothing(expr) {
            return Ok(None);
        }
        Ok(Some(Box::new(self.node(expr)?)))
    }

    /// Analyse `[row for var in source if cond]` in child position.
    pub(super) fn each(&self, comp: &ast::ExprListComp) -> Result<Node, CompileError> {
        let (var, unpack, source, conditions) = self.clauses(comp)?;

        // Filters run over plain items as part of computing the visible list.
        let source = if conditions.is_empty() {
            source
        } else {
            // With unpacking, the filter's parameter is destructured, so the
            // item is put back together from its names.
            let item = if unpack.is_empty() {
                Expr::VarRead(var.clone())
            } else {
                Expr::List(unpack.iter().map(|name| Expr::VarRead(name.clone())).collect())
            };
            Expr::Comprehension {
                elt: Box::new(item),
                var: var.clone(),
                unpack: unpack.clone(),
                source: Box::new(self.iterable(source)),
                conditions,
            }
        };

        // The row's item is reactive inside the row, so a replaced item updates
        // only the nodes that read it. Unpacked names read its positions.
        let mut row_scope = self.with_local(&var, LocalKind::Row);
        for (position, name) in unpack.iter().enumerate() {
            row_scope = row_scope.with_local(name, LocalKind::RowPart(var.clone(), position));
        }
        let (row, key) = match comp.elt.as_ref() {
            PyExpr::Call(call) if !self.is_value_call(call) => {
                let (row, key) = row_scope.call_node(call)?;
                // A row is moved as one DOM node, so a component row must
                // render exactly one element.
                if let Node::Component { name, .. } = &row
                    && !self.single_element(name) {
                        return Err(CompileError::new(
                            ErrorKind::ComponentRowRoot { name: name.clone() },
                            call.range().start(),
                        ));
                    }
                (row, key)
            }
            PyExpr::If(_) => {
                return Err(CompileError::new(
                    ErrorKind::RowRoot { found: "a conditional" },
                    comp.elt.range().start(),
                ));
            }
            PyExpr::ListComp(_) | PyExpr::Generator(_) => {
                return Err(CompileError::new(
                    ErrorKind::RowRoot { found: "a nested list" },
                    comp.elt.range().start(),
                ));
            }
            other => (Node::Text(row_scope.shown(row_scope.expr(other)?)), None),
        };

        // The key is computed from the plain item, before any row exists.
        let key = match key {
            None => None,
            Some(keyword) => {
                let mut key_scope = self.with_local(&var, LocalKind::Value);
                for name in &unpack {
                    key_scope = key_scope.with_local(name, LocalKind::Value);
                }
                let key = key_scope.expr(&keyword.value)?;
                if key.is_dynamic() {
                    return Err(CompileError::new(
                        ErrorKind::KeyReadsState,
                        keyword.range().start(),
                    ));
                }
                Some(key)
            }
        };

        Ok(Node::Each {
            at: comp.range().start().to_u32(),
            source,
            var,
            unpack,
            key,
            row: Box::new(row),
        })
    }

    /// One `for` clause of a comprehension.
    ///
    /// Returns the loop variable, the names it is unpacked into (if any),
    /// the source, the `if` filters, and the scope that reads the clauses
    /// after it and the item, where the loop's names are plain values.
    #[allow(clippy::type_complexity)]
    pub(super) fn clause(
        &self,
        generator: &ast::Comprehension,
    ) -> Result<(String, Vec<String>, Expr, Vec<Expr>, Self), CompileError> {
        if generator.is_async {
            return Err(CompileError::new(
                ErrorKind::ComprehensionShape { found: "`async for`" },
                generator.range().start(),
            ));
        }
        // `for todo in ...`, `for i, todo in ...`, or `for i, (a, *b) in ...`.
        let Some(target) = target(&generator.target) else {
            return Err(CompileError::new(
                ErrorKind::ComprehensionShape {
                    found: "this loop target (use a name, or names: `for i, todo in ...`)",
                },
                generator.target.range().start(),
            ));
        };
        let source = self.expr(&generator.iter)?;
        // A name no Python code can write, unique per nesting depth.
        let item = || format!("__item{}", self.locals.len());
        let (var, unpack, source) = match target {
            Target::Name(name) => (name, Vec::new(), source),
            Target::Names(names) => (item(), names, source),
            // Each item is taken apart, checked as Python checks, into its
            // names in order.
            Target::Shaped(names, shape) => (
                item(),
                names,
                Expr::Call { function: "pyDestructureAll".into(), args: vec![source, shape] },
            ),
        };
        let mut scope = self.with_local(&var, LocalKind::Value);
        for name in &unpack {
            scope = scope.with_local(name, LocalKind::Value);
        }
        let conditions = generator
            .ifs
            .iter()
            .map(|condition| Ok(scope.truthy(scope.expr(condition)?)))
            .collect::<Result<_, CompileError>>()?;
        Ok((var, unpack, source, conditions, scope))
    }

    /// Every clause of a comprehension, for a list row: one clause as it is;
    /// several as one list of the names they bind, each item those names'
    /// values, in the order Python makes them.
    #[allow(clippy::type_complexity)]
    fn clauses(&self, comp: &ast::ExprListComp) -> Result<(String, Vec<String>, Expr, Vec<Expr>), CompileError> {
        if let [generator] = comp.generators.as_slice() {
            let (var, unpack, source, conditions, _) = self.clause(generator)?;
            return Ok((var, unpack, source, conditions));
        }
        let mut names: Vec<String> = Vec::new();
        for generator in &comp.generators {
            let bound = match target(&generator.target) {
                Some(Target::Name(name)) => vec![name],
                Some(Target::Names(bound) | Target::Shaped(bound, _)) => bound,
                // `clause` says what is wrong with it.
                None => Vec::new(),
            };
            for name in bound {
                if names.contains(&name) {
                    return Err(CompileError::new(
                        ErrorKind::ComprehensionShape {
                            found: "a name two `for` clauses bind, in a list row: give each its own name",
                        },
                        generator.target.range().start(),
                    ));
                }
                names.push(name);
            }
        }
        let source = self.comprehension(&comp.generators, &|_| {
            Ok(Expr::List(names.iter().map(|name| Expr::VarRead(name.clone())).collect()))
        })?;
        Ok((format!("__item{}", self.locals.len()), names, source, Vec::new()))
    }

    /// Children written as a list: `[a, b]`, a comprehension, or lists
    /// joined with `+`, `[header] + [row(r) for r in rows]`, each part in
    /// its place. False, adding nothing, for anything else.
    pub(super) fn child_list(&self, expr: &PyExpr, children: &mut Vec<Node>) -> Result<bool, CompileError> {
        if !is_child_list(expr) {
            return Ok(false);
        }
        match expr {
            PyExpr::List(list) => {
                for child in &list.elts {
                    children.push(self.node(child)?);
                }
            }
            PyExpr::BinOp(binop) => {
                self.child_list(&binop.left, children)?;
                self.child_list(&binop.right, children)?;
            }
            comprehension => children.push(self.node(comprehension)?),
        }
        Ok(true)
    }

    /// Analyse a call in the view: a component, or an element.
    pub(super) fn call_node<'c>(
        &self,
        call: &'c ast::ExprCall,
    ) -> Result<(Node, Option<&'c ast::Keyword>), CompileError> {
        match call.func.as_ref() {
            PyExpr::Name(callee) if self.signature(callee.id.as_str()).is_some() => {
                self.component_call(call)
            }
            // `Router` is reserved, so it can't be one of the app's components.
            PyExpr::Name(callee) if callee.id.as_str() == "Router" => Ok((self.router(call)?, None)),
            _ => self.element(call),
        }
    }

    /// Analyse `div(...)`, `button(...)` and friends.
    ///
    /// Returns the node and, separately, any `key=` keyword: only a list's
    /// row may carry one, and the caller decides whether that is the case.
    pub(super) fn element<'c>(
        &self,
        call: &'c ast::ExprCall,
    ) -> Result<(Node, Option<&'c ast::Keyword>), CompileError> {
        let offset = call.range().start();
        let PyExpr::Name(callee) = call.func.as_ref() else {
            return Err(self.call_error(call));
        };

        let tag = callee.id.to_string();
        if let Some((_, module)) = self.unresolved.iter().find(|(local, _)| *local == tag) {
            return Err(CompileError::new(
                ErrorKind::UnresolvedImport { name: tag, module: module.clone() },
                offset,
            ));
        }
        // `print(...)`, and `unique_id()` or `focus()` out of place: say what
        // they are for.
        if OTHER_PYTHON_BUILTINS.contains(&tag.as_str()) || UNSUPPORTED_BUILTINS.contains(&tag.as_str()) || (matches!(tag.as_str(), "unique_id" | "focus") && self.spidders(&tag)) {
            return Err(self.call_error(call));
        }
        if !ELEMENTS.contains(&tag.as_str()) {
            // A capitalised name is a component's, perhaps misspelled; a
            // lower-case one, an element's. `Table` is not taken for
            // `table`: it is more likely a component not imported.
            let suggestion = if tag.starts_with(char::is_uppercase) {
                crate::error::closest(
                    &tag,
                    self.components.iter().filter(|signature| signature.is_component()).map(Signature::name),
                )
            } else {
                crate::error::closest(&tag, ELEMENTS.iter().copied())
            };
            let supported = match suggestion {
                Some(_) => String::new(),
                None => format!(" (supported: {})", crate::error::a_few(ELEMENTS)),
            };
            return Err(CompileError::new(ErrorKind::UnknownElement { tag, supported }, offset).suggest(suggestion));
        }

        let mut class_name = None;
        let mut attrs = Vec::new();
        let mut handlers = Vec::new();
        let mut uses = Vec::new();
        let mut children = Vec::new();
        let mut key = None;
        // `input(type="file")`: what it holds is picked by a person, never set.
        let file_input = tag == "input"
            && call.arguments.keywords.iter().any(|keyword| {
                keyword.arg.as_ref().is_some_and(|arg| arg.as_str() == "type")
                    && matches!(&keyword.value, PyExpr::StringLiteral(s) if s.value.to_str() == "file")
            });

        // Positional arguments are children: `button("Click me")`. A list
        // literal is several children, as with `children=[...]`:
        // `ul([li("a"), li("b")])`.
        for arg in &call.arguments.args {
            // `div(*rows)`: the list goes in as it is, `div(rows)`.
            if let PyExpr::Starred(_) = arg {
                return Err(CompileError::new(ErrorKind::SpreadChildren { call: tag }, arg.range().start()));
            }
            if !self.child_list(arg, &mut children)? {
                children.push(self.node(arg)?);
            }
        }

        for keyword in &call.arguments.keywords {
            let Some(name) = keyword.arg.as_ref().map(|id| id.as_str()) else {
                return Err(CompileError::new(
                    ErrorKind::UnsupportedExpr { found: "**kwargs" },
                    keyword.range().start(),
                ));
            };

            match name {
                "value" if file_input => {
                    return Err(CompileError::new(ErrorKind::FileInputValue, keyword.range().start()));
                }
                "key" => key = Some(keyword),
                "className" | "class_name" => {
                    // Constant classes are written once; classes that read
                    // state get one effect, like dynamic text.
                    class_name = Some(self.expr(&keyword.value)?);
                }
                "children" => match &keyword.value {
                    list if self.child_list(list, &mut children)? => {}
                    PyExpr::Name(name) if self.is_slot(name.id.as_str()) => {
                        children.push(Node::Slot(name.id.to_string()));
                    }
                    _ => {
                        return Err(CompileError::new(
                            ErrorKind::UnsupportedExpr { found: "non-list children" },
                            keyword.range().start(),
                        ));
                    }
                },
                // `use=lambda el: draw_chart(el, points)`: JavaScript given the element.
                "use" => uses.push(self.element_use(&keyword.value)?),
                handler if handler.starts_with("on_") => {
                    let event = &handler["on_".len()..];
                    if let Some(meant) = meant_event(event) {
                        return Err(CompileError::new(
                            ErrorKind::UnknownEvent { event: event.to_string() },
                            keyword.range().start(),
                        )
                        .suggest(Some(format!("on_{meant}"))));
                    }
                    handlers.push(self.handler(handler, &tag, file_input, &keyword.value)?);
                }
                // `dialog(modal=True, ...)`: shown as a modal once on the page.
                "modal" => {
                    let literal_true = matches!(&keyword.value, PyExpr::BooleanLiteral(b) if b.value);
                    if tag != "dialog" || !literal_true {
                        return Err(CompileError::new(ErrorKind::ModalAttr, keyword.range().start()));
                    }
                    attrs.push(("modal".to_string(), Expr::Bool(true)));
                }
                // `video(paused=not playing, current_time=at, volume=level)`:
                // what a video or an audio is doing, set from state.
                prop if MEDIA_PROPS.contains(&prop) => {
                    if !matches!(tag.as_str(), "video" | "audio") {
                        return Err(CompileError::new(
                            ErrorKind::MediaPropOnElement { name: prop.to_string(), tag: tag.clone() },
                            keyword.range().start(),
                        ));
                    }
                    attrs.push((prop.to_string(), self.expr(&keyword.value)?));
                }
                attr if PASSTHROUGH_ATTRS.contains(&attr)
                    || attr.starts_with("aria_")
                    || attr.starts_with("data_") =>
                {
                    // `for_` exists because `for` is a Python keyword. A few
                    // SVG attributes are camel case; the rest take `-`.
                    let rendered = match CAMEL_ATTRS.iter().find(|(python, _)| *python == attr) {
                        Some((_, camel)) => camel.to_string(),
                        None => attr.trim_end_matches('_').replace('_', "-"),
                    };
                    let value = self.expr(&keyword.value)?;
                    // `style={"color": "red"}`.
                    let value = if attr == "style" { self.style(value) } else { value };
                    // A literal one; one worked out while the app runs is
                    // left off by the runtime's `appUrl`.
                    if (is_url_attr(&tag, attr) || matches!(attr, "href" | "src"))
                        && matches!(&value, Expr::Str(text) if is_script_url(text))
                    {
                        return Err(CompileError::new(ErrorKind::ScriptUrl, keyword.range().start()));
                    }
                    attrs.push((rendered, value));
                }
                other => {
                    let known = PASSTHROUGH_ATTRS
                        .iter()
                        .chain(MEDIA_PROPS)
                        .copied()
                        .chain(["className", "children", "key", "use"]);
                    return Err(CompileError::new(
                        ErrorKind::UnknownAttribute { name: other.to_string(), tag: tag.clone() },
                        keyword.range().start(),
                    )
                    .suggest(crate::error::closest(other, known)));
                }
            }
        }

        if attrs.iter().any(|(name, _)| name == "autoplay") && attrs.iter().any(|(name, _)| name == "paused") {
            return Err(CompileError::new(ErrorKind::AutoplayAndPaused, offset));
        }
        if VOID_ELEMENTS.contains(&tag.as_str()) && !children.is_empty() {
            let example = match tag.as_str() {
                "img" => "src=\"/logo.png\", alt=\"spidder\"",
                "input" => "value=name, on_input=set_name",
                "source" => "src=\"/clip.webm\", type=\"video/webm\"",
                "track" => "src=\"/clip.vtt\", kind=\"captions\", srclang=\"en\"",
                "col" => "span=2",
                "area" => "shape=\"rect\", coords=\"0,0,80,40\", href=\"/north\", alt=\"North\"",
                _ => "",
            };
            return Err(CompileError::new(ErrorKind::VoidChildren { tag, example }, offset));
        }
        Ok((Node::Element { at: offset.to_u32(), tag, class_name, attrs, handlers, uses, children }, key))
    }

    /// Whether a conditional's branch is a plain value that renders as text.
    ///
    /// Excludes element and component calls, nested conditionals, lists,
    /// `children`, and `None` or `[]` — a branch that renders nothing, which
    /// a text node cannot express.
    pub(super) fn is_text_value(&self, expr: &PyExpr) -> bool {
        if renders_nothing(expr) {
            return false;
        }
        match expr {
            PyExpr::Call(_) | PyExpr::If(_) | PyExpr::ListComp(_) => false,
            PyExpr::Name(name) => !self.is_slot(name.id.as_str()),
            _ => true,
        }
    }

}

impl<'a> Analyser<'a> {
    /// `use=lambda el: draw_chart(el, points)`: a lambda of one name, the
    /// element, whose body is a value: a call to JavaScript, or a helper.
    fn element_use(&self, value: &PyExpr) -> Result<Use, CompileError> {
        let offset = value.range().start();
        let wrong = || CompileError::new(ErrorKind::UseValue, offset);
        let PyExpr::Lambda(lambda) = value else { return Err(wrong()) };
        let params = lambda.parameters.as_deref().ok_or_else(wrong)?;
        let [param] = params.args.as_slice() else { return Err(wrong()) };
        if !params.posonlyargs.is_empty() || !params.kwonlyargs.is_empty() || params.vararg.is_some() || params.kwarg.is_some() {
            return Err(wrong());
        }
        let PyExpr::Call(call) = lambda.body.as_ref() else { return Err(wrong()) };
        let param = param.parameter.name.to_string();
        let scope = self.with_local(&param, LocalKind::Value);
        // What a `use=` call returns is spidder's, a function it calls to
        // clean up, so an `@js` function needs no return type here.
        let body = match scope.js_of(call) {
            Some(function) => scope.js_call(call, function)?,
            None => scope.expr(&lambda.body)?,
        };
        Ok(Use { param, body, at: offset.to_u32() })
    }
}

/// Whether a browser would treat `url` as a `javascript:` address: it ignores
/// leading spaces and control characters, and tabs and line breaks anywhere.
/// The runtime's `isScriptUrl` is the same test.
fn is_script_url(url: &str) -> bool {
    let cleaned: String = url
        .trim_start_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .take(11)
        .collect();
    cleaned.eq_ignore_ascii_case("javascript:")
}

/// A branch that renders nothing: `None`, or `[]`, no children, as in
/// `[li(t) for t in todos] if todos else []`.
pub(super) fn renders_nothing(expr: &PyExpr) -> bool {
    match expr {
        PyExpr::NoneLiteral(_) => true,
        PyExpr::List(list) => list.elts.is_empty(),
        _ => false,
    }
}

/// Whether children are written as a list: a list, a comprehension, or
/// such lists joined with `+`.
fn is_child_list(expr: &PyExpr) -> bool {
    match expr {
        PyExpr::List(_) | PyExpr::ListComp(_) | PyExpr::Generator(_) => true,
        PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::Add) => {
            is_child_list(&binop.left) && is_child_list(&binop.right)
        }
        _ => false,
    }
}
