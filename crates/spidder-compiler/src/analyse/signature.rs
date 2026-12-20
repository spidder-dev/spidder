//! Signatures: what each component and helper function in a file takes,
//! read before any body is analysed, so a call can be checked against the
//! function it calls wherever that is defined.

use super::*;

/// What a caller needs to know about a component, before its body is read.
#[derive(Clone)]
pub struct Signature {
    pub(super) name: String,
    pub(super) params: Vec<Param>,
    /// The function the component's `return` calls, if it returns a call.
    /// `None` for an imported component, whose calls belong to its own file.
    pub(super) returns: Option<String>,
    /// Whether it renders exactly one element, so it can be a list row.
    pub(super) single: bool,
    /// A component, a helper function, or a constant.
    pub(super) defines: Defines,
}

/// What a top-level name in a file is.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Defines {
    Component,
    /// A plain `def`: its parameters are the signature's params.
    Function,
    /// `NAME = value`, of this kind.
    Constant(Kind),
    /// `cart` of `cart, set_cart = state([])` at the top of a file: a live
    /// value every component shares, of this kind.
    SharedValue(Kind),
    /// `set_cart`, which sets it.
    SharedSetter,
    /// A JavaScript function declared with `@js`, returning this kind
    /// (from its `->` annotation).
    Js(Kind),
    /// A `@dataclass`: its fields are the signature's params.
    Record,
    /// A test in a test file: run, never called.
    Test,
}

impl Signature {
    /// The component's, helper's or constant's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Whether this is a component, rather than a helper or a constant.
    pub fn is_component(&self) -> bool {
        self.defines == Defines::Component
    }

    /// The same signature as seen from another file: its `return` is only
    /// meaningful in its own file, so only the conclusion travels.
    pub fn exported(&self) -> Signature {
        Signature { returns: None, ..self.clone() }
    }
}

impl Signature {
    pub(super) fn param(&self, name: &str) -> Option<&Param> {
        self.params.iter().find(|param| param.name == name)
    }

    pub(super) fn props(&self) -> Vec<Prop> {
        self.params
            .iter()
            .map(|param| Prop {
                name: param.name.clone(),
                role: param.role,
                default: param.default.clone(),
            })
            .collect()
    }
}

/// One parameter of a component.
#[derive(Clone)]
pub(super) struct Param {
    pub(super) name: String,
    pub(super) role: PropRole,
    /// From the type hint, else from the default.
    pub(super) kind: Kind,
    /// The number of arguments a callback takes, from `Callable[[A, B], R]`.
    pub(super) arity: Option<usize>,
    /// The type hint as written, for diagnostics.
    pub(super) hint: Option<String>,
    pub(super) default: Option<Expr>,
    /// Declared after `*`, so it can only be passed by keyword. A helper's
    /// `*args` and `**kwargs` count as keyword-only: no argument fills them
    /// by position alone.
    pub(super) keyword_only: bool,
    /// How a helper's parameter takes its arguments; a component's take one each.
    pub(super) collects: Collects,
}

/// What a parameter collects: one argument, one given by position only
/// (before a `/`), the extra positional ones, or the extra keyword ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Collects {
    One,
    ByPosition,
    Positional,
    Keywords,
}

