//! Stage 2 — component analysis.
//!
//! Walks the Python AST and produces a `ComponentIR`: which values are
//! reactive, which DOM node each one feeds, and which handlers write back. The
//! compile-time dependency discovery done here is what lets the runtime skip
//! both a virtual tree and dependency arrays.
//!
//! The analyser also decides where Python and JavaScript semantics differ —
//! truthiness, equality, the meaning of `+` — using a small kind inference:
//! a signal's kind comes from its initial value, so `state([])` holds a list,
//! and a prop's kind comes from its type hint, so `items: list` holds one too.
//!
//! A file may hold several components. Their signatures are collected first,
//! so a component can use one defined further down, as Python allows, and
//! every call is checked against the signature it calls.

use ruff_python_ast::{self as ast, Expr as PyExpr, Stmt};
use ruff_text_size::{Ranged, TextSize};

use crate::error::{CompileError, ErrorKind};
use crate::ir::{
    Action, Arg, ArithOp, Definition, Builtin, Callback, CompareOp, ComponentIR, DictEntry, Expr, Fetch, Handler, Index,
    Lifecycle, LifecycleKind, LogicalOp, ModuleIR, ModuleImport, Node, Origin, Prop, PropRole,
    RequestOptions, Send, Signal,
};

/// HTML elements supported in V1.
const ELEMENTS: &[&str] = &[
    "div", "span", "p", "h1", "h2", "h3", "h4", "h5", "h6", "button", "input", "textarea", "label",
    "a", "ul", "ol", "li", "section", "header", "footer", "nav", "main", "form", "img", "table",
    "thead", "tbody", "tr", "td", "th", "select", "option", "fieldset", "legend", "strong", "em",
    "small", "code", "pre", "hr", "article", "aside", "dialog", "kbd", "svg", "path", "circle",
];

/// Events whose handler can take a parameter, and what it receives.
const VALUE_EVENTS: &[&str] = &["input", "change", "keydown", "keyup"];

/// Elements that have a value someone types or picks.
const FORM_CONTROLS: &[&str] = &["input", "textarea", "select"];

/// Attribute names that are not children, classes or handlers.
const PASSTHROUGH_ATTRS: &[&str] = &[
    "placeholder", "type", "value", "href", "src", "alt", "id", "name", "disabled", "checked",
    "rows", "cols", "target", "rel", "for_", "aria_label", "min", "max", "step", "required",
    "selected", "title", "role", "maxlength", "autocomplete", "autofocus", "tabindex", "colspan",
    "rowspan", "scope", "style", "width", "height",
    // SVG, for icons: `svg(view_box="0 0 24 24", children=[path(d="M5 12h14")])`.
    "view_box", "d", "fill", "stroke", "stroke_width", "stroke_linecap", "stroke_linejoin", "cx",
    "cy", "r",
];

/// Builtins callable from a view.
const BUILTINS: &[&str] = &["len", "list", "reversed", "sorted"];

/// Python builtins we do not support yet. Named so a call to one is reported
/// as an unsupported function, not as an unknown HTML element.
const OTHER_PYTHON_BUILTINS: &[&str] = &[
    "dict", "filter", "format", "isinstance", "map", "print", "repr", "set", "tuple", "type",
];

/// More builtins: (Python name, runtime function, fewest and most
/// arguments). Each behaves as CPython's does.
const FUNCTIONS: &[(&str, &str, usize, usize)] = &[
    ("range", "pyRange", 1, 3),
    ("enumerate", "pyEnumerate", 1, 2),
    ("zip", "pyZip", 1, 5),
    ("min", "pyMin", 1, 99),
    ("max", "pyMax", 1, 99),
    ("sum", "pySum", 1, 2),
    ("abs", "pyAbs", 1, 1),
    ("round", "pyRound", 1, 2),
    ("str", "str", 0, 1),
    ("int", "pyInt", 0, 1),
    ("float", "pyFloat", 0, 1),
    ("bool", "truthy", 0, 1),
    ("any", "pyAny", 1, 1),
    ("all", "pyAll", 1, 1),
    // Not a Python builtin: imported from spidder, for `className=` props.
    ("merge_classes", "mergeClasses", 1, 2),
];

/// String and dict methods: (Python name, runtime function, fewest and most
/// arguments besides the value itself). The runtime function checks the
/// value's type, as Python would.
const METHODS: &[(&str, &str, usize, usize)] = &[
    ("upper", "pyUpper", 0, 0),
    ("lower", "pyLower", 0, 0),
    ("strip", "pyStrip", 0, 1),
    ("lstrip", "pyLstrip", 0, 1),
    ("rstrip", "pyRstrip", 0, 1),
    ("capitalize", "pyCapitalize", 0, 0),
    ("title", "pyTitle", 0, 0),
    ("split", "pySplit", 0, 2),
    ("join", "pyJoin", 1, 1),
    ("replace", "pyReplace", 2, 3),
    ("startswith", "pyStartswith", 1, 1),
    ("endswith", "pyEndswith", 1, 1),
    ("find", "pyFind", 1, 1),
    ("zfill", "pyZfill", 1, 1),
    ("isdigit", "pyIsdigit", 0, 0),
    ("get", "pyGet", 1, 2),
    ("keys", "pyKeys", 0, 0),
    ("values", "pyValues", 0, 0),
    ("items", "pyItems", 0, 0),
];

/// What a runtime function returns, for kind inference.
fn call_kind(function: &str) -> Kind {
    match function {
        "pyRange" | "pyEnumerate" | "pyZip" | "pySplit" | "pyKeys" | "pyValues" | "pyItems" => {
            Kind::List
        }
        "pyMin" | "pyMax" | "pyGet" => Kind::Unknown,
        "sorted" => Kind::List,
        _ => Kind::Scalar,
    }
}

/// Whether a call is to a Python builtin we compile, old or new.
fn is_python_function(call: &ast::ExprCall) -> bool {
    builtin_name(call).is_some()
        || matches!(call.func.as_ref(), PyExpr::Name(name)
            if FUNCTIONS.iter().any(|(python, ..)| *python == name.id.as_str()))
}

/// Methods that change a list, dict or set in place.
const MUTATORS: &[&str] = &[
    "append", "extend", "insert", "remove", "pop", "clear", "sort", "reverse", "update",
    "setdefault", "popitem", "add", "discard",
];

/// Parse `source` and analyse every `@component` function it contains.
///
/// For a single file. A file that uses components from another file needs
/// their signatures: see `analyse_module`, and `project` for loading files.
pub fn analyse(source: &str) -> Result<ModuleIR, CompileError> {
    let ir = analyse_module(source, &[])?.ir;
    if ir.components.is_empty() {
        return Err(CompileError::new(ErrorKind::NoComponent, TextSize::new(0)));
    }
    Ok(ir)
}

/// A `from module import name, other as alias` line.
#[derive(Debug, Clone)]
pub struct ImportLine {
    /// The module as written, with one leading dot per relative level:
    /// `ui`, `components.ui`, `.ui`, `..shared`.
    pub module: String,
    pub names: Vec<ImportedName>,
}

/// One name on an import line.
#[derive(Debug, Clone)]
pub struct ImportedName {
    /// The name in the other module.
    pub name: String,
    /// The name in this one: the same, or the `as` alias.
    pub local: String,
    /// Byte offset of the name, for errors.
    pub at: u32,
}

/// Every top-level `from ... import ...` line in `source`.
pub fn import_lines(source: &str) -> Result<Vec<ImportLine>, CompileError> {
    let parsed = ruff_python_parser::parse_module(source).map_err(|err| {
        CompileError::new(ErrorKind::Syntax(err.error.to_string()), err.location.start())
    })?;
    let mut lines = Vec::new();
    for stmt in parsed.suite() {
        let Stmt::ImportFrom(import) = stmt else { continue };
        let mut module = ".".repeat(import.level as usize);
        if let Some(name) = &import.module {
            module.push_str(name.as_str());
        }
        let names = import
            .names
            .iter()
            .map(|alias| ImportedName {
                name: alias.name.to_string(),
                local: alias.asname.as_ref().unwrap_or(&alias.name).to_string(),
                at: alias.range().start().to_u32(),
            })
            .collect();
        lines.push(ImportLine { module, names });
    }
    Ok(lines)
}

/// A component defined in another file, as this file imports it.
#[derive(Clone)]
pub struct Imported {
    /// The module it comes from, as written in the import line.
    pub module: String,
    /// Its name there.
    pub name: String,
    /// Its name here.
    pub local: String,
    pub signature: Signature,
}

/// One analysed file: its IR, and the signatures other files need to call
/// its components.
pub struct Analysis {
    pub ir: ModuleIR,
    pub signatures: Vec<Signature>,
}

