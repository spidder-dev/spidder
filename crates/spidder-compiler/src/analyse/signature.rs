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
    /// A class: what it is, for calls, attributes and subclasses.
    pub(super) class: Option<std::sync::Arc<super::classes::ClassInfo>>,
}

/// What a top-level name in a file is.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Defines {
    Component,
    /// A plain `def`: its parameters are the signature's params. The first
    /// `true` when every value it returns is surely a float; the second when
    /// it reads `theme()`, itself or through another such function, so a
    /// view that shows what it returns follows the theme.
    Function(bool, bool),
    /// `NAME = value`, of this kind; `true` when the value is surely a float.
    Constant(Kind, bool),
    /// `cart` of `cart, set_cart = state([])` at the top of a file: a live
    /// value every component shares, of this kind.
    SharedValue(Kind),
    /// `set_cart`, which sets it.
    SharedSetter,
    /// A JavaScript function declared with `@js`, returning this kind
    /// (from its `->` annotation), and whether it has one: without it, what
    /// JavaScript returns is nothing Python can use.
    Js(Kind, bool),
    /// A `@dataclass`: its fields are the signature's params.
    Record,
    /// Any other class: a plain class, whose `__init__`'s parameters are the
    /// signature's params, an Enum, a TypedDict or an error.
    Class,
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
    unique_params(parameters)?;
    let unsupported = |found, at: TextSize| {
        Err(CompileError::new(ErrorKind::UnsupportedParam { found }, at))
    };
    if let Some(param) = parameters.posonlyargs.first() {
        return unsupported("positional-only parameters (`/`)", param.range().start());
    }
    if let Some(param) = &parameters.kwarg {
        return unsupported("`**kwargs`", param.range().start());
    }

    let mut params = Vec::new();
    for param in &parameters.args {
        params.push(read_param(param, false, source)?);
    }
    // `*children`: the extra positional arguments, after the declared ones.
    if let Some(param) = &parameters.vararg {
        params.push(read_rest(param, source)?);
    }
    for param in &parameters.kwonlyargs {
        params.push(read_param(param, true, source)?);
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

    Ok(Signature { name, params, returns, single: false, defines: Defines::Component, class: None })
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

/// Read a component's `*name` parameter: it takes the call's extra
/// positional arguments, as in Python, and holds elements like `children`,
/// so `Card("Title", p("a"), p("b"))` places both paragraphs. Nothing passed
/// by position is the same as `children=None`: nothing is placed.
fn read_rest(param: &ast::Parameter, source: &str) -> Result<Param, CompileError> {
    let name = param.name.to_string();
    if name == "key" {
        return Err(CompileError::new(
            ErrorKind::UnsupportedParam {
                found: "a parameter named `key` (it is reserved for list rows)",
            },
            param.range().start(),
        ));
    }
    let hint = param.annotation.as_deref().map(|annotation| source[annotation.range()].to_string());
    Ok(Param {
        name,
        role: PropRole::Children,
        kind: Kind::Unknown,
        arity: None,
        hint,
        default: Some(Expr::None),
        // No argument fills it by name; only the extra positional ones do.
        keyword_only: true,
        collects: Collects::Positional,
    })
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
    Shared { name: String, setter: String, call: &'s ast::ExprCall, saves: bool, at: TextSize },
    /// `@js("./chart.js") def draw_chart(el, points): ...`.
    Js { func: &'s ast::StmtFunctionDef, module: String, export: String },
    /// A class: `@dataclass class Todo: ...`, `class Stack: ...`.
    Class(super::classes::ClassTop<'s>),
    /// `Point = namedtuple("Point", "x y")`: a class too.
    NamedTuple { name: String, call: &'s ast::ExprCall, at: TextSize },
    /// `Order = TypedDict("Order", {"unit-price": int})`: a TypedDict, whose
    /// keys can be any strs.
    TypedDict { name: String, call: &'s ast::ExprCall, at: TextSize },
    /// `def test_...():` in a test file.
    Test(&'s ast::StmtFunctionDef),
}

/// What a dataclass field holds when a call leaves it out.
pub(super) enum FieldDefault<'s> {
    /// `done: bool = False`, or `field(default=False)`.
    Value(&'s PyExpr),
    /// `field(default_factory=list)`: a new `list`, `dict`, `set` or `tuple` each time.
    Factory(&'static str),
}

impl Top<'_> {
    pub(super) fn name(&self) -> &str {
        match self {
            Top::Constant { name, .. } | Top::Shared { name, .. } | Top::NamedTuple { name, .. } | Top::TypedDict { name, .. } => name,
            Top::Function(func) | Top::Js { func, .. } | Top::Test(func) => func.name.as_str(),
            Top::Class(top) => top.class.name.as_str(),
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
            Top::Constant { at, .. } | Top::Shared { at, .. } | Top::NamedTuple { at, .. } | Top::TypedDict { at, .. } => *at,
            Top::Function(func) | Top::Js { func, .. } | Top::Test(func) => func.name.range().start(),
            Top::Class(top) => top.class.name.range().start(),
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
        // `@dataclass class Todo: ...`, `class Stack: ...`, `class Color(Enum): ...`.
        Stmt::ClassDef(class) if !has_component_decorator(&class.decorator_list) => {
            super::classes::parse(class).map(|top| Some(Top::Class(top)))
        }
        // `cart, set_cart = state([])`: state every component shares.
        // `saved_state("cart", [])` too, which the browser keeps.
        Stmt::Assign(assign) if is_state_call(&assign.value) || call_to(&assign.value, "saved_state").is_some() => {
            let at = assign.range().start();
            let saves = !is_state_call(&assign.value);
            let binding = || CompileError::new(if saves { ErrorKind::SavedStateBinding } else { ErrorKind::StateBinding }, at);
            let [PyExpr::Tuple(target)] = assign.targets.as_slice() else { return Err(binding()) };
            let [PyExpr::Name(value), PyExpr::Name(setter)] = target.elts.as_slice() else { return Err(binding()) };
            let PyExpr::Call(call) = assign.value.as_ref() else { return Err(binding()) };
            Ok(Some(Top::Shared { name: value.id.to_string(), setter: setter.id.to_string(), call, saves, at }))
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
            if let PyExpr::Call(call) = assign.value.as_ref() {
                let callee = match call.func.as_ref() {
                    PyExpr::Name(callee) => callee.id.as_str(),
                    PyExpr::Attribute(attribute) => attribute.attr.as_str(),
                    _ => "",
                };
                let at = target.range().start();
                match callee {
                    "namedtuple" => return Ok(Some(Top::NamedTuple { name, call, at })),
                    "TypedDict" => return Ok(Some(Top::TypedDict { name, call, at })),
                    _ => {}
                }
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
        // A docstring, `...`, and the blocks plain Python runs and the
        // browser has no use for: `if __name__ == "__main__":` and
        // `if TYPE_CHECKING:`.
        Stmt::Expr(expr) if matches!(expr.value.as_ref(), PyExpr::StringLiteral(_) | PyExpr::EllipsisLiteral(_)) => Ok(None),
        Stmt::If(block) if python_only(&block.test) => Ok(None),
        // Anything else would do something when the file runs, which a
        // compiled file never does, so dropping it would quietly change
        // what the app does.
        Stmt::Expr(_) | Stmt::AugAssign(_) | Stmt::For(_) | Stmt::While(_) | Stmt::If(_) | Stmt::Delete(_) | Stmt::Try(_)
        | Stmt::With(_) | Stmt::Match(_) | Stmt::Raise(_) | Stmt::Assert(_) => {
            let (found, fix) = top_statement(stmt);
            Err(CompileError::new(ErrorKind::TopLevelStatement { found, fix }, stmt.range().start()))
        }
        _ => Ok(None),
    }
}

/// `__name__ == "__main__"` or `TYPE_CHECKING`: a test only plain Python passes.
fn python_only(test: &PyExpr) -> bool {
    let named = |expr: &PyExpr, name: &str| match expr {
        PyExpr::Name(found) => found.id.as_str() == name,
        PyExpr::Attribute(attribute) => attribute.attr.as_str() == name,
        _ => false,
    };
    match test {
        PyExpr::Compare(compare) => {
            compare.operands.iter().any(|side| named(side, "__name__"))
        }
        other => named(other, "TYPE_CHECKING"),
    }
}

/// What a top-level statement that is never run is, and what to write instead.
fn top_statement(stmt: &Stmt) -> (String, String) {
    let finished = "Write the value it should end up with where the name is made";
    match stmt {
        Stmt::Expr(expr) => match expr.value.as_ref() {
            PyExpr::Call(call) => match call.func.as_ref() {
                PyExpr::Attribute(attribute) if matches!(attribute.value.as_ref(), PyExpr::Name(_)) => {
                    let PyExpr::Name(name) = attribute.value.as_ref() else { unreachable!("matched") };
                    let (name, method) = (name.id.as_str(), attribute.attr.as_str());
                    let fix = match method {
                        "sort" => format!("Sort it where it is made: `{name} = sorted([...])`"),
                        "reverse" => format!("Reverse it where it is made: `{name} = list(reversed([...]))`"),
                        _ => format!("{finished}: `{name} = [...]`"),
                    };
                    (format!("`{name}.{method}()`"), fix)
                }
                _ => ("A call on a line of its own".into(), "Call it where its value is used, or set a name to what it gives".into()),
            },
            _ => ("An expression on a line of its own".into(), "Set a name to it, or remove it".into()),
        },
        Stmt::AugAssign(aug) => {
            let name = match aug.target.as_ref() {
                PyExpr::Name(name) => name.id.to_string(),
                _ => "NAME".into(),
            };
            (format!("`{name} {}= ...`", aug.op.as_str()), format!("{finished}: `{name} = ...`"))
        }
        Stmt::For(_) | Stmt::While(_) => (
            format!("A `{}` loop", if matches!(stmt, Stmt::For(_)) { "for" } else { "while" }),
            "Build the value with a comprehension, `NAME = [... for ... in ...]`, or in a function".into(),
        ),
        Stmt::If(_) => ("An `if`".into(), "Choose the value in one expression: `NAME = a if test else b`".into()),
        Stmt::Delete(_) => ("`del`".into(), format!("{finished}, without what `del` removes")),
        Stmt::Try(_) => ("A `try`".into(), "Do the work in a function, and call it where its value is used".into()),
        Stmt::With(_) => ("A `with`".into(), "Do the work in a function, and call it where its value is used".into()),
        Stmt::Match(_) => ("A `match`".into(), "Do the work in a function, and call it where its value is used".into()),
        Stmt::Raise(_) => ("`raise`".into(), "Raise it in the function where the problem is found".into()),
        _ => ("`assert`".into(), "Check it in a test instead (`spidder test`)".into()),
    }
}

/// A dataclass field's default, from what follows its annotation:
/// `done: bool = False`, `field(default=0)` or `field(default_factory=list)`.
pub(super) fn field_default<'s>(name: &str, value: Option<&'s PyExpr>) -> Result<Option<FieldDefault<'s>>, CompileError> {
    let fail = |problem: String, at: TextSize| Err(CompileError::new(ErrorKind::RecordClass { problem }, at));
    Ok(Some(match value {
        None => return Ok(None),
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
    }))
}

/// The `@js(...)` call among a function's decorators, if it has one.
fn js_decorator(decorators: &[ast::Decorator]) -> Option<&ast::ExprCall> {
    decorators.iter().find_map(|decorator| match &decorator.expression {
        PyExpr::Call(call) if matches!(call.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "js") => Some(call),
        _ => None,
    })
}

/// Objects every page has, which `@js` might be given in place of a module.
const BROWSER_OBJECTS: &[&str] = &[
    "window", "document", "navigator", "localStorage", "sessionStorage", "location", "history",
    "console", "screen", "crypto", "performance", "indexedDB", "Notification", "Intl", "Math",
    "JSON", "Date",
];

/// What to write for `@js(module, name=export)` when `module` is one of the
/// browser's objects: a file of its own with a function that calls it, and
/// the `@js` that names that file.
fn browser_object_fix(module: &str, export: &str, func: &ast::StmtFunctionDef) -> String {
    let file = if module.ends_with("Storage") {
        "storage.js"
    } else if module.contains("clipboard") {
        "clipboard.js"
    } else {
        "browser.js"
    };
    let params = func.parameters.posonlyargs.iter().chain(&func.parameters.args).chain(&func.parameters.kwonlyargs);
    let params = params.map(|param| param.parameter.name.to_string()).collect::<Vec<_>>().join(", ");
    format!(
        "write the function in a file beside this one, {file}, as \
         `export function {export}({params}) {{ return {module}.{export}({params}); }}`, \
         and name that file: `@js(\"./{file}\", name=\"{export}\")`"
    )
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
    if module.starts_with("data:") {
        return bad("takes a JavaScript file beside this one, `@js(\"./hello.js\")`, or an `https://` URL, not a `data:` URL: put the code in a file");
    }
    // `@js("localStorage", name="getItem")`: an object every page has.
    if !local && !url && BROWSER_OBJECTS.contains(&module.split('.').next().unwrap_or_default()) {
        let fix = browser_object_fix(&module, &export, func);
        return Err(CompileError::new(ErrorKind::JsBrowserObject { module, fix }, at));
    }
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

/// Reject a `def` that names a parameter twice, as Python does ("duplicate
/// argument in function definition"). `*children, children=None` is the
/// likely slip, for a component that takes content both ways.
pub(super) fn unique_params(parameters: &ast::Parameters) -> Result<(), CompileError> {
    let named = parameters.posonlyargs.iter().chain(&parameters.args).chain(&parameters.kwonlyargs);
    let all = named
        .map(|param| &param.parameter)
        .chain(parameters.vararg.as_deref())
        .chain(parameters.kwarg.as_deref());
    let mut seen: Vec<&ast::Parameter> = Vec::new();
    for param in all {
        if let Some(first) = seen.iter().find(|earlier| earlier.name.as_str() == param.name.as_str()) {
            let star = parameters.vararg.as_deref();
            let both_ways = star.is_some_and(|star| star.name.as_str() == param.name.as_str());
            // Point at whichever comes later in the source.
            let at = first.range().start().max(param.range().start());
            return Err(CompileError::new(
                ErrorKind::DuplicateParam {
                    name: param.name.to_string(),
                    hint: if both_ways {
                        ". To take content by position and by `children=`, give the `*` \
                         parameter another name: `*items, children=None`"
                    } else {
                        ""
                    },
                },
                at,
            ));
        }
        seen.push(param);
    }
    Ok(())
}

/// A helper's parameters. Defaults are worked out where the `def` is.
pub(super) fn helper_params(func: &ast::StmtFunctionDef, analyser: &Analyser) -> Result<Vec<Param>, CompileError> {
    let parameters = &func.parameters;
    unique_params(parameters)?;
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

/// Whether a call to `function` reads `theme()` or `theme_choice()`: it
/// is a helper that does.
pub(super) fn reads_theme(function: &Signature) -> bool {
    matches!(function.defines, Defines::Function(_, true))
}

/// The helpers of a file that read `theme()` or `theme_choice()`, outside a
/// lambda, which runs later: themselves, or by calling a helper that does,
/// of this file or imported (`themed`).
pub(super) fn theme_helpers(tops: &[Top], themed: &[String]) -> Vec<String> {
    use ruff_python_ast::visitor::{self, Visitor};
    #[derive(Default)]
    struct Reads {
        theme: bool,
        calls: Vec<String>,
    }
    impl<'a> Visitor<'a> for Reads {
        fn visit_expr(&mut self, expr: &'a PyExpr) {
            match expr {
                PyExpr::Lambda(_) => {}
                PyExpr::Call(call) => {
                    if let PyExpr::Name(name) = call.func.as_ref() {
                        self.calls.push(name.id.to_string());
                    }
                    visitor::walk_expr(self, expr);
                }
                _ => visitor::walk_expr(self, expr),
            }
        }
    }
    // A file that defines its own `theme` does not call spidder's.
    let spidders = |function: &str| !tops.iter().any(|top| top.names().contains(&function));
    let reads_one = |calls: &[String]| {
        ["theme", "theme_choice"].iter().any(|function| calls.iter().any(|call| call == function) && spidders(function))
    };
    let helpers: Vec<(&str, Reads)> = tops
        .iter()
        .filter_map(|top| match top {
            Top::Function(func) => {
                let mut reads = Reads::default();
                reads.visit_body(&func.body);
                reads.theme = reads_one(&reads.calls);
                Some((func.name.as_str(), reads))
            }
            _ => None,
        })
        .collect();
    let mut found: Vec<String> = themed.to_vec();
    loop {
        let more: Vec<String> = helpers
            .iter()
            .filter(|(name, reads)| {
                !found.iter().any(|known| known == name)
                    && (reads.theme || reads.calls.iter().any(|call| found.contains(call)))
            })
            .map(|(name, _)| name.to_string())
            .collect();
        if more.is_empty() {
            break;
        }
        found.extend(more);
    }
    found.retain(|name| helpers.iter().any(|(helper, _)| helper == name));
    found
}
