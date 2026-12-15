//! The names spidder knows: HTML elements, events, Python builtins and
//! methods, and the calls that declare state, requests and lifecycle hooks.

use super::*;

/// HTML elements supported in V1.
pub(super) const ELEMENTS: &[&str] = &[
    "div", "span", "p", "h1", "h2", "h3", "h4", "h5", "h6", "button", "input", "textarea", "label",
    "a", "ul", "ol", "li", "section", "header", "footer", "nav", "main", "form", "img", "table",
    "thead", "tbody", "tr", "td", "th", "select", "option", "fieldset", "legend", "strong", "em",
    "small", "code", "pre", "hr", "article", "aside", "dialog", "kbd", "svg", "path", "circle",
];

/// Events whose handler can take a parameter, and what it receives.
pub(super) const VALUE_EVENTS: &[&str] = &["input", "change", "keydown", "keyup", "drop"];

/// Elements that have a value someone types or picks.
pub(super) const FORM_CONTROLS: &[&str] = &["input", "textarea", "select"];

/// Attribute names that are not children, classes or handlers.
pub(super) const PASSTHROUGH_ATTRS: &[&str] = &[
    "placeholder", "type", "value", "href", "src", "alt", "id", "name", "disabled", "checked",
    "rows", "cols", "target", "rel", "for_", "aria_label", "min", "max", "step", "required",
    "selected", "title", "role", "maxlength", "autocomplete", "autofocus", "tabindex", "colspan",
    "rowspan", "scope", "style", "width", "height",
    // File inputs: `input(type="file", accept="image/*", multiple=True)`.
    "accept", "multiple", "capture",
    // SVG, for icons: `svg(view_box="0 0 24 24", children=[path(d="M5 12h14")])`.
    "view_box", "d", "fill", "stroke", "stroke_width", "stroke_linecap", "stroke_linejoin", "cx",
    "cy", "r",
];

/// Builtins callable from a view.
pub(super) const BUILTINS: &[&str] = &["len", "list", "reversed", "sorted"];

/// Python builtins we do not support yet. Named so a call to one is reported
/// as an unsupported function, not as an unknown HTML element.
pub(super) const OTHER_PYTHON_BUILTINS: &[&str] = &[
    "dict", "filter", "format", "isinstance", "map", "print", "repr", "set", "tuple", "type",
];

/// More builtins: (Python name, runtime function, fewest and most
/// arguments). Each behaves as CPython's does.
pub(super) const FUNCTIONS: &[(&str, &str, usize, usize)] = &[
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
    ("tuple", "pyTuple", 0, 1),
    ("set", "pySetOf", 0, 1),
    // Not Python builtins: imported from spidder. `merge_classes` is for
    // `className=` props, `preview` shows a picked file in an `img`.
    ("merge_classes", "mergeClasses", 1, 2),
    ("preview", "preview", 1, 1),
];

/// A parameter's default, when the call leaves it out.
#[derive(Debug, Clone, Copy)]
pub(super) enum ParamDefault {
    Str(&'static str),
    False,
}

/// A function from Python's standard library that a file can import.
pub(super) struct LibraryFunction {
    pub module: &'static str,
    pub name: &'static str,
    /// The runtime function that does what Python's does.
    pub runtime: &'static str,
    /// Its parameters, in order: a name, and a default unless it is required.
    pub params: &'static [(&'static str, Option<ParamDefault>)],
}

/// Python's own functions that spidder compiles, from the modules that
/// define them: `from urllib.parse import quote`. Each gives CPython's answer.
pub(super) const LIBRARY: &[LibraryFunction] = &[
    LibraryFunction {
        module: "urllib.parse",
        name: "quote",
        runtime: "pyQuote",
        params: &[("string", None), ("safe", Some(ParamDefault::Str("/")))],
    },
    LibraryFunction {
        module: "urllib.parse",
        name: "quote_plus",
        runtime: "pyQuotePlus",
        params: &[("string", None), ("safe", Some(ParamDefault::Str("")))],
    },
    LibraryFunction {
        module: "urllib.parse",
        name: "urlencode",
        runtime: "pyUrlencode",
        params: &[("query", None), ("doseq", Some(ParamDefault::False)), ("safe", Some(ParamDefault::Str("")))],
    },
];

/// Whether `module` is one of Python's that spidder compiles functions from.
pub fn is_library_module(module: &str) -> bool {
    module == "dataclasses" || LIBRARY.iter().any(|function| function.module == module)
}