/// Analyse `source`, which may call the `imported` components.
pub fn analyse_module(source: &str, imported: &[Imported]) -> Result<Analysis, CompileError> {
    let parsed = ruff_python_parser::parse_module(source).map_err(|err| {
        CompileError::new(ErrorKind::Syntax(err.error.to_string()), err.location.start())
    })?;

    let suite = parsed.into_suite();
    let mut functions = Vec::new();
    let mut tops: Vec<Top> = Vec::new();
    for stmt in &suite {
        if let Some(func) = component_function(stmt)? {
            functions.push(func);
        } else if let Some(top) = top_definition(stmt)? {
            tops.push(top);
        }
    }
    if functions.is_empty() && tops.is_empty() {
        return Err(CompileError::new(ErrorKind::NoComponent, TextSize::new(0)));
    }

    // Imported components come first, under the names this file uses.
    let mut signatures: Vec<Signature> = Vec::new();
    for import in imported {
        if let Some(taken) = reserved(&import.local) {
            let at = import_offset(source, &import.local);
            return Err(CompileError::new(
                ErrorKind::ReservedComponentName { name: import.local.clone(), taken },
                at,
            ));
        }
        let mut signature = import.signature.clone();
        signature.name = import.local.clone();
        signatures.push(signature);
    }
    let imported_count = signatures.len();

    // Pass 1: every signature, so calls can be checked in any order.
    for func in &functions {
        let signature = signature(func, source)?;
        if signatures.iter().any(|existing| existing.name == signature.name) {
            return Err(CompileError::new(
                ErrorKind::DuplicateComponent { name: signature.name },
                func.range().start(),
            ));
        }
        signatures.push(signature);
    }
    // Whether each local component renders one element. Imported ones were
    // worked out in their own file, where their own calls make sense.
    for index in imported_count..signatures.len() {
        signatures[index].single = renders_one_element(&signatures, index, &mut Vec::new());
    }

    // Constants and helper signatures, top to bottom: as in Python, a
    // constant or a default can only use what is defined above it.
    let later: Vec<String> = tops.iter().map(|top| top.name().to_string()).collect();
    let mut constants: Vec<Option<Expr>> = Vec::new();
    for (index, top) in tops.iter().enumerate() {
        let name = top.name().to_string();
        if let Some(taken) = reserved(&name) {
            return Err(CompileError::new(ErrorKind::ReservedName { name, taken }, top.at()));
        }
        if signatures.iter().any(|existing| existing.name == name) {
            return Err(CompileError::new(ErrorKind::DuplicateComponent { name }, top.at()));
        }
        let above = |err: CompileError| match &err.kind {
            ErrorKind::UnknownName { name } if later[index..].contains(name) => CompileError::new(
                ErrorKind::UsedBeforeDefined { name: name.clone() },
                err.offset,
            ),
            _ => err,
        };
        let analyser = Analyser::new(&signatures);
        let signature = match top {
            Top::Constant { value, .. } => {
                let value = analyser.expr(value).map_err(above)?;
                let kind = analyser.kind(&value);
                constants.push(Some(value));
                Signature {
                    name,
                    params: Vec::new(),
                    returns: None,
                    single: false,
                    defines: Defines::Constant(kind),
                }
            }
            Top::Function(func) => {
                constants.push(None);
                let params = helper_params(func, &analyser).map_err(above)?;
                Signature { name, params, returns: None, single: false, defines: Defines::Function }
            }
        };
        signatures.push(signature);
    }

    // Names imported from a file that was not given to us: calling one as a
    // component is an error that says where it should come from.
    let unresolved: Vec<(String, String)> = import_lines(source)?
        .into_iter()
        .filter(|line| line.module != "spidder")
        .flat_map(|line| {
            line.names.into_iter().map(move |name| (name.local, line.module.clone()))
        })
        .filter(|(local, _)| !imported.iter().any(|import| &import.local == local))
        .collect();

    // Pass 2: every body.
    let local = &signatures[imported_count..imported_count + functions.len()];
    let components = functions
        .iter()
        .zip(local)
        .map(|(func, signature)| {
            let mut analyser = Analyser::new(&signatures);
            analyser.unresolved = &unresolved;
            analyser.component(func, signature)
        })
        .collect::<Result<_, _>>()?;
    let helpers = &signatures[imported_count + functions.len()..];
    let mut definitions = Vec::new();
    for ((top, constant), signature) in tops.iter().zip(constants).zip(helpers) {
        definitions.push(match (top, constant) {
            (Top::Constant { .. }, Some(value)) => {
                Definition::Constant { name: signature.name.clone(), value }
            }
            (Top::Function(func), _) => {
                let mut analyser = Analyser::new(&signatures);
                analyser.unresolved = &unresolved;
                analyser.helper(func, signature)?
            }
            _ => unreachable!("a constant always has its value"),
        });
    }

    // One import per module, for the code generator.
    let mut imports: Vec<ModuleImport> = Vec::new();
    for import in imported {
        let pair = (import.name.clone(), import.local.clone());
        match imports.iter_mut().find(|existing| existing.module == import.module) {
            Some(existing) => existing.names.push(pair),
            None => imports.push(ModuleImport { module: import.module.clone(), names: vec![pair] }),
        }
    }

    let own = signatures.split_off(imported_count);
    Ok(Analysis { ir: ModuleIR { imports, definitions, components }, signatures: own })
}

/// Where `local` is named in an import line, for errors.
fn import_offset(source: &str, local: &str) -> TextSize {
    import_lines(source)
        .ok()
        .and_then(|lines| {
            lines.into_iter().flat_map(|line| line.names).find(|name| name.local == local)
        })
        .map_or(TextSize::new(0), |name| TextSize::new(name.at))
}

/// Whether the component at `index` renders exactly one element, so it can be
/// a list row. Follows components that return another component.
fn renders_one_element(signatures: &[Signature], index: usize, visited: &mut Vec<usize>) -> bool {
    if visited.contains(&index) {
        return false;
    }
    visited.push(index);
    let signature = &signatures[index];
    match signature.returns.as_deref() {
        // An imported component: already decided in its own file. A local
        // component that does not return a call is not one element either.
        None => signature.single,
        Some(callee) if ELEMENTS.contains(&callee) => true,
        Some(callee) => signatures
            .iter()
            .position(|other| other.name == callee)
            .is_some_and(|next| renders_one_element(signatures, next, visited)),
    }
}

/// What a caller needs to know about a component, before its body is read.
#[derive(Clone)]
pub struct Signature {
    name: String,
    params: Vec<Param>,
    /// The function the component's `return` calls, if it returns a call.
    /// `None` for an imported component, whose calls belong to its own file.
    returns: Option<String>,
    /// Whether it renders exactly one element, so it can be a list row.
    single: bool,
    /// A component, a helper function, or a constant.
    defines: Defines,
}

/// What a top-level name in a file is.
#[derive(Clone, Copy, PartialEq)]
enum Defines {
    Component,
    /// A plain `def`: its parameters are the signature's params.
    Function,
    /// `NAME = value`, of this kind.
    Constant(Kind),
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

/// One parameter of a component.
#[derive(Clone)]
struct Param {
    name: String,
    role: PropRole,
    /// From the type hint, else from the default.
    kind: Kind,
    /// The number of arguments a callback takes, from `Callable[[A, B], R]`.
    arity: Option<usize>,
    /// The type hint as written, for diagnostics.
    hint: Option<String>,
    default: Option<Expr>,
    /// Declared after `*`, so it can only be passed by keyword.
    keyword_only: bool,
}

impl Signature {
    fn param(&self, name: &str) -> Option<&Param> {
        self.params.iter().find(|param| param.name == name)
    }