/// Read a component's name and parameters.
pub(super) fn signature(func: &ast::StmtFunctionDef, source: &str) -> Result<Signature, CompileError> {
    let name = func.name.to_string();
    let offset = func.range().start();
    if let Some(taken) = reserved(&name) {
        return Err(CompileError::new(ErrorKind::ReservedComponentName { name, taken }, offset));
    }

    let parameters = &func.parameters;
    let unsupported = |found, at: TextSize| {
        Err(CompileError::new(ErrorKind::UnsupportedParam { found }, at))
    };
    if let Some(param) = parameters.posonlyargs.first() {
        return unsupported("positional-only parameters (`/`)", param.range().start());
    }
    if let Some(param) = &parameters.vararg {
        return unsupported("`*args`", param.range().start());
    }
    if let Some(param) = &parameters.kwarg {
        return unsupported("`**kwargs`", param.range().start());
    }

    let mut params = Vec::new();
    let declared = parameters.args.iter().map(|param| (param, false));
    let keyword_only = parameters.kwonlyargs.iter().map(|param| (param, true));
    for (param, keyword_only) in declared.chain(keyword_only) {
        params.push(read_param(param, keyword_only, source)?);
    }

    let returns = func.body.iter().find_map(|stmt| match stmt {
        Stmt::Return(ast::StmtReturn { value: Some(value), .. }) => match value.as_ref() {
            PyExpr::Call(call) => match call.func.as_ref() {
                PyExpr::Name(callee) => Some(callee.id.to_string()),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    });

    Ok(Signature { name, params, returns, single: false, defines: Defines::Component })
}

/// What a component name would clash with, if anything.
pub(super) fn reserved(name: &str) -> Option<&'static str> {
    // The later elements give way to the app's own names instead.
    if ELEMENTS.contains(&name) && !YIELDING_ELEMENTS.contains(&name) {
        Some("an HTML element")
    } else if BUILTINS.contains(&name) || OTHER_PYTHON_BUILTINS.contains(&name) {
        Some("a Python builtin")
    } else if matches!(name, "state" | "component" | "Router" | "navigate" | "location") {
        Some("part of spidder")
    } else {
        None
    }
}

/// Read one parameter: its role, kind, arity and default.
pub(super) fn read_param(
    param: &ast::ParameterWithDefault,
    keyword_only: bool,
    source: &str,
) -> Result<Param, CompileError> {
    let name = param.parameter.name.to_string();
    let offset = param.range().start();
    if name == "key" {
        return Err(CompileError::new(
            ErrorKind::UnsupportedParam {
                found: "a parameter named `key` (it is reserved for list rows)",
            },
            offset,
        ));
    }
    let annotation = param.parameter.annotation.as_deref();
    let role = if name == "children" {
        PropRole::Children
    } else if annotation.is_some_and(returns_element) {
        PropRole::Builder
    } else if name.starts_with("on_") || annotation.is_some_and(is_callable) {
        PropRole::Callback
    } else {
        PropRole::Value
    };

    match (role, param.default.as_deref()) {
        (PropRole::Children, Some(default))
            if !matches!(default, PyExpr::NoneLiteral(_))
                && !matches!(default, PyExpr::List(list) if list.elts.is_empty()) =>
        {
            return Err(CompileError::new(ErrorKind::ChildrenDefault, offset));
        }
        (PropRole::Callback, Some(default)) if !matches!(default, PyExpr::NoneLiteral(_)) => {
            return Err(CompileError::new(ErrorKind::CallbackDefault { name }, offset));
        }
        (PropRole::Builder, Some(default)) if !matches!(default, PyExpr::NoneLiteral(_)) => {
            return Err(CompileError::new(ErrorKind::BuilderDefault { name }, offset));
        }
        _ => {}
    }
    // A default is a constant: nothing is in scope while it is analysed.
    let default = match param.default.as_deref() {
        None => None,
        Some(value) => Some(Analyser::new(&[]).expr(value)?),
    };

    let kind = match (annotation, &default) {
        (Some(annotation), _) => annotation_kind(annotation),
        (None, Some(Expr::None)) | (None, None) => Kind::Unknown,
        (None, Some(default)) => Analyser::new(&[]).kind(default),
    };
    let arity = annotation.and_then(callable_arity);
    let hint = annotation.map(|annotation| source[annotation.range()].to_string());
    Ok(Param { name, role, kind, arity, hint, default, keyword_only, collects: Collects::One })
}

/// Whether a type hint names `Callable`, bare or subscripted, from `typing`
/// or `collections.abc`.
pub(super) fn is_callable(annotation: &PyExpr) -> bool {
    match annotation {
        PyExpr::Name(name) => name.id.as_str() == "Callable",
        PyExpr::Attribute(attribute) => attribute.attr.as_str() == "Callable",
        // `Optional[Callable[...]]`.
        PyExpr::Subscript(subscript) if is_optional(&subscript.value) => {
            is_callable(&subscript.slice)
        }
        PyExpr::Subscript(subscript) => is_callable(&subscript.value),
        // `Callable[...] | None`.
        PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::BitOr) => {
            is_callable(&binop.left) || is_callable(&binop.right)
        }
        _ => false,
    }
}

/// Whether a hint is `Callable[[A, B], Element]`: a function that builds
/// elements. `Element` may be optional, and so may the whole hint.
pub(super) fn returns_element(annotation: &PyExpr) -> bool {
    match annotation {
        PyExpr::Subscript(subscript) if is_optional(&subscript.value) => returns_element(&subscript.slice),
        PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::BitOr) => {
            returns_element(&binop.left) || returns_element(&binop.right)
        }
        PyExpr::Subscript(subscript) if is_callable(&subscript.value) => match subscript.slice.as_ref() {
            PyExpr::Tuple(parts) => parts.elts.get(1).is_some_and(names_element),
            _ => false,
        },
        _ => false,
    }
}