/// What spidder compiles from Python's `dataclasses`.
pub(super) const DATACLASSES: &[&str] = &["dataclass", "field", "replace", "asdict"];

/// String and dict methods: (Python name, runtime function, fewest and most
/// arguments besides the value itself). The runtime function checks the
/// value's type, as Python would.
pub(super) const METHODS: &[(&str, &str, usize, usize)] = &[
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
    // Sets.
    ("union", "pyUnion", 1, 1),
    ("intersection", "pyIntersection", 1, 1),
    ("difference", "pyDifference", 1, 1),
    ("symmetric_difference", "pySymmetricDifference", 1, 1),
    ("issubset", "pyIssubset", 1, 1),
    ("issuperset", "pyIssuperset", 1, 1),
    ("isdisjoint", "pyIsdisjoint", 1, 1),
];

/// What a runtime function returns, for kind inference.
pub(super) fn call_kind(function: &str) -> Kind {
    match function {
        "pyRange" | "pyEnumerate" | "pyZip" | "pySplit" | "pyKeys" | "pyValues" | "pyItems" => {
            Kind::List
        }
        "pyMin" | "pyMax" | "pyGet" => Kind::Unknown,
        "sorted" => Kind::List,
        // `(a, b)` and `tuple(...)`.
        "tuple" | "pyTuple" => Kind::Tuple,
        "set" | "pySetOf" | "pyUnion" | "pyIntersection" | "pyDifference" | "pySymmetricDifference" => Kind::Set,
        // `isinstance(...)` is True or False.
        "pyIsinstance" => Kind::Scalar,
        "pyLt" | "pyLe" | "pyGt" | "pyGe" => Kind::Scalar,
        // A dataclass, a field of one, or a changed copy: any kind.
        "make" | "pyAttr" | "pyDataclassReplace" => Kind::Unknown,
        "pyAsdict" => Kind::Dict,
        _ => Kind::Scalar,
    }
}

/// `map`, `filter` or `isinstance`, which take a function or a type.
pub(super) fn special_builtin(call: &ast::ExprCall) -> Option<&'static str> {
    let PyExpr::Name(name) = call.func.as_ref() else { return None };
    ["map", "filter", "isinstance"].into_iter().find(|special| *special == name.id.as_str())
}

/// Whether a call is to a Python builtin we compile, old or new.
pub(super) fn is_python_function(call: &ast::ExprCall) -> bool {
    special_builtin(call).is_some()
        || builtin_name(call).is_some()
        || matches!(call.func.as_ref(), PyExpr::Name(name)
            if FUNCTIONS.iter().any(|(python, ..)| *python == name.id.as_str()))
}

/// Methods that change a list, dict or set in place.
pub(super) const MUTATORS: &[&str] = &[
    "append", "extend", "insert", "remove", "pop", "clear", "sort", "reverse", "update",
    "setdefault", "popitem", "add", "discard",
];

/// Whether an assignment's right-hand side is a `state(...)` call.
/// spidder's lifetime functions, used as statements in a component body.
pub(super) const LIFECYCLE: &[&str] = &["on_mount", "on_cleanup", "every", "after"];

/// Functions that declare a request to send: (Python name, HTTP method).
pub(super) const SENDERS: &[(&str, &str)] =
    &[("post", "POST"), ("put", "PUT"), ("patch", "PATCH"), ("delete", "DELETE")];

/// The call, if `value` calls the plain name `name`.
pub(super) fn call_to<'e>(value: &'e PyExpr, name: &str) -> Option<&'e ast::ExprCall> {
    match value {
        PyExpr::Call(call) if matches!(call.func.as_ref(), PyExpr::Name(callee) if callee.id.as_str() == name) => {
            Some(call)
        }
        _ => None,
    }
}

pub(super) fn is_state_call(value: &PyExpr) -> bool {
    matches!(
        value,
        PyExpr::Call(call)
            if matches!(call.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "state")
    )
}

/// The builtin a call refers to, if it is one we support.
pub(super) fn builtin_name(call: &ast::ExprCall) -> Option<Builtin> {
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

/// Whether a call is a method call on a value: `name.upper()`.
pub(super) fn is_method_call(call: &ast::ExprCall) -> bool {
    matches!(call.func.as_ref(), PyExpr::Attribute(attribute)
        if !MUTATORS.contains(&attribute.attr.as_str()))
}