    fn props(&self) -> Vec<Prop> {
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

/// Read a component's name and parameters.
fn signature(func: &ast::StmtFunctionDef, source: &str) -> Result<Signature, CompileError> {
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
fn reserved(name: &str) -> Option<&'static str> {
    if ELEMENTS.contains(&name) {
        Some("an HTML element")
    } else if BUILTINS.contains(&name) || OTHER_PYTHON_BUILTINS.contains(&name) {
        Some("a Python builtin")
    } else if matches!(name, "state" | "component") {
        Some("part of spidder")
    } else {
        None
    }
}

/// Read one parameter: its role, kind, arity and default.
fn read_param(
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
    Ok(Param { name, role, kind, arity, hint, default, keyword_only })
}

/// Whether a type hint names `Callable`, bare or subscripted, from `typing`
/// or `collections.abc`.
fn is_callable(annotation: &PyExpr) -> bool {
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

fn is_optional(value: &PyExpr) -> bool {
    match value {
        PyExpr::Name(name) => name.id.as_str() == "Optional",
        PyExpr::Attribute(attribute) => attribute.attr.as_str() == "Optional",
        _ => false,
    }
}

/// The argument count of `Callable[[A, B], R]`; `None` for `Callable[..., R]`.
fn callable_arity(annotation: &PyExpr) -> Option<usize> {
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
fn annotation_kind(annotation: &PyExpr) -> Kind {
    let named = |name: &str| match name {
        "str" | "int" | "float" | "bool" | "None" => Kind::Scalar,
        "list" | "List" => Kind::List,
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

/// The kind of a value that is one of two kinds.
fn join_kinds(a: Kind, b: Kind) -> Kind {
    if a == b { a } else { Kind::Unknown }
}

/// If `stmt` carries an `@component` decorator, return the function it decorates.
fn component_function(stmt: &Stmt) -> Result<Option<&ast::StmtFunctionDef>, CompileError> {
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
enum Top<'s> {
    Constant { name: String, value: &'s PyExpr, at: TextSize },
    Function(&'s ast::StmtFunctionDef),
}

impl Top<'_> {
    fn name(&self) -> &str {
        match self {
            Top::Constant { name, .. } => name,
            Top::Function(func) => func.name.as_str(),
        }
    }

    fn at(&self) -> TextSize {
        match self {
            Top::Constant { at, .. } => *at,
            Top::Function(func) => func.name.range().start(),
        }
    }
}

/// A top-level statement that defines a constant or a helper, if it is one.
/// Imports, docstrings and module dunders (`__all__ = [...]`) are not.
fn top_definition(stmt: &Stmt) -> Result<Option<Top<'_>>, CompileError> {
    let named = |target: &PyExpr| match target {
        PyExpr::Name(name) => Some(name.id.to_string()),
        _ => None,
    };
    let dunder = |name: &str| name.starts_with("__") && name.ends_with("__");
    match stmt {
        Stmt::FunctionDef(func) if func.decorator_list.is_empty() => Ok(Some(Top::Function(func))),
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

/// A helper's parameters. Defaults are worked out where the `def` is.
fn helper_params(func: &ast::StmtFunctionDef, analyser: &Analyser) -> Result<Vec<Param>, CompileError> {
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
    let declared = parameters.args.iter().map(|param| (param, false));
    let keyword_only = parameters.kwonlyargs.iter().map(|param| (param, true));
    declared
        .chain(keyword_only)
        .map(|(param, keyword_only)| {
            let default = param.default.as_deref().map(|value| analyser.expr(value)).transpose()?;
            Ok(Param {
                name: param.parameter.name.to_string(),
                role: PropRole::Value,
                kind: Kind::Unknown,
                arity: None,
                hint: None,
                default,
                keyword_only,
            })
        })
        .collect()
}

/// Whether an assignment's right-hand side is a `state(...)` call.
/// spidder's lifetime functions, used as statements in a component body.
const LIFECYCLE: &[&str] = &["on_mount", "on_cleanup", "every", "after"];

/// Functions that declare a request to send: (Python name, HTTP method).
const SENDERS: &[(&str, &str)] =
    &[("post", "POST"), ("put", "PUT"), ("patch", "PATCH"), ("delete", "DELETE")];

/// The call, if `value` calls the plain name `name`.
fn call_to<'e>(value: &'e PyExpr, name: &str) -> Option<&'e ast::ExprCall> {
    match value {
        PyExpr::Call(call) if matches!(call.func.as_ref(), PyExpr::Name(callee) if callee.id.as_str() == name) => {
            Some(call)
        }
        _ => None,
    }
}

fn is_state_call(value: &PyExpr) -> bool {
    matches!(
        value,
        PyExpr::Call(call)
            if matches!(call.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "state")
    )
}

fn has_component_decorator(decorators: &[ast::Decorator]) -> bool {
    decorators.iter().any(|decorator| {
        matches!(
            &decorator.expression,
            PyExpr::Name(name) if name.id.as_str() == "component"
        )
    })
}

/// What the analyser knows statically about a value's type.
///
/// Coarse on purpose: it only needs to answer "do JavaScript and Python agree
/// here?". They agree on truthiness and `==` for scalars (strings, numbers,
/// booleans, `None`) and disagree for lists and dicts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Scalar,
    List,
    Dict,
    Unknown,
}

impl Kind {
    /// The Python type names, for diagnostics.
    fn describe(self) -> &'static str {
        match self {
            Kind::Scalar => "a str, number, bool or None",
            Kind::List => "a list",
            Kind::Dict => "a dict",
            Kind::Unknown => "a value",
        }
    }
}

/// How a loop variable is bound.
#[derive(Debug, Clone, PartialEq, Eq)]
enum LocalKind {
    /// A list row's item, which is reactive: reading it subscribes.
    Row,
    /// A plain value: a value-position comprehension or a key function.
    Value,
    /// One name of `for i, todo in ...` in a list row: position `.1` of the
    /// row's item, `.0`, which is reactive.
    RowPart(String, usize),
}

/// What is in scope while walking one component: its props, signals and
/// loop variables, and the signatures of every component it may call.
#[derive(Clone)]
struct Analyser<'a> {
    components: &'a [Signature],
    /// The component being analysed, whose parameters are its props.
    current: Option<&'a Signature>,
    signals: Vec<Signal>,
    /// Innermost last, so inner loop variables shadow outer names.
    locals: Vec<(String, LocalKind)>,
    /// Names imported from modules that were not compiled with this file:
    /// (local name, module).
    unresolved: &'a [(String, String)],
    /// Functions the body defines, callable from handlers, with the most
    /// arguments each takes: `reload` from `fetch` takes none, `create`
    /// from `post` an optional body.
    functions: Vec<(String, usize)>,
}

impl<'a> Analyser<'a> {
    fn new(components: &'a [Signature]) -> Self {
        Self {
            components,
            current: None,
            signals: Vec::new(),
            locals: Vec::new(),
            unresolved: &[],
            functions: Vec::new(),
        }
    }

    /// The current component's prop with this name, unless a loop variable
    /// shadows it.
    fn prop(&self, name: &str) -> Option<&'a Param> {
        if self.local(name).is_some() {
            return None;
        }
        self.current?.param(name)
    }

    /// Whether `name` is a function the body defined (`reload`), not
    /// shadowed by a loop variable or lambda parameter.
    fn is_function(&self, name: &str) -> bool {
        self.function_arity(name).is_some()
    }

    /// Whether `name` is a state setter, not shadowed by a local name.
    /// A setter is a function of one argument, so it can be passed where a
    /// callback goes: `on_change=set_size` is `lambda v: set_size(v)`.
    fn is_setter(&self, name: &str) -> bool {
        self.local(name).is_none()
            && !name.is_empty()
            && self.signals.iter().any(|signal| signal.setter == name)
    }

    /// The most arguments a function the body defined takes.
    fn function_arity(&self, name: &str) -> Option<usize> {
        if self.local(name).is_some() {
            return None;
        }
        self.functions.iter().find(|(function, _)| function == name).map(|(_, arity)| *arity)
    }

    /// The component with this name.
    fn signature(&self, name: &str) -> Option<&'a Signature> {
        self.components.iter().find(|signature| signature.name == name && signature.is_component())
    }

    /// The helper or constant with this name, defined at the top of this
    /// file or imported.
    fn definition(&self, name: &str) -> Option<&'a Signature> {
        self.components.iter().find(|signature| signature.name == name && !signature.is_component())
    }

    /// The helper function a call calls, unless a local name shadows it.
    fn helper_of(&self, call: &ast::ExprCall) -> Option<&'a Signature> {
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
    /// method, or a helper function.
    fn is_value_call(&self, call: &ast::ExprCall) -> bool {
        is_python_function(call) || is_method_call(call) || self.helper_of(call).is_some()
    }

    /// A helper call's arguments, in parameter order. A trailing argument
    /// left out is dropped; one in the middle is `None`, for its default.
    fn helper_args(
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
    fn helper(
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

    /// Whether a component's view is exactly one element, so it can be a
    /// list row. Worked out once per component, in its own file.
    fn single_element(&self, name: &str) -> bool {
        self.signature(name).is_some_and(|signature| signature.single)
    }

    /// A copy of this scope with one more loop variable.
    fn with_local(&self, name: &str, kind: LocalKind) -> Self {
        let mut inner = self.clone();
        inner.locals.push((name.to_string(), kind));
        inner
    }

    fn local(&self, name: &str) -> Option<LocalKind> {
        self.locals.iter().rev().find(|(local, _)| local == name).map(|(_, kind)| kind.clone())
    }

    fn component(
        mut self,
        func: &ast::StmtFunctionDef,
        signature: &'a Signature,
    ) -> Result<ComponentIR, CompileError> {
        self.current = Some(signature);
        let mut root = None;
        let mut fetches = Vec::new();
        let mut sends = Vec::new();
        let mut lifecycle = Vec::new();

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
            signals: self.signals,
            fetches,
            sends,
            lifecycle,
            root,
        })
    }