/// `Element`, `spidder.Element`, `Element | None` or `Optional[Element]`.
fn names_element(hint: &PyExpr) -> bool {
    match hint {
        PyExpr::Name(name) => name.id.as_str() == "Element",
        PyExpr::Attribute(attribute) => attribute.attr.as_str() == "Element",
        PyExpr::Subscript(subscript) if is_optional(&subscript.value) => names_element(&subscript.slice),
        PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::BitOr) => {
            names_element(&binop.left) || names_element(&binop.right)
        }
        _ => false,
    }
}

pub(super) fn is_optional(value: &PyExpr) -> bool {
    match value {
        PyExpr::Name(name) => name.id.as_str() == "Optional",
        PyExpr::Attribute(attribute) => attribute.attr.as_str() == "Optional",
        _ => false,
    }
}

/// The argument count of `Callable[[A, B], R]`; `None` for `Callable[..., R]`.
pub(super) fn callable_arity(annotation: &PyExpr) -> Option<usize> {
    match annotation {
        PyExpr::Subscript(subscript) if is_optional(&subscript.value) => {
            return callable_arity(&subscript.slice);
        }
        PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::BitOr) => {
            return callable_arity(&binop.left).or_else(|| callable_arity(&binop.right));
        }
        _ => {}
    }
    let PyExpr::Subscript(subscript) = annotation else { return None };
    if !is_callable(&subscript.value) {
        return None;
    }
    let PyExpr::Tuple(parts) = subscript.slice.as_ref() else { return None };
    match parts.elts.first() {
        Some(PyExpr::List(args)) => Some(args.elts.len()),
        _ => None,
    }
}

/// The kind a type hint promises. Unrecognised hints promise nothing.
pub(super) fn annotation_kind(annotation: &PyExpr) -> Kind {
    let named = |name: &str| match name {
        "str" | "int" | "float" | "bool" | "None" => Kind::Scalar,
        "list" | "List" => Kind::List,
        "tuple" | "Tuple" => Kind::Tuple,
        "set" | "Set" => Kind::Set,
        "dict" | "Dict" => Kind::Dict,
        _ => Kind::Unknown,
    };
    match annotation {
        PyExpr::Name(name) => named(name.id.as_str()),
        PyExpr::NoneLiteral(_) => Kind::Scalar,
        // `list[str]`, `Optional[str]`.
        PyExpr::Subscript(subscript) => match subscript.value.as_ref() {
            PyExpr::Name(name) if name.id.as_str() == "Optional" => {
                join_kinds(annotation_kind(&subscript.slice), Kind::Scalar)
            }
            PyExpr::Name(name) => named(name.id.as_str()),
            _ => Kind::Unknown,
        },
        // `str | None`. `None` is a scalar, so this stays a scalar.
        PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::BitOr) => {
            join_kinds(annotation_kind(&binop.left), annotation_kind(&binop.right))
        }
        _ => Kind::Unknown,
    }
}

/// If `stmt` carries an `@component` decorator, return the function it decorates.
pub(super) fn component_function(stmt: &Stmt) -> Result<Option<&ast::StmtFunctionDef>, CompileError> {
    match stmt {
        Stmt::FunctionDef(func) if has_component_decorator(&func.decorator_list) => Ok(Some(func)),
        Stmt::ClassDef(class) if has_component_decorator(&class.decorator_list) => Err(
            CompileError::new(
                ErrorKind::ComponentNotFunction { found: "class" },
                class.range().start(),
            ),
        ),
        _ => Ok(None),
    }
}

