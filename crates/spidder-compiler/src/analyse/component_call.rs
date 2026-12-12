//! Calls to other components inside a view: each argument checked against
//! the called component's signature, and `children=` passed as a slot.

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
        // keyword-only ones.
        let positional: Vec<&Param> =
            signature.params.iter().filter(|param| !param.keyword_only).collect();
        if call.arguments.args.len() > positional.len() {
            return Err(CompileError::new(
                ErrorKind::TooManyArgs {
                    component,
                    max: positional.len(),
                    found: call.arguments.args.len(),
                },
                call.arguments.args[positional.len()].range().start(),
            ));
        }
        let mut bound: Vec<(&Param, &PyExpr)> =
            positional.into_iter().zip(call.arguments.args.iter()).collect();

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
                ));
            };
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
        let args = bound
            .into_iter()
            .map(|(param, value)| Ok((param.name.clone(), self.argument(&component, param, value)?)))
            .collect::<Result<_, CompileError>>()?;

        Ok((Node::Component { at: offset.to_u32(), name: component, args }, key))
    }

    /// Analyse one argument to a component, according to the parameter's role.
    pub(super) fn argument(&self, component: &str, param: &Param, value: &PyExpr) -> Result<Arg, CompileError> {
        let offset = value.range().start();
        match param.role {
            PropRole::Children => Ok(Arg::Children(match value {
                // Nothing to place, not the text "None".
                PyExpr::NoneLiteral(_) => Vec::new(),
                PyExpr::List(list) => {
                    list.elts.iter().map(|child| self.node(child)).collect::<Result<_, _>>()?
                }
                other => vec![self.node(other)?],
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
                    Ok(Arg::Callback(Callback::Lambda { params, action }))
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
                // `Picker(on_pick=set_size)`: the setter takes one value.
                PyExpr::Name(name) if self.is_setter(name.id.as_str()) => {
                    if let Some(expected) = param.arity.filter(|expected| *expected != 1) {
                        return Err(CompileError::new(
                            ErrorKind::CallbackArity { name: param.name.clone(), expected, found: 1 },
                            offset,
                        ));
                    }
                    Ok(Arg::Callback(Callback::Forward(name.id.to_string())))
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
                _ => Err(CompileError::new(
                    ErrorKind::CallbackExpected { name: param.name.clone() },
                    offset,
                )),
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
                Ok(Arg::Value(expr))
            }
        }
    }

    /// Whether a call builds view nodes (an element or a component) rather
    /// than computing a value.
    pub(super) fn renders(&self, call: &ast::ExprCall) -> bool {
        match call.func.as_ref() {
            PyExpr::Name(name) => {
                ELEMENTS.contains(&name.id.as_str()) || self.signature(name.id.as_str()).is_some()
            }
            _ => false,
        }
    }

    /// Whether `name` is the current component's `children`.
    pub(super) fn is_slot(&self, name: &str) -> bool {
        self.prop(name).is_some_and(|prop| prop.role == PropRole::Children)
    }

}