    /// Analyse `data, loading, error = fetch(url)`, with an optional fourth
    /// name for a function that fetches again.
    fn fetch(&mut self, assign: &ast::StmtAssign, signature: &Signature) -> Result<Fetch, CompileError> {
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
    /// server's answer.
    fn send(&mut self, assign: &ast::StmtAssign, signature: &Signature) -> Result<Send, CompileError> {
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
        if !(3..=4).contains(&names.len()) {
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
        self.functions.push((names[0].clone(), 1));
        Ok(Send {
            method: method.to_string(),
            url,
            function: names[0].clone(),
            pending: names[1].clone(),
            error: names[2].clone(),
            result: names.get(3).cloned(),
            then,
            options,
            at,
        })
    }

    /// `headers=` and `credentials=` on `fetch` or a sending function, and
    /// `then=` where `allow_then` (sending functions only).
    #[allow(clippy::type_complexity)]
    fn request_keywords(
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
                            Callback::Lambda { params, action }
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
    fn lifecycle(&self, value: &PyExpr, signature: &Signature) -> Result<Lifecycle, CompileError> {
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
    fn signal(&self, assign: &ast::StmtAssign) -> Result<Signal, CompileError> {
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

    /// `total = sum(...)` in a component body: a value worked out from the
    /// values above it, recalculated when they change. As in Python, it can
    /// only use names defined above it.
    fn computed(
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
        Ok(Signal {
            name: id,
            setter: String::new(),
            origin: Origin::Computed,
            initial: self.expr(value)?,
            at: at.to_u32(),
        })
    }

    // --- View nodes -----------------------------------------------------

    /// Analyse a view expression into a `Node`.
    fn node(&self, expr: &PyExpr) -> Result<Node, CompileError> {
        match expr {
            // `len(items)` and friends in child position are text.
            PyExpr::Call(call) if self.is_value_call(call) => {
                Ok(Node::Text(self.expr(expr)?))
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
                Ok(Node::Text(self.expr(expr)?))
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
            // A bare literal or name in child position is text.
            _ => Ok(Node::Text(self.expr(expr)?)),
        }
    }

    /// Analyse one branch of a conditional. `None` means "render nothing".
    fn branch(&self, expr: &PyExpr) -> Result<Option<Box<Node>>, CompileError> {
        match expr {
            PyExpr::NoneLiteral(_) => Ok(None),
            other => Ok(Some(Box::new(self.node(other)?))),
        }
    }

    /// Analyse `[row for var in source if cond]` in child position.
    fn each(&self, comp: &ast::ExprListComp) -> Result<Node, CompileError> {
        let (var, unpack, source, conditions) = self.generator(comp)?;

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
            PyExpr::ListComp(_) => {
                return Err(CompileError::new(
                    ErrorKind::RowRoot { found: "a nested list" },
                    comp.elt.range().start(),
                ));
            }
            other => (Node::Text(row_scope.expr(other)?), None),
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

    /// Validate a comprehension's single `for` clause.
    ///
    /// Returns the loop variable, the names it is unpacked into (if any),
    /// the source, and the `if` filters analysed with the loop variable bound
    /// to a plain value.
    #[allow(clippy::type_complexity)]
    fn generator(
        &self,
        comp: &ast::ExprListComp,
    ) -> Result<(String, Vec<String>, Expr, Vec<Expr>), CompileError> {
        let offset = comp.range().start();
        let [generator] = comp.generators.as_slice() else {
            return Err(CompileError::new(
                ErrorKind::ComprehensionShape { found: "more than one `for` clause" },
                offset,
            ));
        };
        if generator.is_async {
            return Err(CompileError::new(
                ErrorKind::ComprehensionShape { found: "`async for`" },
                offset,
            ));
        }
        // `for todo in ...` or `for i, todo in ...`.
        let (var, unpack) = match &generator.target {
            PyExpr::Name(target) => (target.id.to_string(), Vec::new()),
            PyExpr::Tuple(tuple)
                if tuple.elts.len() >= 2 && tuple.elts.iter().all(|elt| matches!(elt, PyExpr::Name(_))) =>
            {
                let names = tuple
                    .elts
                    .iter()
                    .map(|elt| match elt {
                        PyExpr::Name(name) => name.id.to_string(),
                        _ => unreachable!("checked"),
                    })
                    .collect();
                // A name no Python code can write, unique per nesting depth.
                (format!("__item{}", self.locals.len()), names)
            }
            _ => {
                return Err(CompileError::new(
                    ErrorKind::ComprehensionShape {
                        found: "this loop target (use a name, or names: `for i, todo in ...`)",
                    },
                    generator.target.range().start(),
                ));
            }
        };

        let source = self.expr(&generator.iter)?;
        let mut filter_scope = self.with_local(&var, LocalKind::Value);
        for name in &unpack {
            filter_scope = filter_scope.with_local(name, LocalKind::Value);
        }
        let conditions = generator
            .ifs
            .iter()
            .map(|condition| Ok(filter_scope.truthy(filter_scope.expr(condition)?)))
            .collect::<Result<_, CompileError>>()?;
        Ok((var, unpack, source, conditions))
    }

    /// Analyse a call in the view: a component, or an element.
    fn call_node<'c>(
        &self,
        call: &'c ast::ExprCall,
    ) -> Result<(Node, Option<&'c ast::Keyword>), CompileError> {
        match call.func.as_ref() {
            PyExpr::Name(callee) if self.signature(callee.id.as_str()).is_some() => {
                self.component_call(call)
            }
            _ => self.element(call),
        }
    }

    /// Analyse `Badge("New", tone="green")`: bind the arguments to the
    /// component's parameters the way Python would, and check each one.
    fn component_call<'c>(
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
    fn argument(&self, component: &str, param: &Param, value: &PyExpr) -> Result<Arg, CompileError> {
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
    fn renders(&self, call: &ast::ExprCall) -> bool {
        match call.func.as_ref() {
            PyExpr::Name(name) => {
                ELEMENTS.contains(&name.id.as_str()) || self.signature(name.id.as_str()).is_some()
            }
            _ => false,
        }
    }

    /// Whether `name` is the current component's `children`.
    fn is_slot(&self, name: &str) -> bool {
        self.prop(name).is_some_and(|prop| prop.role == PropRole::Children)
    }

    /// Whether a conditional's branch is a plain value that renders as text.
    ///
    /// Excludes element and component calls, nested conditionals, lists,
    /// `children`, and `None` — a `None` branch means "render nothing", which
    /// a text node cannot express.
    fn is_text_value(&self, expr: &PyExpr) -> bool {
        match expr {
            PyExpr::Call(_) | PyExpr::If(_) | PyExpr::NoneLiteral(_) | PyExpr::ListComp(_) => false,
            PyExpr::Name(name) => !self.is_slot(name.id.as_str()),
            _ => true,
        }
    }

    /// Analyse `div(...)`, `button(...)` and friends.
    ///
    /// Returns the node and, separately, any `key=` keyword: only a list's
    /// row may carry one, and the caller decides whether that is the case.
    fn element<'c>(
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
        if OTHER_PYTHON_BUILTINS.contains(&tag.as_str()) {
            return Err(self.call_error(call));
        }
        if !ELEMENTS.contains(&tag.as_str()) {
            return Err(CompileError::new(
                ErrorKind::UnknownElement { tag, supported: ELEMENTS.join(", ") },
                offset,
            ));
        }

        let mut class_name = None;
        let mut attrs = Vec::new();
        let mut handlers = Vec::new();
        let mut children = Vec::new();
        let mut key = None;

        // Positional arguments are children: `button("Click me")`. A list
        // literal is several children, as with `children=[...]`:
        // `ul([li("a"), li("b")])`.
        for arg in &call.arguments.args {
            match arg {
                PyExpr::List(list) => {
                    for child in &list.elts {
                        children.push(self.node(child)?);
                    }
                }
                other => children.push(self.node(other)?),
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
                "key" => key = Some(keyword),
                "className" | "class_name" => {
                    // Constant classes are written once; classes that read
                    // state get one effect, like dynamic text.
                    class_name = Some(self.expr(&keyword.value)?);
                }
                "children" => match &keyword.value {
                    PyExpr::List(list) => {
                        for child in &list.elts {
                            children.push(self.node(child)?);
                        }
                    }
                    comp @ PyExpr::ListComp(_) => children.push(self.node(comp)?),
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
                handler if handler.starts_with("on_") => {
                    handlers.push(self.handler(handler, &tag, &keyword.value)?);
                }
                // `dialog(modal=True, ...)`: shown as a modal once on the page.
                "modal" => {
                    let literal_true = matches!(&keyword.value, PyExpr::BooleanLiteral(b) if b.value);
                    if tag != "dialog" || !literal_true {
                        return Err(CompileError::new(ErrorKind::ModalAttr, keyword.range().start()));
                    }
                    attrs.push(("modal".to_string(), Expr::Bool(true)));
                }
                attr if PASSTHROUGH_ATTRS.contains(&attr)
                    || attr.starts_with("aria_")
                    || attr.starts_with("data_") =>
                {
                    // `for_` exists because `for` is a Python keyword.
                    // SVG's one camel-case attribute.
                    let rendered = if attr == "view_box" {
                        "viewBox".to_string()
                    } else {
                        attr.trim_end_matches('_').replace('_', "-")
                    };
                    attrs.push((rendered, self.expr(&keyword.value)?));
                }
                _ => {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedExpr { found: "unknown attribute" },
                        keyword.range().start(),
                    ));
                }
            }
        }

        Ok((Node::Element { at: offset.to_u32(), tag, class_name, attrs, handlers, children }, key))
    }

    /// Analyse an element's `on_click=lambda: set_count(count + 1)`, its
    /// `on_input=lambda text: set_name(text)`, or `on_click=on_save` passing
    /// on a callback prop.
    fn handler(&self, name: &str, tag: &str, value: &PyExpr) -> Result<Handler, CompileError> {
        let offset = value.range().start();
        let event = name.trim_start_matches("on_").to_string();
        let has_value = VALUE_EVENTS.contains(&event.as_str());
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
                        ErrorKind::HandlerParams { name: name.to_string() },
                        offset,
                    ));
                }
                let (params, action) = self.lambda(name, lambda)?;
                let gives = !params.is_empty();
                (Callback::Lambda { params, action }, gives)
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
            PyExpr::Name(callee) if self.is_setter(callee.id.as_str()) => {
                if !has_value {
                    return Err(CompileError::new(
                        ErrorKind::SetterNeedsValue { setter: callee.id.to_string(), event: name.to_string() },
                        offset,
                    ));
                }
                (Callback::Forward(callee.id.to_string()), true)
            }
            // `on_click=reload`: takes nothing, so gets nothing.
            PyExpr::Name(callee) if self.is_function(callee.id.as_str()) => {
                (Callback::Forward(callee.id.to_string()), false)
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

    /// Analyse `lambda a, b: set_x(...)` or `lambda: on_select(...)`.
    ///
    /// `name` is the handler or callback prop it is passed to, for errors.
    /// Parameters are plain values inside the body.
    fn lambda(
        &self,
        name: &str,
        lambda: &ast::ExprLambda,
    ) -> Result<(Vec<String>, Action), CompileError> {
        let offset = lambda.range().start();
        let unsupported =
            || CompileError::new(ErrorKind::UnsupportedHandler { name: name.to_string() }, offset);

        let mut params = Vec::new();
        let mut scope = self.clone();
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
                params.push(param);
            }
        }

        let action = scope.action(name, &lambda.body, offset)?;
        Ok((params, action))
    }

    /// Analyse a lambda's body: a call, a tuple of calls, or a call under
    /// `if ... else`.
    fn action(&self, name: &str, body: &PyExpr, offset: TextSize) -> Result<Action, CompileError> {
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
        // `lambda: todos.append(x)` is the classic bug; explain it.
        if let Some(err) = scope.mutation_error(call) {
            return Err(err);
        }
        let PyExpr::Name(callee) = call.func.as_ref() else {
            return Err(unsupported());
        };
        if !call.arguments.keywords.is_empty() {
            return Err(unsupported());
        }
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
        // `reload()`, `create({"text": text})`.
        if let Some(arity) = scope.function_arity(&callee) {
            if args.len() > arity {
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
        Err(CompileError::new(ErrorKind::UnknownSetter { setter: callee }, offset))
    }

    // --- Values ---------------------------------------------------------

    /// Analyse a value expression, resolving names to signal reads.
    fn expr(&self, expr: &PyExpr) -> Result<Expr, CompileError> {
        let offset = expr.range().start();
        match expr {
            PyExpr::StringLiteral(lit) => Ok(Expr::Str(lit.value.to_str().to_string())),
            PyExpr::NumberLiteral(lit) => number(&lit.value, false, offset),
            PyExpr::BooleanLiteral(lit) => Ok(Expr::Bool(lit.value)),
            PyExpr::NoneLiteral(_) => Ok(Expr::None),

            // `-1` is a literal; `-x` negates at run time.
            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::USub) => {
                match unary.operand.as_ref() {
                    PyExpr::NumberLiteral(lit) => number(&lit.value, true, offset),
                    other => Ok(Expr::Neg(Box::new(self.expr(other)?))),
                }
            }
            // `+x` is `x` for a number; `pos` checks it is one.
            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::UAdd) => Ok(Expr::Call {
                function: "pyPos".into(),
                args: vec![self.expr(&unary.operand)?],
            }),

            // `a - b`, `a * b`, `a / b`, `a // b`, `a % b`, `a ** b`.
            PyExpr::BinOp(binop) if arith_op(binop.op).is_some() => Ok(Expr::Arith {
                op: arith_op(binop.op).expect("checked"),
                left: Box::new(self.expr(&binop.left)?),
                right: Box::new(self.expr(&binop.right)?),
            }),

            PyExpr::Name(name) => {
                let id = name.id.to_string();
                match self.local(&id) {
                    // A row's item is reactive; a plain loop value is not.
                    Some(LocalKind::Row) => Ok(Expr::SignalRead(id)),
                    Some(LocalKind::Value) => Ok(Expr::VarRead(id)),
                    Some(LocalKind::RowPart(item, position)) => Ok(Expr::Index {
                        base: Box::new(Expr::SignalRead(item)),
                        index: Index::Position(position as i64),
                    }),
                    None if self.current.and_then(|current| current.param(&id)).is_some() => {
                        let prop = self.prop(&id).expect("not shadowed");
                        match prop.role {
                            PropRole::Value => Ok(Expr::PropRead(id)),
                            PropRole::Callback => {
                                Err(CompileError::new(ErrorKind::CallbackAsValue { name: id }, offset))
                            }
                            PropRole::Children => {
                                Err(CompileError::new(ErrorKind::ChildrenAsValue { name: id }, offset))
                            }
                        }
                    }
                    None if self.signals.iter().any(|signal| signal.name == id) => {
                        // A read inside a dynamic position is what creates
                        // the subscription — this is the whole dependency graph.
                        Ok(Expr::SignalRead(id))
                    }
                    None if self.signals.iter().any(|signal| signal.setter == id) => {
                        Ok(Expr::VarRead(id))
                    }
                    None if self.is_function(&id) => {
                        Err(CompileError::new(ErrorKind::CallbackAsValue { name: id }, offset))
                    }
                    // A constant from the top of this file, or imported.
                    None if self.definition(&id).is_some() => {
                        match self.definition(&id).expect("checked").defines {
                            Defines::Constant(_) => Ok(Expr::VarRead(id)),
                            _ => Err(CompileError::new(ErrorKind::HelperAsValue { name: id }, offset)),
                        }
                    }
                    None => Err(CompileError::new(ErrorKind::UnknownName { name: id }, offset)),
                }
            }

            // `"Hello " + name`, `count + 1`, `todos + [new]`.
            PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::Add) => {
                let mut parts = Vec::new();
                self.flatten_add(binop, &mut parts)?;
                self.addition(parts, offset)
            }

            PyExpr::FString(fstring) => {
                let mut parts = Vec::new();
                for element in fstring.value.elements() {
                    match element {
                        ast::InterpolatedStringElement::Literal(literal) => {
                            parts.push(Expr::Str(literal.value.to_string()));
                        }
                        ast::InterpolatedStringElement::Interpolation(interpolation) => {
                            let value = self.expr(&interpolation.expression)?;
                            let repr = match interpolation.conversion {
                                ast::ConversionFlag::None | ast::ConversionFlag::Str => false,
                                ast::ConversionFlag::Repr => true,
                                ast::ConversionFlag::Ascii => {
                                    return Err(CompileError::new(
                                        ErrorKind::UnsupportedExpr { found: "`!a` in an f-string (use `!r`)" },
                                        interpolation.range().start(),
                                    ));
                                }
                            };
                            let spec = match &interpolation.format_spec {
                                None => String::new(),
                                Some(spec) => {
                                    let mut text = String::new();
                                    for part in spec.elements.iter() {
                                        match part {
                                            ast::InterpolatedStringElement::Literal(literal) => {
                                                text.push_str(&literal.value);
                                            }
                                            ast::InterpolatedStringElement::Interpolation(_) => {
                                                return Err(CompileError::new(
                                                    ErrorKind::UnsupportedExpr {
                                                        found: "a computed format spec (write it out, e.g. `{x:.2f}`)",
                                                    },
                                                    spec.range().start(),
                                                ));
                                            }
                                        }
                                    }
                                    text
                                }
                            };
                            if spec.is_empty() && !repr {
                                parts.push(value);
                            } else {
                                if !spec.is_empty() && !valid_format_spec(&spec) {
                                    return Err(CompileError::new(
                                        ErrorKind::FormatSpec { spec },
                                        interpolation.range().start(),
                                    ));
                                }
                                parts.push(Expr::Format { value: Box::new(value), spec, repr });
                            }
                        }
                    }
                }
                // Guarantees the result is a string even for `f"{count}"`.
                if !parts.iter().any(|part| matches!(part, Expr::Str(_))) {
                    parts.insert(0, Expr::Str(String::new()));
                }
                Ok(Expr::Concat(parts))
            }

            // `count > 0`, `a == b`, `x in items`, and chains like `0 < x < 10`.
            PyExpr::Compare(compare) => {
                let mut pairs = Vec::new();
                // ruff stores every operand in one slice; `operands[0]` is the left side.
                let mut left = self.expr(&compare.operands[0])?;
                for (op, right) in compare.ops.iter().zip(compare.comparators()) {
                    let right = self.expr(right)?;
                    pairs.push(self.comparison(left, *op, right.clone()));
                    left = right;
                }
                // Python's `a < b < c` means `a < b and b < c`.
                Ok(if pairs.len() == 1 {
                    pairs.pop().expect("one comparison")
                } else {
                    self.logical(LogicalOp::And, pairs)
                })
            }

            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::Not) => {
                let operand = self.expr(&unary.operand)?;
                Ok(Expr::Not(Box::new(self.truthy(operand))))
            }

            PyExpr::BoolOp(boolop) => {
                let operands = boolop
                    .values
                    .iter()
                    .map(|value| self.expr(value))
                    .collect::<Result<_, _>>()?;
                let op = match boolop.op {
                    ast::BoolOp::And => LogicalOp::And,
                    ast::BoolOp::Or => LogicalOp::Or,
                };
                Ok(self.logical(op, operands))
            }

            PyExpr::If(cond) => {
                Ok(Expr::Cond {
                    test: Box::new(self.condition(&cond.test)?),
                    then: Box::new(self.expr(&cond.body)?),
                    otherwise: Box::new(self.expr(&cond.orelse)?),
                })
            }

            PyExpr::List(list) => Ok(Expr::List(
                list.elts.iter().map(|elt| self.expr(elt)).collect::<Result<_, _>>()?,
            )),

            PyExpr::Dict(dict) => {
                let mut entries = Vec::new();
                for item in &dict.items {
                    let value = self.expr(&item.value)?;
                    match &item.key {
                        None => entries.push(DictEntry::Spread(value)),
                        Some(PyExpr::StringLiteral(key)) => {
                            entries.push(DictEntry::Pair(key.value.to_str().to_string(), value));
                        }
                        Some(other) => {
                            return Err(CompileError::new(
                                ErrorKind::UnsupportedExpr { found: "a non-string dict key" },
                                other.range().start(),
                            ));
                        }
                    }
                }
                Ok(Expr::Dict(entries))
            }

            // `items[1:3]`, `text[:20]`, `xs[::-1]`.
            PyExpr::Subscript(subscript) if matches!(subscript.slice.as_ref(), PyExpr::Slice(_)) => {
                let PyExpr::Slice(slice) = subscript.slice.as_ref() else { unreachable!("checked") };
                let part = |part: &Option<Box<PyExpr>>| -> Result<Option<Box<Expr>>, CompileError> {
                    part.as_deref().map(|part| self.expr(part).map(Box::new)).transpose()
                };
                Ok(Expr::Slice {
                    base: Box::new(self.expr(&subscript.value)?),
                    start: part(&slice.lower)?,
                    stop: part(&slice.upper)?,
                    step: part(&slice.step)?,
                })
            }
            // `item["name"]` and `items[0]` as before; `items[i]` at run time.
            PyExpr::Subscript(subscript) => Ok(Expr::Index {
                base: Box::new(self.expr(&subscript.value)?),
                index: match index(&subscript.slice) {
                    Ok(index) => index,
                    Err(_) => Index::Dynamic(Box::new(self.expr(&subscript.slice)?)),
                },
            }),

            PyExpr::ListComp(comp) => {
                let (var, unpack, source, conditions) = self.generator(comp)?;
                let mut scope = self.with_local(&var, LocalKind::Value);
                for name in &unpack {
                    scope = scope.with_local(name, LocalKind::Value);
                }
                let elt = scope.expr(&comp.elt)?;
                Ok(Expr::Comprehension {
                    elt: Box::new(elt),
                    var,
                    unpack,
                    source: Box::new(self.iterable(source)),
                    conditions,
                })
            }

            // `name.upper()`, `", ".join(tags)`, `user.get("name", "-")`.
            PyExpr::Call(call) if is_method_call(call) => {
                if let Some(err) = self.mutation_error(call) {
                    return Err(err);
                }
                let PyExpr::Attribute(attribute) = call.func.as_ref() else { unreachable!("checked") };
                let method = attribute.attr.as_str();
                let Some((_, function, fewest, most)) = METHODS.iter().find(|(name, ..)| *name == method) else {
                    let supported: Vec<&str> = METHODS.iter().map(|(name, ..)| *name).collect();
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedMethod { name: method.to_string(), supported: supported.join(", ") },
                        offset,
                    ));
                };
                let given = call.arguments.args.len();
                if !call.arguments.keywords.is_empty() || given < *fewest || given > *most {
                    return Err(CompileError::new(
                        ErrorKind::CallArguments { name: format!(".{method}()"), fewest: *fewest, most: *most, given },
                        offset,
                    ));
                }
                let mut args = vec![self.expr(&attribute.value)?];
                for arg in call.arguments.args.iter() {
                    args.push(self.expr(arg)?);
                }
                Ok(Expr::Call { function: function.to_string(), args })
            }