/// A constant or helper function at the top of a file.
pub(super) enum Top<'s> {
    Constant { name: String, value: &'s PyExpr, at: TextSize },
    Function(&'s ast::StmtFunctionDef),
    /// `cart, set_cart = state([])`: shared state, `call` being `state(...)`.
    Shared { name: String, setter: String, call: &'s ast::ExprCall, at: TextSize },
    /// `@js("./chart.js") def draw_chart(el, points): ...`.
    Js { func: &'s ast::StmtFunctionDef, module: String, export: String },
    /// `@dataclass class Todo: ...`, its fields in order.
    Record { class: &'s ast::StmtClassDef, fields: Vec<Field<'s>> },
    /// `def test_...():` in a test file.
    Test(&'s ast::StmtFunctionDef),
}

/// One field of a `@dataclass`.
pub(super) struct Field<'s> {
    pub name: String,
    pub annotation: &'s PyExpr,
    pub default: FieldDefault<'s>,
}

/// What a field holds when a call leaves it out.
pub(super) enum FieldDefault<'s> {
    None,
    /// `done: bool = False`, or `field(default=False)`.
    Value(&'s PyExpr),
    /// `field(default_factory=list)`: a new `list`, `dict`, `set` or `tuple` each time.
    Factory(&'static str),
}

impl Top<'_> {
    pub(super) fn name(&self) -> &str {
        match self {
            Top::Constant { name, .. } | Top::Shared { name, .. } => name,
            Top::Function(func) | Top::Js { func, .. } | Top::Test(func) => func.name.as_str(),
            Top::Record { class, .. } => class.name.as_str(),
        }
    }

    /// Every name it defines: shared state defines two.
    pub(super) fn names(&self) -> Vec<&str> {
        match self {
            Top::Shared { name, setter, .. } => vec![name, setter],
            other => vec![other.name()],
        }
    }

    pub(super) fn at(&self) -> TextSize {
        match self {
            Top::Constant { at, .. } | Top::Shared { at, .. } => *at,
            Top::Function(func) | Top::Js { func, .. } | Top::Test(func) => func.name.range().start(),
            Top::Record { class, .. } => class.name.range().start(),
        }
    }
}

/// A top-level statement that defines a constant or a helper, if it is one.
/// Imports, docstrings and module dunders (`__all__ = [...]`) are not.
pub(super) fn top_definition(stmt: &Stmt) -> Result<Option<Top<'_>>, CompileError> {
    let named = |target: &PyExpr| match target {
        PyExpr::Name(name) => Some(name.id.to_string()),
        _ => None,
    };
    let dunder = |name: &str| name.starts_with("__") && name.ends_with("__");
    match stmt {
        Stmt::FunctionDef(func) if func.decorator_list.is_empty() => Ok(Some(Top::Function(func))),
        Stmt::FunctionDef(func) if js_decorator(&func.decorator_list).is_some() => js_function(func).map(Some),
        // `@dataclass class Todo: ...`; any other class is an error, not ignored.
        Stmt::ClassDef(class) if !has_component_decorator(&class.decorator_list) => record(class).map(Some),
        // `cart, set_cart = state([])`: state every component shares.
        Stmt::Assign(assign) if is_state_call(&assign.value) => {
            let at = assign.range().start();
            let binding = || CompileError::new(ErrorKind::StateBinding, at);
            let [PyExpr::Tuple(target)] = assign.targets.as_slice() else { return Err(binding()) };
            let [PyExpr::Name(value), PyExpr::Name(setter)] = target.elts.as_slice() else { return Err(binding()) };
            let PyExpr::Call(call) = assign.value.as_ref() else { return Err(binding()) };
            Ok(Some(Top::Shared { name: value.id.to_string(), setter: setter.id.to_string(), call, at }))
        }
        Stmt::Assign(assign) => {
            let [target] = assign.targets.as_slice() else {
                return Err(CompileError::new(
                    ErrorKind::TopLevelAssign { found: "a = b = value" },
                    assign.range().start(),
                ));
            };
            let Some(name) = named(target) else {
                return Err(CompileError::new(
                    ErrorKind::TopLevelAssign { found: "unpacking assignment" },
                    assign.range().start(),
                ));
            };
            if dunder(&name) {
                return Ok(None);
            }
            Ok(Some(Top::Constant { name, value: &assign.value, at: target.range().start() }))
        }
        // `TAX: float = 0.2`.
        Stmt::AnnAssign(assign) => match (named(&assign.target), assign.value.as_deref()) {
            (Some(name), Some(value)) if !dunder(&name) => {
                Ok(Some(Top::Constant { name, value, at: assign.target.range().start() }))
            }
            _ => Ok(None),
        },
        _ => Ok(None),
    }
}

/// `@dataclass` over a class of annotated fields.
fn record(class: &ast::StmtClassDef) -> Result<Top<'_>, CompileError> {
    let fail = |problem: String, at: TextSize| Err(CompileError::new(ErrorKind::RecordClass { problem }, at));
    let start = class.range().start();
    let decorator = match class.decorator_list.as_slice() {
        [decorator] => &decorator.expression,
        [] => return fail("is not supported: spidder compiles a class only as a `@dataclass` of fields".into(), start),
        _ => return fail("takes one decorator, `@dataclass`".into(), start),
    };
    let named = |expr: &PyExpr| matches!(expr, PyExpr::Name(name) if name.id.as_str() == "dataclass");
    match decorator {
        expr if named(expr) => {}
        PyExpr::Call(call) if named(&call.func) => {
            // `frozen=True` changes nothing: fields are never changed in place here.
            for keyword in &call.arguments.keywords {
                let ok = keyword.arg.as_ref().is_some_and(|arg| arg.as_str() == "frozen")
                    && matches!(keyword.value, PyExpr::BooleanLiteral(_));
                if !ok {
                    return fail("takes `frozen=True` or nothing: other options are not supported yet".into(), keyword.range().start());
                }
            }
            if !call.arguments.args.is_empty() {
                return fail("takes `frozen=True` or nothing".into(), call.range().start());
            }
        }
        _ => return fail("is not supported: spidder compiles a class only as a `@dataclass` of fields".into(), start),
    }
    if class.arguments.as_ref().is_some_and(|arguments| !arguments.is_empty()) {
        return fail("cannot inherit from another class yet: write out its fields".into(), start);
    }
    let mut fields = Vec::new();
    for (index, stmt) in class.body.iter().enumerate() {
        let at = stmt.range().start();
        match stmt {
            Stmt::Expr(expr) if index == 0 && matches!(expr.value.as_ref(), PyExpr::StringLiteral(_)) => {}
            Stmt::Pass(_) => {}
            Stmt::AnnAssign(assign) => {
                let PyExpr::Name(name) = assign.target.as_ref() else {
                    return fail("fields are names: `text: str`".into(), at);
                };
                let name = name.id.to_string();
                if name.starts_with("__") {
                    return fail(format!("cannot have a field named `{name}`"), at);
                }
                let default = match assign.value.as_deref() {
                    None => FieldDefault::None,
                    Some(PyExpr::Call(call)) if matches!(call.func.as_ref(), PyExpr::Name(f) if f.id.as_str() == "field") => {
                        let [keyword] = call.arguments.keywords.as_slice() else {
                            return fail("`field()` takes `default=` or `default_factory=`".into(), call.range().start());
                        };
                        match (keyword.arg.as_ref().map(|arg| arg.as_str()), &keyword.value) {
                            (Some("default"), value) => FieldDefault::Value(value),
                            (Some("default_factory"), PyExpr::Name(factory))
                                if matches!(factory.id.as_str(), "list" | "dict" | "set" | "tuple") =>
                            {
                                FieldDefault::Factory(match factory.id.as_str() {
                                    "list" => "list",
                                    "dict" => "dict",
                                    "set" => "set",
                                    _ => "tuple",
                                })
                            }
                            _ => {
                                return fail(
                                    "`field()` takes `default=` or `default_factory=` with `list`, `dict`, `set` or `tuple`".into(),
                                    keyword.range().start(),
                                );
                            }
                        }
                    }
                    // Python refuses these too: one list would be shared by every instance.
                    Some(value @ (PyExpr::List(_) | PyExpr::Dict(_) | PyExpr::Set(_) | PyExpr::ListComp(_))) => {
                        return fail(
                            format!("field `{name}` has a mutable default: use `field(default_factory=list)` (or `dict`, `set`), as Python requires"),
                            value.range().start(),
                        );
                    }
                    Some(value) => FieldDefault::Value(value),
                };
                if matches!(default, FieldDefault::None) && fields.iter().any(|field: &Field| !matches!(field.default, FieldDefault::None)) {
                    return fail(format!("field `{name}` without a default follows one with a default, which Python does not allow"), at);
                }
                fields.push(Field { name, annotation: &assign.annotation, default });
            }
            Stmt::FunctionDef(_) => {
                return fail("cannot have methods yet: write a helper function that takes the record, `def label(todo): ...`".into(), at);
            }
            _ => return fail("holds only fields with type annotations: `text: str`, `done: bool = False`".into(), at),
        }
    }
    Ok(Top::Record { class, fields })
}

/// The `@js(...)` call among a function's decorators, if it has one.
fn js_decorator(decorators: &[ast::Decorator]) -> Option<&ast::ExprCall> {
    decorators.iter().find_map(|decorator| match &decorator.expression {
        PyExpr::Call(call) if matches!(call.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "js") => Some(call),
        _ => None,
    })
}

/// `@js("./chart.js")` or `@js(url, name="drawChart")` over a function
/// whose body is only a docstring or `...`: the JavaScript does the work.
fn js_function(func: &ast::StmtFunctionDef) -> Result<Top<'_>, CompileError> {
    let call = js_decorator(&func.decorator_list).expect("caller checked");
    let at = call.range().start();
    let bad = |problem| Err(CompileError::new(ErrorKind::JsDecorator { problem }, at));
    if func.decorator_list.len() > 1 {
        return bad("must be the function's only decorator");
    }
    let [PyExpr::StringLiteral(module)] = call.arguments.args.as_ref() else {
        return bad("takes the JavaScript file or URL as one string: `@js(\"./chart.js\")`");
    };
    let module = module.value.to_str().to_string();
    let mut export = func.name.to_string();
    for keyword in &call.arguments.keywords {
        match (keyword.arg.as_ref().map(|arg| arg.as_str()), &keyword.value) {
            (Some("name"), PyExpr::StringLiteral(name)) => export = name.value.to_str().to_string(),
            _ => return bad("takes one keyword, `name=\"...\"`: the function's name in JavaScript"),
        }
    }
    let local = module.starts_with("./") || module.starts_with("../");
    let url = module.starts_with("https://") || module.starts_with("http://");
    if !local && !url {
        return Err(CompileError::new(ErrorKind::JsPackage { module }, at));
    }
    if local && !(module.ends_with(".js") || module.ends_with(".mjs")) {
        return Err(CompileError::new(
            ErrorKind::JsFile { module, problem: "is not a JavaScript file: name a `.js` or `.mjs` file".into() },
            at,
        ));
    }
    // The body is JavaScript's: Python sees only a docstring and `...`.
    let stub = func.body.iter().all(|stmt| match stmt {
        Stmt::Pass(_) => true,
        Stmt::Expr(expr) => matches!(expr.value.as_ref(), PyExpr::StringLiteral(_) | PyExpr::EllipsisLiteral(_)),
        _ => false,
    });
    if !stub {
        return Err(CompileError::new(
            ErrorKind::JsDecorator { problem: "functions are written in JavaScript: their body is only a docstring and `...`" },
            func.body[0].range().start(),
        ));
    }
    Ok(Top::Js { func, module, export })
}