            // `round(x, 2)`, `range(10)`, `int(text)` and the rest.
            PyExpr::Call(call)
                if matches!(call.func.as_ref(), PyExpr::Name(name)
                    if FUNCTIONS.iter().any(|(python, ..)| *python == name.id.as_str())) =>
            {
                let PyExpr::Name(name) = call.func.as_ref() else { unreachable!("checked") };
                let python = name.id.as_str();
                let (_, function, fewest, most) =
                    FUNCTIONS.iter().find(|(candidate, ..)| *candidate == python).expect("checked");
                let given = call.arguments.args.len();
                if !call.arguments.keywords.is_empty() || given < *fewest || given > *most {
                    return Err(CompileError::new(
                        ErrorKind::CallArguments { name: format!("{python}()"), fewest: *fewest, most: *most, given },
                        offset,
                    ));
                }
                // `str()`, `int()`, `float()`, `bool()` with nothing are constants.
                if given == 0 {
                    return Ok(match python {
                        "str" => Expr::Str(String::new()),
                        "int" => Expr::Num("0".into()),
                        "float" => Expr::Num("0.0".into()),
                        _ => Expr::Bool(false),
                    });
                }
                let args = call.arguments.args.iter().map(|arg| self.expr(arg)).collect::<Result<_, _>>()?;
                Ok(Expr::Call { function: function.to_string(), args })
            }

            // `money(total)`: a helper defined at the top of a file.
            PyExpr::Call(call) if self.helper_of(call).is_some() => {
                let helper = self.helper_of(call).expect("checked");
                Ok(Expr::Helper { name: helper.name.clone(), args: self.helper_args(call, helper)? })
            }

            PyExpr::Call(call) => {
                if let Some(err) = self.mutation_error(call) {
                    return Err(err);
                }
                let Some(func) = builtin_name(call) else {
                    if let PyExpr::Name(name) = call.func.as_ref()
                        && self.signature(name.id.as_str()).is_some() {
                            return Err(CompileError::new(
                                ErrorKind::ComponentInValue { name: name.id.to_string() },
                                offset,
                            ));
                        }
                    if let PyExpr::Name(name) = call.func.as_ref()
                        && ELEMENTS.contains(&name.id.as_str()) {
                            return Err(CompileError::new(
                                ErrorKind::ElementInValue { name: name.id.to_string() },
                                offset,
                            ));
                        }
                    return Err(self.call_error(call));
                };
                // `sorted(rows, key=lambda r: r["name"], reverse=True)`.
                if func == Builtin::Sorted && !call.arguments.keywords.is_empty() {
                    return self.sorted_by(call);
                }
                if call.arguments.args.len() != 1 || !call.arguments.keywords.is_empty() {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedCall { name: format!("{} with these arguments", func.name()) },
                        offset,
                    ));
                }
                let arg = self.expr(&call.arguments.args[0])?;
                Ok(Expr::Builtin { func, arg: Box::new(arg) })
            }

            other => Err(CompileError::new(
                ErrorKind::UnsupportedExpr { found: expr_label(other) },
                offset,
            )),
        }
    }

    /// `sorted(items, key=lambda x: ..., reverse=...)`, as Python sorts:
    /// stable, and in Python's order (comparing a number with a string is
    /// a `TypeError`).
    fn sorted_by(&self, call: &ast::ExprCall) -> Result<Expr, CompileError> {
        let offset = call.range().start();
        let bad = |problem: &'static str| CompileError::new(ErrorKind::SortedArgs { problem }, offset);
        let [items] = call.arguments.args.as_ref() else {
            return Err(bad("no list, or more than one"));
        };
        let items = self.expr(items)?;
        let mut key = Expr::None;
        let mut reverse = Expr::Bool(false);
        for keyword in &call.arguments.keywords {
            match keyword.arg.as_ref().map(|arg| arg.as_str()) {
                Some("key") => {
                    let PyExpr::Lambda(lambda) = &keyword.value else {
                        return Err(bad("a `key=` that is not a lambda"));
                    };
                    let params = lambda.parameters.as_deref();
                    let param = match params {
                        Some(params)
                            if params.args.len() == 1
                                && params.args[0].default.is_none()
                                && params.vararg.is_none()
                                && params.kwarg.is_none()
                                && params.posonlyargs.is_empty()
                                && params.kwonlyargs.is_empty() =>
                        {
                            params.args[0].parameter.name.to_string()
                        }
                        _ => return Err(bad("a `key=` lambda that does not take one argument")),
                    };
                    let body = self.with_local(&param, LocalKind::Value).expr(&lambda.body)?;
                    key = Expr::Lambda { param, body: Box::new(body) };
                }
                Some("reverse") => reverse = self.expr(&keyword.value)?,
                _ => return Err(bad("an argument other than `key=` and `reverse=`")),
            }
        }
        Ok(Expr::Call { function: "sorted".to_string(), args: vec![items, key, reverse] })
    }

    /// Flatten nested `+` so `a + b + c` yields one list of parts, not a tree.
    fn flatten_add(
        &self,
        binop: &ast::ExprBinOp,
        parts: &mut Vec<Expr>,
    ) -> Result<(), CompileError> {
        for side in [binop.left.as_ref(), binop.right.as_ref()] {
            match side {
                PyExpr::BinOp(nested) if matches!(nested.op, ast::Operator::Add) => {
                    self.flatten_add(nested, parts)?;
                }
                other => parts.push(self.expr(other)?),
            }
        }
        Ok(())
    }

    /// Decide what `+` means from the operands' kinds, as Python would.
    fn addition(&self, parts: Vec<Expr>, offset: TextSize) -> Result<Expr, CompileError> {
        let kinds: Vec<Kind> = parts.iter().map(|part| self.kind(part)).collect();
        if kinds.contains(&Kind::List) {
            // `todos + [new]`. Python rejects `[1] + "a"`, and so do we.
            if kinds.iter().any(|kind| matches!(kind, Kind::Scalar | Kind::Dict)) {
                return Err(CompileError::new(ErrorKind::MixedConcat, offset));
            }
            return Ok(Expr::ListConcat(parts));
        }
        Ok(Expr::Concat(parts))
    }

    /// Build one comparison, choosing value equality where Python uses it.
    fn comparison(&self, left: Expr, op: ast::CmpOp, right: Expr) -> Expr {
        let op = match op {
            ast::CmpOp::In | ast::CmpOp::NotIn => {
                return Expr::Contains {
                    item: Box::new(left),
                    container: Box::new(right),
                    negated: matches!(op, ast::CmpOp::NotIn),
                };
            }
            ast::CmpOp::Eq | ast::CmpOp::NotEq => {
                let negated = matches!(op, ast::CmpOp::NotEq);
                // Strict equality is exact when either side is a scalar
                // literal or both are known scalars. Otherwise compare by
                // value, as Python does for lists and dicts.
                let strict = is_scalar_literal(&left)
                    || is_scalar_literal(&right)
                    || (self.kind(&left) == Kind::Scalar && self.kind(&right) == Kind::Scalar);
                match (strict, negated) {
                    (true, false) => CompareOp::Eq,
                    (true, true) => CompareOp::NotEq,
                    (false, false) => CompareOp::DeepEq,
                    (false, true) => CompareOp::DeepNotEq,
                }
            }
            ast::CmpOp::Lt => CompareOp::Lt,
            ast::CmpOp::LtE => CompareOp::LtE,
            ast::CmpOp::Gt => CompareOp::Gt,
            ast::CmpOp::GtE => CompareOp::GtE,
            ast::CmpOp::Is => CompareOp::Is,
            ast::CmpOp::IsNot => CompareOp::IsNot,
        };
        Expr::Compare { left: Box::new(left), op, right: Box::new(right) }
    }

    /// Build `and` / `or`, using JavaScript's operators only where they agree
    /// with Python's truthiness.
    fn logical(&self, op: LogicalOp, operands: Vec<Expr>) -> Expr {
        let native = operands.iter().all(|operand| self.kind(operand) == Kind::Scalar);
        Expr::Logical { op, operands, native }
    }

    /// The test of `a if test else b`. Besides any value, it may be a
    /// callback prop on its own, as in `Button("Retry", on_click=on_retry)
    /// if on_retry else None`: true when the caller passed one.
    fn condition(&self, test: &PyExpr) -> Result<Expr, CompileError> {
        if let PyExpr::Name(name) = test {
            let id = name.id.as_str();
            if self.local(id).is_none()
                && self.current.and_then(|current| current.param(id)).is_some()
                && self.prop(id).is_some_and(|prop| prop.role == PropRole::Callback)
            {
                return Ok(Expr::Truthy(Box::new(Expr::VarRead(id.to_string()))));
            }
        }
        Ok(self.truthy(self.expr(test)?))
    }

    /// Wrap `expr` so it is tested with Python's truthiness, unless it is a
    /// scalar, where JavaScript already agrees.
    fn truthy(&self, expr: Expr) -> Expr {
        if self.kind(&expr) == Kind::Scalar {
            expr
        } else {
            Expr::Truthy(Box::new(expr))
        }
    }

    /// Ensure a comprehension source is a list, converting strings and dicts
    /// the way Python iterates them.
    fn iterable(&self, source: Expr) -> Expr {
        if self.kind(&source) == Kind::List {
            source
        } else {
            Expr::Builtin { func: Builtin::List, arg: Box::new(source) }
        }
    }

    /// Infer the kind of an analysed expression.
    fn kind(&self, expr: &Expr) -> Kind {
        match expr {
            Expr::Str(_)
            | Expr::Num(_)
            | Expr::Bool(_)
            | Expr::None
            | Expr::Concat(_)
            | Expr::Compare { .. }
            | Expr::Not(_)
            | Expr::Truthy(_)
            | Expr::Contains { .. }
            | Expr::Builtin { func: Builtin::Len, .. } => Kind::Scalar,
            Expr::List(_)
            | Expr::ListConcat(_)
            | Expr::Comprehension { .. }
            | Expr::Builtin { func: Builtin::List | Builtin::Reversed | Builtin::Sorted, .. } => {
                Kind::List
            }
            Expr::Dict(_) => Kind::Dict,
            Expr::SignalRead(name) => {
                if self.local(name).is_some() {
                    return Kind::Unknown;
                }
                match self.signals.iter().find(|signal| &signal.name == name) {
                    // `None` initially says nothing about later values.
                    Some(signal) if signal.initial == Expr::None => Kind::Unknown,
                    Some(signal) => self.kind(&signal.initial),
                    None => Kind::Unknown,
                }
            }
            Expr::PropRead(name) => self.prop(name).map_or(Kind::Unknown, |prop| prop.kind),
            Expr::Arith { op: ArithOp::Mul, left, right } => {
                if self.kind(left) == Kind::List || self.kind(right) == Kind::List {
                    Kind::List
                } else {
                    Kind::Scalar
                }
            }
            Expr::Arith { .. } | Expr::Neg(_) | Expr::Format { .. } => Kind::Scalar,
            Expr::Call { function, .. } => call_kind(function),
            Expr::Slice { base, .. } => match self.kind(base) {
                Kind::List => Kind::List,
                Kind::Scalar => Kind::Scalar,
                _ => Kind::Unknown,
            },
            Expr::Logical { native: true, .. } => Kind::Scalar,
            Expr::Cond { then, otherwise, .. } => {
                let (then, otherwise) = (self.kind(then), self.kind(otherwise));
                if then == otherwise { then } else { Kind::Unknown }
            }
            // A constant's kind is known; a loop variable's is not.
            Expr::VarRead(name) if self.local(name).is_none() => match self.definition(name) {
                Some(Signature { defines: Defines::Constant(kind), .. }) => *kind,
                _ => Kind::Unknown,
            },
            Expr::VarRead(_)
            | Expr::Index { .. }
            | Expr::Logical { .. }
            | Expr::Helper { .. }
            | Expr::Lambda { .. } => {
                Kind::Unknown
            }
        }
    }

    // --- Diagnostics ----------------------------------------------------

    /// If `call` mutates a value in place, explain the immutable alternative.
    fn mutation_error(&self, call: &ast::ExprCall) -> Option<CompileError> {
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
        let setter = self
            .signals
            .iter()
            .find(|signal| signal.name == target)
            .map(|signal| signal.setter.clone())
            .unwrap_or_else(|| format!("set_{target}"));
        let hint = match method {
            "append" => format!("`{setter}({target} + [item])`"),
            "extend" => format!("`{setter}({target} + more)`"),
            "remove" | "pop" | "discard" => {
                format!("`{setter}([x for x in {target} if x != item])`")
            }
            "sort" => format!("`{setter}(sorted({target}))`"),
            "reverse" => format!("`{setter}(list(reversed({target})))`"),
            "update" => format!("`{setter}({{**{target}, \"key\": value}})`"),
            "clear" => format!("`{setter}([])`"),
            _ => format!("build the new value, then call `{setter}(...)`"),
        };
        Some(CompileError::new(
            ErrorKind::Mutation { target, method: method.to_string(), hint },
            call.range().start(),
        ))
    }

    /// The error for a call that is neither an element nor a builtin.
    fn call_error(&self, call: &ast::ExprCall) -> CompileError {
        let offset = call.range().start();
        match call.func.as_ref() {
            PyExpr::Name(name) => {
                CompileError::new(ErrorKind::UnsupportedCall { name: name.id.to_string() }, offset)
            }
            PyExpr::Attribute(attribute) => CompileError::new(
                ErrorKind::UnsupportedCall { name: format!(".{}", attribute.attr) },
                offset,
            ),
            _ => CompileError::new(ErrorKind::UnsupportedExpr { found: "a function call" }, offset),
        }
    }
}