/// A helper's parameters. Defaults are worked out where the `def` is.
pub(super) fn helper_params(func: &ast::StmtFunctionDef, analyser: &Analyser) -> Result<Vec<Param>, CompileError> {
    let parameters = &func.parameters;
    let by_position = parameters.posonlyargs.iter().map(|param| (param, false, Collects::ByPosition));
    let declared = parameters.args.iter().map(|param| (param, false, Collects::One));
    let keyword_only = parameters.kwonlyargs.iter().map(|param| (param, true, Collects::One));
    let mut params = by_position
        .chain(declared)
        .chain(keyword_only)
        .map(|(param, keyword_only, collects)| {
            let default = param.default.as_deref().map(|value| analyser.expr(value)).transpose()?;
            Ok(Param {
                name: param.parameter.name.to_string(),
                role: PropRole::Value,
                kind: Kind::Unknown,
                arity: None,
                hint: None,
                default,
                keyword_only,
                collects,
            })
        })
        .collect::<Result<Vec<_>, CompileError>>()?;
    // `*args`, a tuple, after the positional parameters; `**kwargs`, a
    // dict, last. Each is new and empty when nothing is left for it.
    let collector = |param: &ast::Parameter, collects: Collects| {
        let (kind, empty) = match collects {
            Collects::Positional => (Kind::Tuple, Expr::Call { function: "tuple".into(), args: vec![Expr::List(Vec::new())] }),
            _ => (Kind::Dict, Expr::Dict(Vec::new())),
        };
        Param {
            name: param.name.to_string(),
            role: PropRole::Value,
            kind,
            arity: None,
            hint: None,
            default: Some(empty),
            keyword_only: true,
            collects,
        }
    };
    if let Some(param) = &parameters.vararg {
        params.insert(parameters.posonlyargs.len() + parameters.args.len(), collector(param, Collects::Positional));
    }
    if let Some(param) = &parameters.kwarg {
        params.push(collector(param, Collects::Keywords));
    }
    Ok(params)
}

pub(super) fn has_component_decorator(decorators: &[ast::Decorator]) -> bool {
    decorators.iter().any(|decorator| {
        matches!(
            &decorator.expression,
            PyExpr::Name(name) if name.id.as_str() == "component"
        )
    })
}