/// The builtin a call refers to, if it is one we support.
fn builtin_name(call: &ast::ExprCall) -> Option<Builtin> {
    let PyExpr::Name(name) = call.func.as_ref() else {
        return None;
    };
    if !BUILTINS.contains(&name.id.as_str()) {
        return None;
    }
    Some(match name.id.as_str() {
        "len" => Builtin::Len,
        "list" => Builtin::List,
        "reversed" => Builtin::Reversed,
        _ => Builtin::Sorted,
    })
}

/// Convert a numeric literal, optionally negated.
fn number(value: &ast::Number, negate: bool, offset: TextSize) -> Result<Expr, CompileError> {
    let text = match value {
        ast::Number::Int(int) => int.to_string(),
        ast::Number::Float(float) => float.to_string(),
        ast::Number::Complex { .. } => {
            return Err(CompileError::new(
                ErrorKind::UnsupportedExpr { found: "complex number" },
                offset,
            ));
        }
    };
    Ok(Expr::Num(if negate { format!("-{text}") } else { text }))
}

/// Convert a subscript index. Literals only, so mistakes surface at compile time.
fn index(slice: &PyExpr) -> Result<Index, CompileError> {
    let offset = slice.range().start();
    let position = |value: &ast::Number, negate: bool| match value {
        ast::Number::Int(int) => int
            .as_i64()
            .map(|n| Index::Position(if negate { -n } else { n }))
            .ok_or_else(|| {
                CompileError::new(ErrorKind::UnsupportedIndex { found: "an oversized integer" }, offset)
            }),
        _ => Err(CompileError::new(
            ErrorKind::UnsupportedIndex { found: "a non-integer number" },
            offset,
        )),
    };
    match slice {
        PyExpr::StringLiteral(key) => Ok(Index::Key(key.value.to_str().to_string())),
        PyExpr::NumberLiteral(lit) => position(&lit.value, false),
        PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::USub) => {
            match unary.operand.as_ref() {
                PyExpr::NumberLiteral(lit) => position(&lit.value, true),
                _ => Err(CompileError::new(ErrorKind::UnsupportedIndex { found: "an expression" }, offset)),
            }
        }
        PyExpr::Slice(_) => {
            Err(CompileError::new(ErrorKind::UnsupportedIndex { found: "a slice" }, offset))
        }
        _ => Err(CompileError::new(ErrorKind::UnsupportedIndex { found: "an expression" }, offset)),
    }
}

/// Whether an expression is a literal string, number, boolean or `None`.
fn is_scalar_literal(expr: &Expr) -> bool {
    matches!(expr, Expr::Str(_) | Expr::Num(_) | Expr::Bool(_) | Expr::None)
}

/// The arithmetic operator a Python operator is, other than `+`.
fn arith_op(op: ast::Operator) -> Option<ArithOp> {
    Some(match op {
        ast::Operator::Sub => ArithOp::Sub,
        ast::Operator::Mult => ArithOp::Mul,
        ast::Operator::Div => ArithOp::Div,
        ast::Operator::FloorDiv => ArithOp::FloorDiv,
        ast::Operator::Mod => ArithOp::Mod,
        ast::Operator::Pow => ArithOp::Pow,
        _ => return None,
    })
}

/// Whether a call is a method call on a value: `name.upper()`.
fn is_method_call(call: &ast::ExprCall) -> bool {
    matches!(call.func.as_ref(), PyExpr::Attribute(attribute)
        if !MUTATORS.contains(&attribute.attr.as_str()))
}

/// Whether an f-string format spec is one the runtime understands:
/// `[[fill]align][sign][0][width][,][.precision][type]`, with type one of
/// `d f e % s` or none.
fn valid_format_spec(spec: &str) -> bool {
    let chars: Vec<char> = spec.chars().collect();
    let mut i = 0;
    let align = |c: char| matches!(c, '<' | '>' | '^' | '=');
    if chars.len() >= 2 && align(chars[1]) {
        i = 2;
    } else if !chars.is_empty() && align(chars[0]) {
        i = 1;
    }
    if i < chars.len() && matches!(chars[i], '+' | '-' | ' ') {
        i += 1;
    }
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    if i < chars.len() && chars[i] == ',' {
        i += 1;
    }
    if i < chars.len() && chars[i] == '.' {
        i += 1;
        let start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    if i < chars.len() && matches!(chars[i], 'd' | 'f' | 'e' | '%' | 's') {
        i += 1;
    }
    i == chars.len()
}

fn stmt_label(stmt: &Stmt) -> &'static str {
    match stmt {
        Stmt::If(_) => {
            "an `if` statement. A component body runs once, so branch in the view \
             instead: `p(\"Open\") if is_open else p(\"Closed\")`"
        }
        Stmt::For(_) => {
            "a `for` loop. A component body runs once, so render lists in the view \
             with a comprehension instead: `ul([li(t) for t in todos])`"
        }
        Stmt::While(_) => "`while`",
        Stmt::FunctionDef(_) => "a nested function",
        Stmt::ClassDef(_) => "a class",
        Stmt::Assign(_) => "an assignment that is not `state(...)`",
        Stmt::Import(_) | Stmt::ImportFrom(_) => "an import inside a component",
        _ => "this statement",
    }
}

fn expr_label(expr: &PyExpr) -> &'static str {
    match expr {
        PyExpr::Call(_) => "a function call",
        PyExpr::Attribute(_) => "an attribute access (use `item[\"field\"]` for dicts)",
        PyExpr::Lambda(_) => "a lambda",
        PyExpr::Set(_) | PyExpr::SetComp(_) => "a set",
        PyExpr::DictComp(_) => "a dict comprehension",
        PyExpr::Generator(_) => "a generator expression (use a list comprehension)",
        PyExpr::Tuple(_) => "a tuple",
        PyExpr::BinOp(_) => "an operator other than `+`",
        _ => "this expression",
    }
}
