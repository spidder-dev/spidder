//! The names spidder knows: HTML elements, events, Python builtins and
//! methods, and the calls that declare state, requests and lifecycle hooks.

use super::*;

/// HTML and SVG elements. A call to one of these names builds the element.
pub(crate) const ELEMENTS: &[&str] = &[
    "div", "span", "p", "h1", "h2", "h3", "h4", "h5", "h6", "button", "input", "textarea", "label",
    "a", "ul", "ol", "li", "section", "header", "footer", "nav", "main", "form", "img", "table",
    "thead", "tbody", "tr", "td", "th", "select", "option", "fieldset", "legend", "strong", "em",
    "small", "code", "pre", "hr", "article", "aside", "dialog", "kbd", "svg", "path", "circle",
    // Since 0.19. Each of these gives way to a name the app defines (see `YIELDING_ELEMENTS`).
    "details", "summary", "figure", "figcaption", "blockquote", "address", "dl", "dt", "dd", "br",
    "wbr", "sup", "sub", "mark", "time", "abbr", "cite", "ins", "progress", "meter", "output",
    "optgroup", "tfoot", "caption", "colgroup", "col", "picture", "source", "video", "audio",
    "track", "canvas", "iframe",
    // SVG shapes, text and gradients, for charts and icons.
    "g", "rect", "line", "polyline", "polygon", "ellipse", "text", "tspan", "title", "defs",
    "linear_gradient", "radial_gradient", "stop", "clip_path",
    // Since 0.20: text, for meaning more than looks (`i` for a term or a thought, `b` to pick
    // out, `s` for what is no longer so, `del_` for what was taken out: `del` is Python's), then
    // groups, and image maps (`map_`: `map` is Python's).
    "i", "b", "u", "s", "q", "dfn", "var", "samp", "bdi", "bdo", "data", "ruby", "rt", "rp", "del_",
    "hgroup", "search", "menu", "map_", "area",
    // SVG: reusing a shape, pictures, masks, patterns, markers, text along a path, HTML inside a
    // drawing, and filters (`filter_`: `filter` is Python's) with their effects.
    "use", "image", "symbol", "mask", "pattern", "marker", "text_path", "foreign_object", "filter_",
    "fe_gaussian_blur", "fe_offset", "fe_blend", "fe_color_matrix", "fe_composite", "fe_drop_shadow",
    "fe_flood", "fe_merge", "fe_merge_node", "fe_morphology", "fe_turbulence", "fe_displacement_map",
];

/// The elements added after the first ones. Several are ordinary words an app may already use for
/// its own helper, constant, import or callable prop (`progress`, `time`, `text`, `title`), so the
/// app's meaning wins: the name is an element only where the app has not given it one. The first
/// elements stay reserved, as they always were.
pub(super) const YIELDING_ELEMENTS: &[&str] = &[
    "details", "summary", "figure", "figcaption", "blockquote", "address", "dl", "dt", "dd", "br",
    "wbr", "sup", "sub", "mark", "time", "abbr", "cite", "ins", "progress", "meter", "output",
    "optgroup", "tfoot", "caption", "colgroup", "col", "picture", "source", "video", "audio",
    "track", "canvas", "iframe", "g", "rect", "line", "polyline", "polygon", "ellipse", "text",
    "tspan", "title", "defs", "linear_gradient", "radial_gradient", "stop", "clip_path", "i", "b", "u",
    "s", "q", "dfn", "var", "samp", "bdi", "bdo", "data", "ruby", "rt", "rp", "del_", "hgroup",
    "search", "menu", "map_", "area", "use", "image", "symbol", "mask", "pattern", "marker",
    "text_path", "foreign_object", "filter_", "fe_gaussian_blur", "fe_offset", "fe_blend",
    "fe_color_matrix", "fe_composite", "fe_drop_shadow", "fe_flood", "fe_merge", "fe_merge_node",
    "fe_morphology", "fe_turbulence", "fe_displacement_map",
];

/// Elements that hold no children: a child given to one is an error.
pub(super) const VOID_ELEMENTS: &[&str] =
    &["br", "wbr", "hr", "img", "input", "col", "source", "track", "area"];

/// Events whose handler can take a parameter, and what it receives.
pub(super) const VALUE_EVENTS: &[&str] = &["input", "change", "keydown", "keyup", "drop"];

/// The DOM's events an element can fire: `on_<event>` listens for one. A name
/// that is none of these but close to one is a mistake (`on_clik`,
/// `on_double_click`); any other is a custom event, from JavaScript or a web
/// component, and is listened for as it is.
pub(super) const DOM_EVENTS: &[&str] = &[
    // Mouse and pointer.
    "click", "dblclick", "auxclick", "contextmenu", "mousedown", "mouseup", "mousemove", "mouseover",
    "mouseout", "mouseenter", "mouseleave", "wheel", "pointerdown", "pointerup", "pointermove",
    "pointerover", "pointerout", "pointerenter", "pointerleave", "pointercancel", "gotpointercapture",
    "lostpointercapture", "touchstart", "touchend", "touchmove", "touchcancel",
    // Keys, focus, forms and the clipboard.
    "keydown", "keyup", "keypress", "focus", "blur", "focusin", "focusout", "input", "beforeinput",
    "change", "submit", "reset", "invalid", "select", "selectionchange", "formdata", "copy", "cut",
    "paste", "compositionstart", "compositionupdate", "compositionend",
    // Dragging, scrolling, animation.
    "drag", "dragstart", "dragend", "dragenter", "dragleave", "dragover", "drop", "scroll", "scrollend",
    "animationstart", "animationend", "animationiteration", "animationcancel", "transitionstart",
    "transitionend", "transitionrun", "transitioncancel",
    // Dialogs, details and popovers; images, frames and canvases.
    "close", "cancel", "toggle", "beforetoggle", "load", "error", "abort", "contextlost",
    "contextrestored", "fullscreenchange", "fullscreenerror", "slotchange",
    // Video and audio.
    "play", "playing", "pause", "ended", "timeupdate", "seeking", "seeked", "durationchange",
    "loadedmetadata", "loadeddata", "loadstart", "canplay", "canplaythrough", "progress", "ratechange",
    "volumechange", "waiting", "stalled", "suspend", "emptied", "cuechange",
];

/// The event `event` (from `on_<event>`) was most likely meant to be, when
/// it is not one of the DOM's but close to one: `clik` is `click`, `double_click`
/// `dblclick`, `mouseEnter` `mouseenter`. `None` for a DOM event, and for a
/// name close to none, a custom event.
pub(super) fn meant_event(event: &str) -> Option<String> {
    if DOM_EVENTS.contains(&event) {
        return None;
    }
    // Names other libraries use for one of the DOM's.
    let joined = event.replace('_', "").to_lowercase();
    let alias = match joined.as_str() {
        "hover" | "mousehover" => Some("mouseenter"),
        "doubleclick" => Some("dblclick"),
        "rightclick" => Some("contextmenu"),
        "mousewheel" => Some("wheel"),
        _ => None,
    };
    if let Some(alias) = alias {
        return Some(alias.to_string());
    }
    if DOM_EVENTS.contains(&joined.as_str()) {
        return Some(joined);
    }
    crate::error::closest(&joined, DOM_EVENTS.iter().copied())
}

/// Elements that have a value someone types or picks.
pub(super) const FORM_CONTROLS: &[&str] = &["input", "textarea", "select"];

/// Events of a video or an audio whose handler can take a parameter: the time it is at (`timeupdate`,
/// `seeking`, `seeked`), how long it is (`durationchange`, `loadedmetadata`), its volume
/// (`volumechange`), its speed (`ratechange`), how far it has loaded (`progress`), or what went
/// wrong (`error`).
pub const MEDIA_VALUE_EVENTS: &[&str] = &[
    "timeupdate", "seeking", "seeked", "durationchange", "loadedmetadata", "volumechange", "ratechange",
    "progress", "error",
];

/// Whether `on_<event>` on `tag` gives its handler a value: what was typed or picked, a key, the
/// files dropped, how far an element is scrolled, a media element's time, length, volume, speed,
/// what has loaded or what went wrong, or a loaded image's size.
pub(super) fn gives_value(event: &str, tag: &str) -> bool {
    VALUE_EVENTS.contains(&event)
        || event == "scroll"
        || (matches!(tag, "video" | "audio") && MEDIA_VALUE_EVENTS.contains(&event))
        || (tag == "img" && event == "load")
}

/// Attribute names that are not children, classes or handlers.
pub(super) const PASSTHROUGH_ATTRS: &[&str] = &[
    "placeholder", "type", "value", "href", "src", "alt", "id", "name", "disabled", "checked",
    "rows", "cols", "target", "rel", "for_", "aria_label", "min", "max", "step", "required",
    "selected", "title", "role", "maxlength", "autocomplete", "autofocus", "tabindex", "colspan",
    "rowspan", "scope", "style", "width", "height",
    // File inputs: `input(type="file", accept="image/*", multiple=True)`.
    "accept", "multiple", "capture",
    // Forms on phones and keyboards: the keyboard to show, what the Enter key says, checks the
    // browser makes, and fields that can be read but not changed.
    "inputmode", "enterkeyhint", "pattern", "minlength", "readonly", "spellcheck",
    // Any element: hidden, editable, draggable, its language and direction, a disclosure's state.
    "hidden", "contenteditable", "draggable", "lang", "dir", "open",
    // Links and images: a download's file name, lazy loading, and responsive images.
    "download", "loading", "decoding", "srcset", "sizes", "media",
    // Video, audio and their tracks.
    "controls", "autoplay", "muted", "loop", "playsinline", "poster", "preload", "kind", "srclang",
    "label", "default",
    // Frames: what an embedded page may do.
    "allow", "allowfullscreen", "sandbox", "referrerpolicy",
    // Dates, quotes, lists, meters and columns.
    "datetime", "cite", "start", "reversed", "low", "high", "optimum", "span",
    // SVG, for icons and charts: `svg(view_box="0 0 24 24", children=[path(d="M5 12h14")])`.
    "view_box", "d", "fill", "stroke", "stroke_width", "stroke_linecap", "stroke_linejoin", "cx",
    "cy", "r", "x", "y", "x1", "y1", "x2", "y2", "rx", "ry", "dx", "dy", "points", "transform",
    "opacity", "fill_opacity", "fill_rule", "clip_rule", "stroke_opacity", "stroke_dasharray",
    "stroke_dashoffset", "stroke_miterlimit", "text_anchor", "dominant_baseline", "font_size",
    "font_family", "font_weight", "offset", "stop_color", "stop_opacity", "gradient_units",
    "gradient_transform", "preserve_aspect_ratio", "path_length", "vector_effect", "clip_path",
    // Images from another site, and which to load first.
    "crossorigin", "fetchpriority",
    // Image maps: the map an image uses, and each area's shape.
    "usemap", "coords", "shape",
    // SVG pictures, reuse, masks, patterns and markers.
    "mask", "mask_units", "mask_content_units", "pattern_units", "pattern_content_units",
    "pattern_transform", "marker_width", "marker_height", "marker_units", "ref_x", "ref_y", "orient",
    "marker_start", "marker_mid", "marker_end", "start_offset", "method", "spacing", "side",
    // SVG filters: `in_` because `in` is Python's.
    "filter", "filter_units", "primitive_units", "in_", "in2", "result", "std_deviation", "mode",
    "operator", "values", "flood_color", "flood_opacity", "base_frequency", "num_octaves", "seed",
    "stitch_tiles", "scale", "x_channel_selector", "y_channel_selector", "radius", "k1", "k2", "k3",
    "k4", "color_interpolation_filters",
];

/// SVG attributes written in camel case, by their Python name. The rest of the `_`-names are
/// written with `-` (`stroke_width` is `stroke-width`).
pub(super) const CAMEL_ATTRS: &[(&str, &str)] = &[
    ("view_box", "viewBox"),
    ("gradient_units", "gradientUnits"),
    ("gradient_transform", "gradientTransform"),
    ("preserve_aspect_ratio", "preserveAspectRatio"),
    ("path_length", "pathLength"),
    ("mask_units", "maskUnits"),
    ("mask_content_units", "maskContentUnits"),
    ("pattern_units", "patternUnits"),
    ("pattern_content_units", "patternContentUnits"),
    ("pattern_transform", "patternTransform"),
    ("marker_width", "markerWidth"),
    ("marker_height", "markerHeight"),
    ("marker_units", "markerUnits"),
    ("ref_x", "refX"),
    ("ref_y", "refY"),
    ("start_offset", "startOffset"),
    ("filter_units", "filterUnits"),
    ("primitive_units", "primitiveUnits"),
    ("std_deviation", "stdDeviation"),
    ("base_frequency", "baseFrequency"),
    ("num_octaves", "numOctaves"),
    ("stitch_tiles", "stitchTiles"),
    ("x_channel_selector", "xChannelSelector"),
    ("y_channel_selector", "yChannelSelector"),
];

/// Attributes whose value is the word `true` or `false`, not there or not: `draggable=False`
/// stops an image being dragged, which leaving the attribute off would not.
pub const ENUMERATED_ATTRS: &[&str] = &["draggable", "contenteditable", "spellcheck"];

/// What a video or an audio is doing, set from state: `paused`, where it is (`current_time`, in
/// seconds), its `volume` from 0 to 1, and its speed (`playback_rate`). These are properties, not
/// attributes, so each is set by the runtime, once the element's sources are in.
pub const MEDIA_PROPS: &[&str] = &["paused", "current_time", "volume", "playback_rate"];

/// Attributes that hold an address, by element: checked for `javascript:`, and put under the
/// app's folder when they start with `/`.
pub fn is_url_attr(tag: &str, attr: &str) -> bool {
    matches!(
        (tag, attr),
        ("a", "href")
            | ("img" | "video" | "audio" | "source" | "track" | "iframe", "src")
            | ("video", "poster")
            | ("blockquote" | "ins" | "del_" | "q", "cite")
            | ("area", "href")
            | ("image" | "use", "href")
    )
}

/// Builtins callable from a view.
pub(super) const BUILTINS: &[&str] = &["len", "list", "reversed", "sorted"];

/// Python builtins we do not support yet. Named so a call to one is reported
/// as an unsupported function, not as an unknown HTML element.
pub(super) const OTHER_PYTHON_BUILTINS: &[&str] = &[
    "filter", "isinstance", "map", "set", "tuple",
];

/// Python builtins spidder does not have, named so a call to one is
/// reported as one. An app may still name its own functions so.
pub(super) const UNSUPPORTED_BUILTINS: &[&str] = &[
    "callable", "id", "setattr", "delattr", "frozenset", "ascii",
    "vars", "dir", "slice", "bytes", "bytearray", "complex", "memoryview", "open", "exec", "eval", "compile",
    "globals", "locals", "super", "object", "property", "staticmethod", "classmethod", "aiter",
    "anext", "breakpoint", "help",
];

/// Builtins an app's own function, constant or local of the same name
/// comes before: they came after apps could take their names.
pub(super) const YIELDING_BUILTINS: &[&str] =
    &["divmod", "chr", "ord", "hex", "oct", "bin", "pow", "repr", "format", "dict", "print", "iter", "next", "type", "hash", "getattr", "hasattr", "issubclass", "theme", "theme_choice", "set_theme"];

/// More builtins: (Python name, runtime function, fewest and most
/// arguments). Each behaves as CPython's does.
pub(super) const FUNCTIONS: &[(&str, &str, usize, usize)] = &[
    ("range", "pyRange", 1, 3),
    ("iter", "pyIter", 1, 1),
    ("next", "pyNext", 1, 2),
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
    ("divmod", "pyDivmod", 2, 2),
    ("chr", "pyChr", 1, 1),
    ("ord", "pyOrd", 1, 1),
    ("hex", "pyHex", 1, 1),
    ("oct", "pyOct", 1, 1),
    ("bin", "pyBin", 1, 1),
    ("pow", "pyPowMod", 2, 3),
    ("repr", "pyRepr", 1, 1),
    ("format", "pyFormatBuiltin", 1, 2),
    ("type", "pyType", 1, 1),
    ("hash", "pyHash", 1, 1),
    ("getattr", "pyGetattr", 2, 3),
    ("hasattr", "pyHasattr", 2, 2),
    ("issubclass", "pyIssubclass", 2, 2),
    // Not Python builtins: imported from spidder. `merge_classes` is for
    // `className=` props, `preview` shows a picked file in an `img`,
    // `theme` is "light" or "dark", `theme_choice` what the visitor chose
    // ("auto" too), and `set_theme` changes it.
    ("merge_classes", "mergeClasses", 1, 2),
    ("preview", "preview", 1, 1),
    ("theme", "theme", 0, 0),
    ("theme_choice", "themeChoice", 0, 0),
    ("set_theme", "setTheme", 1, 1),
];

/// Keyword arguments a builtin or method takes, by position: `round(x,
/// ndigits=2)` is `round(x, 2)`. A position a call leaves out before one it
/// gives is `None`, which these take as their default.
pub(super) const KEYWORDS: &[(&str, &[&str])] = &[
    ("round", &["number", "ndigits"]),
    ("enumerate", &["iterable", "start"]),
    ("sum", &["", "start"]),
    ("pow", &["base", "exp", "mod"]),
    (".split", &["sep", "maxsplit"]),
    (".rsplit", &["sep", "maxsplit"]),
    (".splitlines", &["keepends"]),
];

/// A parameter's default, when the call leaves it out.
#[derive(Debug, Clone, Copy)]
pub(super) enum ParamDefault {
    Str(&'static str),
    False,
    True,
    /// Left out altogether, where `None` means something else:
    /// `reduce(f, items)` against `reduce(f, items, None)`.
    Missing,
    /// `None`, which the runtime function takes as "not given".
    None,
    /// A number, as source text: `1e-09`.
    Num(&'static str),
}

/// A function from Python's standard library that a file can import.
pub(super) struct LibraryFunction {
    pub module: &'static str,
    pub name: &'static str,
    /// The runtime function that does what Python's does.
    pub runtime: &'static str,
    /// Its parameters, in order: a name, and a default unless it is required.
    pub params: &'static [(&'static str, Option<ParamDefault>)],
    /// How many of them can be given by position; the rest only by name,
    /// as after `*` in Python: `isclose(a, b, *, rel_tol=1e-09)`.
    pub positional: usize,
    /// Whether it takes any number of arguments, by position only, as
    /// `gcd(*integers)` does; `params` is then empty.
    pub variadic: bool,
}

impl LibraryFunction {
    const fn new(
        module: &'static str,
        name: &'static str,
        runtime: &'static str,
        params: &'static [(&'static str, Option<ParamDefault>)],
    ) -> Self {
        Self { module, name, runtime, params, positional: params.len(), variadic: false }
    }

    const fn math(name: &'static str, runtime: &'static str, params: &'static [(&'static str, Option<ParamDefault>)]) -> Self {
        Self::new("math", name, runtime, params)
    }

    const fn random(name: &'static str, runtime: &'static str, params: &'static [(&'static str, Option<ParamDefault>)]) -> Self {
        Self::new("random", name, runtime, params)
    }

    /// Only the first `count` parameters by position.
    const fn positional(self, count: usize) -> Self {
        Self { positional: count, ..self }
    }

    const fn variadic(self) -> Self {
        Self { variadic: true, ..self }
    }
}

const X: &[(&str, Option<ParamDefault>)] = &[("x", None)];
const DATA: &[(&str, Option<ParamDefault>)] = &[("data", None)];
const RE_SEARCH: &[(&str, Option<ParamDefault>)] = &[("pattern", None), ("string", None), ("flags", Some(ParamDefault::Num("0")))];
const RE_SUB: &[(&str, Option<ParamDefault>)] = &[
    ("pattern", None),
    ("repl", None),
    ("string", None),
    ("count", Some(ParamDefault::Num("0"))),
    ("flags", Some(ParamDefault::Num("0"))),
];
const XY: &[(&str, Option<ParamDefault>)] = &[("x", None), ("y", None)];

/// Python's own functions that spidder compiles, from the modules that
/// define them: `from urllib.parse import quote`. Each gives CPython's answer.
pub(super) const LIBRARY: &[LibraryFunction] = &[
    // Only as `with suppress(...):`, which statements.rs reads.
    LibraryFunction::new("contextlib", "suppress", "pySuppress", &[]),
    LibraryFunction::new("urllib.parse", "quote", "pyQuote", &[("string", None), ("safe", Some(ParamDefault::Str("/")))]),
    LibraryFunction::new("urllib.parse", "quote_plus", "pyQuotePlus", &[("string", None), ("safe", Some(ParamDefault::Str("")))]),
    LibraryFunction::new(
        "urllib.parse",
        "urlencode",
        "pyUrlencode",
        &[("query", None), ("doseq", Some(ParamDefault::False)), ("safe", Some(ParamDefault::Str("")))],
    ),
    // `math`: numbers and their rounding.
    LibraryFunction::math("ceil", "pyMathCeil", X),
    LibraryFunction::math("floor", "pyMathFloor", X),
    LibraryFunction::math("trunc", "pyMathTrunc", X),
    LibraryFunction::math("fabs", "pyMathFabs", X),
    LibraryFunction::math("copysign", "pyMathCopysign", XY),
    LibraryFunction::math("fmod", "pyMathFmod", XY),
    LibraryFunction::math("isfinite", "pyMathIsfinite", X),
    LibraryFunction::math("isinf", "pyMathIsinf", X),
    LibraryFunction::math("isnan", "pyMathIsnan", X),
    LibraryFunction::math(
        "isclose",
        "pyMathIsclose",
        &[("a", None), ("b", None), ("rel_tol", Some(ParamDefault::Num("1e-09"))), ("abs_tol", Some(ParamDefault::Num("0.0")))],
    )
    .positional(2),
    // Whole numbers.
    LibraryFunction::math("gcd", "pyMathGcd", &[]).variadic(),
    LibraryFunction::math("lcm", "pyMathLcm", &[]).variadic(),
    LibraryFunction::math("factorial", "pyMathFactorial", &[("n", None)]),
    LibraryFunction::math("comb", "pyMathComb", &[("n", None), ("k", None)]),
    LibraryFunction::math("perm", "pyMathPerm", &[("n", None), ("k", Some(ParamDefault::None))]),
    LibraryFunction::math("isqrt", "pyMathIsqrt", &[("n", None)]),
    LibraryFunction::math("prod", "pyMathProd", &[("iterable", None), ("start", Some(ParamDefault::Num("1")))]).positional(1),
    // Distances.
    LibraryFunction::math("hypot", "pyMathHypot", &[]).variadic(),
    LibraryFunction::math("dist", "pyMathDist", &[("p", None), ("q", None)]),
    // Powers and logarithms.
    LibraryFunction::math("sqrt", "pyMathSqrt", X),
    LibraryFunction::math("cbrt", "pyMathCbrt", X),
    LibraryFunction::math("exp", "pyMathExp", X),
    LibraryFunction::math("exp2", "pyMathExp2", X),
    LibraryFunction::math("expm1", "pyMathExpm1", X),
    LibraryFunction::math("log", "pyMathLog", &[("x", None), ("base", Some(ParamDefault::None))]),
    LibraryFunction::math("log2", "pyMathLog2", X),
    LibraryFunction::math("log10", "pyMathLog10", X),
    LibraryFunction::math("log1p", "pyMathLog1p", X),
    LibraryFunction::math("pow", "pyMathPow", XY),
    // Angles.
    LibraryFunction::math("sin", "pyMathSin", X),
    LibraryFunction::math("cos", "pyMathCos", X),
    LibraryFunction::math("tan", "pyMathTan", X),
    LibraryFunction::math("asin", "pyMathAsin", X),
    LibraryFunction::math("acos", "pyMathAcos", X),
    LibraryFunction::math("atan", "pyMathAtan", X),
    LibraryFunction::math("atan2", "pyMathAtan2", &[("y", None), ("x", None)]),
    LibraryFunction::math("sinh", "pyMathSinh", X),
    LibraryFunction::math("cosh", "pyMathCosh", X),
    LibraryFunction::math("tanh", "pyMathTanh", X),
    LibraryFunction::math("asinh", "pyMathAsinh", X),
    LibraryFunction::math("acosh", "pyMathAcosh", X),
    LibraryFunction::math("atanh", "pyMathAtanh", X),
    LibraryFunction::math("degrees", "pyMathDegrees", X),
    LibraryFunction::math("radians", "pyMathRadians", X),
    LibraryFunction::math("fsum", "pyMathFsum", &[("seq", None)]),
    // `random`: CPython's generator and algorithms, so a seed gives CPython's numbers.
    LibraryFunction::random("random", "pyRandomRandom", &[]),
    LibraryFunction::random("uniform", "pyRandomUniform", &[("a", None), ("b", None)]),
    LibraryFunction::random("randint", "pyRandomRandint", &[("a", None), ("b", None)]),
    LibraryFunction::random(
        "randrange",
        "pyRandomRandrange",
        &[("start", None), ("stop", Some(ParamDefault::None)), ("step", Some(ParamDefault::None))],
    ),
    LibraryFunction::random("choice", "pyRandomChoice", &[("seq", None)]),
    LibraryFunction::random(
        "choices",
        "pyRandomChoices",
        &[
            ("population", None),
            ("weights", Some(ParamDefault::None)),
            ("cum_weights", Some(ParamDefault::None)),
            ("k", Some(ParamDefault::Num("1"))),
        ],
    )
    .positional(2),
    LibraryFunction::random("sample", "pyRandomSample", &[("population", None), ("k", None), ("counts", Some(ParamDefault::None))])
        .positional(2),
    // In place: only as a line of its own, on a list the helper made.
    LibraryFunction::random("shuffle", "pyRandomShuffle", X),
    LibraryFunction::random("seed", "pyRandomSeed", &[("a", Some(ParamDefault::None))]),
    LibraryFunction::random("getrandbits", "pyRandomGetrandbits", &[("k", None)]),
    // `json`: what CPython writes and reads, to the character.
    LibraryFunction::new(
        "json",
        "dumps",
        "pyJsonDumps",
        &[
            ("obj", None),
            ("skipkeys", Some(ParamDefault::False)),
            ("ensure_ascii", Some(ParamDefault::True)),
            ("allow_nan", Some(ParamDefault::True)),
            ("indent", Some(ParamDefault::None)),
            ("separators", Some(ParamDefault::None)),
            ("sort_keys", Some(ParamDefault::False)),
        ],
    )
    .positional(1),
    LibraryFunction::new("json", "loads", "pyJsonLoads", &[("s", None)]),
    // `datetime`: its classes, then their class methods, by `class.method`.
    LibraryFunction::new("datetime", "date", "pyDtDate", &[("year", None), ("month", None), ("day", None)]),
    LibraryFunction::new(
        "datetime",
        "datetime",
        "pyDtDatetime",
        &[
            ("year", None),
            ("month", None),
            ("day", None),
            ("hour", Some(ParamDefault::Num("0"))),
            ("minute", Some(ParamDefault::Num("0"))),
            ("second", Some(ParamDefault::Num("0"))),
            ("microsecond", Some(ParamDefault::Num("0"))),
            ("tzinfo", Some(ParamDefault::None)),
            ("fold", Some(ParamDefault::Num("0"))),
        ],
    )
    .positional(8),
    LibraryFunction::new(
        "datetime",
        "time",
        "pyDtTime",
        &[
            ("hour", Some(ParamDefault::Num("0"))),
            ("minute", Some(ParamDefault::Num("0"))),
            ("second", Some(ParamDefault::Num("0"))),
            ("microsecond", Some(ParamDefault::Num("0"))),
            ("tzinfo", Some(ParamDefault::None)),
        ],
    ),
    LibraryFunction::new(
        "datetime",
        "timedelta",
        "pyDtTimedelta",
        &[
            ("days", Some(ParamDefault::Num("0"))),
            ("seconds", Some(ParamDefault::Num("0"))),
            ("microseconds", Some(ParamDefault::Num("0"))),
            ("milliseconds", Some(ParamDefault::Num("0"))),
            ("minutes", Some(ParamDefault::Num("0"))),
            ("hours", Some(ParamDefault::Num("0"))),
            ("weeks", Some(ParamDefault::Num("0"))),
        ],
    ),
    LibraryFunction::new("datetime", "timezone", "pyDtTimezone", &[("offset", None), ("name", Some(ParamDefault::None))]),
    LibraryFunction::new("datetime", "date.today", "pyDtToday", &[]),
    LibraryFunction::new("datetime", "date.fromisoformat", "pyDtDateFromisoformat", &[("date_string", None)]),
    LibraryFunction::new("datetime", "date.fromtimestamp", "pyDtDateFromtimestamp", &[("timestamp", None)]),
    LibraryFunction::new("datetime", "date.fromordinal", "pyDtFromordinal", &[("n", None)]),
    LibraryFunction::new("datetime", "datetime.now", "pyDtNow", &[("tz", Some(ParamDefault::None))]),
    LibraryFunction::new("datetime", "datetime.today", "pyDtDatetimeToday", &[]),
    LibraryFunction::new("datetime", "datetime.fromisoformat", "pyDtFromisoformat", &[("date_string", None)]),
    LibraryFunction::new("datetime", "datetime.fromtimestamp", "pyDtFromtimestamp", &[("timestamp", None), ("tz", Some(ParamDefault::None))]),
    LibraryFunction::new("datetime", "datetime.strptime", "pyDtStrptime", &[("date_string", None), ("format", None)]),
    LibraryFunction::new("datetime", "datetime.combine", "pyDtCombine", &[("date", None), ("time", None)]),
    LibraryFunction::new("datetime", "time.fromisoformat", "pyDtTimeFromisoformat", &[("time_string", None)]),
    // `itertools` and `functools.reduce`: lists where CPython gives iterators.
    LibraryFunction::new("itertools", "chain", "pyItChain", &[]).variadic(),
    LibraryFunction::new("itertools", "chain.from_iterable", "pyItChainFromIterable", &[("iterable", None)]),
    LibraryFunction::new(
        "itertools",
        "accumulate",
        "pyItAccumulate",
        &[("iterable", None), ("func", Some(ParamDefault::None)), ("initial", Some(ParamDefault::None))],
    )
    .positional(2),
    LibraryFunction::new("itertools", "groupby", "pyItGroupby", &[("iterable", None), ("key", Some(ParamDefault::None))]),
    LibraryFunction::new("itertools", "combinations", "pyItCombinations", &[("iterable", None), ("r", None)]),
    LibraryFunction::new(
        "itertools",
        "combinations_with_replacement",
        "pyItCombinationsWithReplacement",
        &[("iterable", None), ("r", None)],
    ),
    LibraryFunction::new("itertools", "permutations", "pyItPermutations", &[("iterable", None), ("r", Some(ParamDefault::None))]),
    LibraryFunction::new("itertools", "product", "pyItProduct", &[("repeat", Some(ParamDefault::Num("1")))]).variadic(),
    LibraryFunction::new(
        "itertools",
        "islice",
        "pyItIslice",
        &[("iterable", None), ("start", None), ("stop", Some(ParamDefault::Missing)), ("step", Some(ParamDefault::None))],
    ),
    LibraryFunction::new("itertools", "zip_longest", "pyItZipLongest", &[("fillvalue", Some(ParamDefault::None))]).variadic(),
    LibraryFunction::new("itertools", "pairwise", "pyItPairwise", &[("iterable", None)]),
    LibraryFunction::new("itertools", "batched", "pyItBatched", &[("iterable", None), ("n", None), ("strict", Some(ParamDefault::False))])
        .positional(2),
    LibraryFunction::new("itertools", "compress", "pyItCompress", &[("data", None), ("selectors", None)]),
    LibraryFunction::new("itertools", "takewhile", "pyItTakewhile", &[("predicate", None), ("iterable", None)]),
    LibraryFunction::new("itertools", "dropwhile", "pyItDropwhile", &[("predicate", None), ("iterable", None)]),
    LibraryFunction::new("itertools", "filterfalse", "pyItFilterfalse", &[("predicate", None), ("iterable", None)]),
    LibraryFunction::new("itertools", "repeat", "pyItRepeat", &[("object", None), ("times", None)]),
    LibraryFunction::new(
        "functools",
        "reduce",
        "pyFtReduce",
        &[("function", None), ("iterable", None), ("initial", Some(ParamDefault::Missing))],
    ),
    // `statistics`: exact fractions, rounded once, as CPython's.
    LibraryFunction::new("statistics", "mean", "pyStatMean", DATA),
    LibraryFunction::new("statistics", "fmean", "pyStatFmean", &[("data", None), ("weights", Some(ParamDefault::None))]),
    LibraryFunction::new("statistics", "geometric_mean", "pyStatGeometricMean", DATA),
    LibraryFunction::new("statistics", "harmonic_mean", "pyStatHarmonicMean", &[("data", None), ("weights", Some(ParamDefault::None))]),
    LibraryFunction::new("statistics", "median", "pyStatMedian", DATA),
    LibraryFunction::new("statistics", "median_low", "pyStatMedianLow", DATA),
    LibraryFunction::new("statistics", "median_high", "pyStatMedianHigh", DATA),
    LibraryFunction::new("statistics", "median_grouped", "pyStatMedianGrouped", &[("data", None), ("interval", Some(ParamDefault::Num("1.0")))]),
    LibraryFunction::new("statistics", "mode", "pyStatMode", DATA),
    LibraryFunction::new("statistics", "multimode", "pyStatMultimode", DATA),
    LibraryFunction::new("statistics", "variance", "pyStatVariance", &[("data", None), ("xbar", Some(ParamDefault::None))]),
    LibraryFunction::new("statistics", "pvariance", "pyStatPvariance", &[("data", None), ("mu", Some(ParamDefault::None))]),
    LibraryFunction::new("statistics", "stdev", "pyStatStdev", &[("data", None), ("xbar", Some(ParamDefault::None))]),
    LibraryFunction::new("statistics", "pstdev", "pyStatPstdev", &[("data", None), ("mu", Some(ParamDefault::None))]),
    LibraryFunction::new("statistics", "covariance", "pyStatCovariance", &[("x", None), ("y", None)]),
    LibraryFunction::new("statistics", "correlation", "pyStatCorrelation", &[("x", None), ("y", None), ("method", Some(ParamDefault::Str("linear")))])
        .positional(2),
    LibraryFunction::new(
        "statistics",
        "linear_regression",
        "pyStatLinearRegression",
        &[("x", None), ("y", None), ("proportional", Some(ParamDefault::False))],
    )
    .positional(2),
    LibraryFunction::new(
        "statistics",
        "quantiles",
        "pyStatQuantiles",
        &[("data", None), ("n", Some(ParamDefault::Num("4"))), ("method", Some(ParamDefault::Str("exclusive")))],
    )
    .positional(1),
    // `re`: Python's patterns, as JavaScript regexes that match what they match.
    LibraryFunction::new("re", "compile", "pyReCompile", &[("pattern", None), ("flags", Some(ParamDefault::Num("0")))]),
    LibraryFunction::new("re", "search", "pyReSearch", RE_SEARCH),
    LibraryFunction::new("re", "match", "pyReMatch", RE_SEARCH),
    LibraryFunction::new("re", "fullmatch", "pyReFullmatch", RE_SEARCH),
    LibraryFunction::new("re", "findall", "pyReFindall", RE_SEARCH),
    LibraryFunction::new("re", "finditer", "pyReFinditer", RE_SEARCH),
    LibraryFunction::new("re", "sub", "pyReSub", RE_SUB),
    LibraryFunction::new("re", "subn", "pyReSubn", RE_SUB),
    LibraryFunction::new(
        "re",
        "split",
        "pyReSplit",
        &[("pattern", None), ("string", None), ("maxsplit", Some(ParamDefault::Num("0"))), ("flags", Some(ParamDefault::Num("0")))],
    ),
    LibraryFunction::new("re", "escape", "pyReEscape", &[("pattern", None)]),
    // `string`.
    LibraryFunction::new("string", "capwords", "pyStringCapwords", &[("s", None), ("sep", Some(ParamDefault::None))]),
    // `collections`: dicts with Python's answer for a missing key.
    LibraryFunction::new("collections", "Counter", "pyColCounter", &[("iterable", Some(ParamDefault::None))]),
    LibraryFunction::new(
        "collections",
        "defaultdict",
        "pyColDefaultdict",
        &[("default_factory", Some(ParamDefault::None)), ("mapping", Some(ParamDefault::None))],
    ),
    // A list that adds and takes at either end.
    LibraryFunction::new("collections", "deque", "pyColDeque", &[("iterable", Some(ParamDefault::None)), ("maxlen", Some(ParamDefault::None))]),
    // Only as `Point = namedtuple("Point", "x y")` at the top of a file, which classes.rs reads.
    LibraryFunction::new("collections", "namedtuple", "pyNamedtuple", &[]),
    // Only as a call, `partial(save, row)`, read as the lambda it stands for.
    LibraryFunction::new("functools", "partial", "pyFtPartial", &[]).variadic(),
    // `statistics.NormalDist`: a normal distribution, as CPython's.
    LibraryFunction::new(
        "statistics",
        "NormalDist",
        "pyStatNormalDist",
        &[("mu", Some(ParamDefault::Num("0.0"))), ("sigma", Some(ParamDefault::Num("1.0")))],
    ),
    LibraryFunction::new("statistics", "NormalDist.from_samples", "pyStatNormalDistFromSamples", DATA),
    // `time`: the clock.
    LibraryFunction::new("time", "time", "pyTimeTime", &[]),
    LibraryFunction::new("time", "monotonic", "pyTimeMonotonic", &[]),
    LibraryFunction::new("time", "perf_counter", "pyTimeMonotonic", &[]),
    LibraryFunction::new("time", "monotonic_ns", "pyTimeMonotonicNs", &[]),
    LibraryFunction::new("time", "perf_counter_ns", "pyTimeMonotonicNs", &[]),
    LibraryFunction::new("time", "strftime", "pyTimeStrftime", &[("format", None)]),
    // `uuid`.
    LibraryFunction::new("uuid", "UUID", "pyUuid", &[("hex", None)]),
    LibraryFunction::new("uuid", "uuid4", "pyUuid4", &[]),
    LibraryFunction::new("uuid", "uuid5", "pyUuid5", &[("namespace", None), ("name", None)]),
    // `zoneinfo`: a time zone by its name, for datetimes.
    LibraryFunction::new("zoneinfo", "ZoneInfo", "pyZoneInfo", &[("key", None)]),
];

/// The classes of the standard library that spidder compiles, whose class
/// methods and values are reached through them: `date.today()`, `timezone.utc`.
pub(super) const LIBRARY_CLASSES: &[(&str, &str)] = &[
    ("datetime", "date"),
    ("datetime", "datetime"),
    ("datetime", "time"),
    ("datetime", "timedelta"),
    ("datetime", "timezone"),
    ("itertools", "chain"),
    ("statistics", "NormalDist"),
];

/// The parameters of standard-library functions that take a function, with
/// how many arguments it is given, and whether `None` may stand for it.
pub(super) const FUNCTION_PARAMS: &[(&str, &str, usize, bool)] = &[
    ("pyItAccumulate", "func", 2, true),
    ("pyItGroupby", "key", 1, true),
    ("pyItTakewhile", "predicate", 1, false),
    ("pyItDropwhile", "predicate", 1, false),
    ("pyItFilterfalse", "predicate", 1, true),
    ("pyFtReduce", "function", 2, false),
];

/// Methods of the standard library's records, called through `pyMethod`:
/// a date's `strftime`, a timedelta's `total_seconds`.
pub(super) const LIBRARY_METHODS: &[&str] = &[
    "isoformat", "strftime", "weekday", "isoweekday", "toordinal", "ctime", "replace", "date", "time", "timetz",
    "timestamp", "utcoffset", "tzname", "dst", "astimezone", "total_seconds", "most_common", "total", "elements",
    // A compiled pattern's, and a match's.
    "search", "match", "fullmatch", "findall", "finditer", "sub", "subn", "group", "groups", "groupdict", "start", "end",
    "span", "expand",
    // A deque's own, and a NormalDist's.
    "appendleft", "popleft", "extendleft", "rotate", "pdf", "cdf", "inv_cdf", "overlap", "zscore", "quantiles", "samples",
];

/// A value from Python's standard library: `from math import pi`.
pub(super) struct LibraryConstant {
    pub module: &'static str,
    pub name: &'static str,
    /// Its value: a number, as source text, or a float such as `inf`, made
    /// with `float()`, as JavaScript writes those differently.
    pub value: ConstantValue,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum ConstantValue {
    Num(&'static str),
    Float(&'static str),
    /// An exception type, named in `except`, by the name the runtime gives
    /// it: `json.JSONDecodeError`, and `re.error`, which is a `PatternError`.
    Error(&'static str),
    /// A value a runtime function gives: `timezone.utc`.
    Call(&'static str),
    /// A str: `string.digits`.
    Str(&'static str),
}

pub(super) const LIBRARY_CONSTANTS: &[LibraryConstant] = &[
    LibraryConstant { module: "math", name: "pi", value: ConstantValue::Num("3.141592653589793") },
    LibraryConstant { module: "math", name: "e", value: ConstantValue::Num("2.718281828459045") },
    LibraryConstant { module: "math", name: "tau", value: ConstantValue::Num("6.283185307179586") },
    LibraryConstant { module: "math", name: "inf", value: ConstantValue::Float("inf") },
    LibraryConstant { module: "math", name: "nan", value: ConstantValue::Float("nan") },
    LibraryConstant { module: "json", name: "JSONDecodeError", value: ConstantValue::Error("JSONDecodeError") },
    LibraryConstant { module: "datetime", name: "timezone.utc", value: ConstantValue::Call("pyDtUtc") },
    LibraryConstant { module: "datetime", name: "UTC", value: ConstantValue::Call("pyDtUtc") },
    LibraryConstant { module: "datetime", name: "MINYEAR", value: ConstantValue::Num("1") },
    LibraryConstant { module: "datetime", name: "MAXYEAR", value: ConstantValue::Num("9999") },
    LibraryConstant { module: "statistics", name: "StatisticsError", value: ConstantValue::Error("StatisticsError") },
    LibraryConstant { module: "re", name: "error", value: ConstantValue::Error("PatternError") },
    LibraryConstant { module: "uuid", name: "NAMESPACE_DNS", value: ConstantValue::Call("pyUuidNamespaceDns") },
    LibraryConstant { module: "uuid", name: "NAMESPACE_URL", value: ConstantValue::Call("pyUuidNamespaceUrl") },
    LibraryConstant { module: "uuid", name: "NAMESPACE_OID", value: ConstantValue::Call("pyUuidNamespaceOid") },
    LibraryConstant { module: "uuid", name: "NAMESPACE_X500", value: ConstantValue::Call("pyUuidNamespaceX500") },
    LibraryConstant { module: "zoneinfo", name: "ZoneInfoNotFoundError", value: ConstantValue::Error("ZoneInfoNotFoundError") },
    LibraryConstant { module: "re", name: "PatternError", value: ConstantValue::Error("PatternError") },
    LibraryConstant { module: "re", name: "NOFLAG", value: ConstantValue::Num("0") },
    LibraryConstant { module: "re", name: "I", value: ConstantValue::Num("2") },
    LibraryConstant { module: "re", name: "IGNORECASE", value: ConstantValue::Num("2") },
    LibraryConstant { module: "re", name: "L", value: ConstantValue::Num("4") },
    LibraryConstant { module: "re", name: "LOCALE", value: ConstantValue::Num("4") },
    LibraryConstant { module: "re", name: "M", value: ConstantValue::Num("8") },
    LibraryConstant { module: "re", name: "MULTILINE", value: ConstantValue::Num("8") },
    LibraryConstant { module: "re", name: "S", value: ConstantValue::Num("16") },
    LibraryConstant { module: "re", name: "DOTALL", value: ConstantValue::Num("16") },
    LibraryConstant { module: "re", name: "U", value: ConstantValue::Num("32") },
    LibraryConstant { module: "re", name: "UNICODE", value: ConstantValue::Num("32") },
    LibraryConstant { module: "re", name: "X", value: ConstantValue::Num("64") },
    LibraryConstant { module: "re", name: "VERBOSE", value: ConstantValue::Num("64") },
    LibraryConstant { module: "re", name: "A", value: ConstantValue::Num("256") },
    LibraryConstant { module: "re", name: "ASCII", value: ConstantValue::Num("256") },
    LibraryConstant { module: "string", name: "ascii_lowercase", value: ConstantValue::Str("abcdefghijklmnopqrstuvwxyz") },
    LibraryConstant { module: "string", name: "ascii_uppercase", value: ConstantValue::Str("ABCDEFGHIJKLMNOPQRSTUVWXYZ") },
    LibraryConstant {
        module: "string",
        name: "ascii_letters",
        value: ConstantValue::Str("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"),
    },
    LibraryConstant { module: "string", name: "digits", value: ConstantValue::Str("0123456789") },
    LibraryConstant { module: "string", name: "hexdigits", value: ConstantValue::Str("0123456789abcdefABCDEF") },
    LibraryConstant { module: "string", name: "octdigits", value: ConstantValue::Str("01234567") },
    LibraryConstant { module: "string", name: "punctuation", value: ConstantValue::Str(r##"!"#$%&'()*+,-./:;<=>?@[\]^_`{|}~"##) },
    LibraryConstant { module: "string", name: "whitespace", value: ConstantValue::Str(" \t\n\r\x0b\x0c") },
    LibraryConstant {
        module: "string",
        name: "printable",
        value: ConstantValue::Str(
            "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~ \t\n\r\x0b\x0c",
        ),
    },
];

/// What a module of Python's standard library offers that spidder compiles:
/// its functions, then its constants.
pub(super) fn library_names(module: &str) -> impl Iterator<Item = &'static str> + '_ {
    LIBRARY
        .iter()
        .filter(move |function| function.module == module)
        .map(|function| function.name)
        .chain(LIBRARY_CONSTANTS.iter().filter(move |constant| constant.module == module).map(|constant| constant.name))
}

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
    ("find", "pyFind", 1, 3),
    ("rfind", "pyRfind", 1, 3),
    ("index", "pyIndex", 1, 3),
    ("rindex", "pyRindex", 1, 3),
    ("count", "pyCount", 1, 3),
    ("partition", "pyPartition", 1, 1),
    ("rpartition", "pyRpartition", 1, 1),
    ("rsplit", "pyRsplit", 0, 2),
    ("splitlines", "pySplitlines", 0, 1),
    ("removeprefix", "pyRemoveprefix", 1, 1),
    ("removesuffix", "pyRemovesuffix", 1, 1),
    ("isalpha", "pyIsalpha", 0, 0),
    ("isalnum", "pyIsalnum", 0, 0),
    ("isdecimal", "pyIsdecimal", 0, 0),
    ("isnumeric", "pyIsnumeric", 0, 0),
    ("isspace", "pyIsspace", 0, 0),
    ("isupper", "pyIsupper", 0, 0),
    ("islower", "pyIslower", 0, 0),
    ("istitle", "pyIstitle", 0, 0),
    ("swapcase", "pySwapcase", 0, 0),
    ("casefold", "pyCasefold", 0, 0),
    ("center", "pyCenter", 1, 2),
    ("ljust", "pyLjust", 1, 2),
    ("rjust", "pyRjust", 1, 2),
    ("copy", "pyCopy", 0, 0),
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
        "pyRange" | "pyEnumerate" | "pyZip" | "pySplit" | "pyKeys" | "pyValues" | "pyItems" | "pyRsplit"
        | "pySplitlines" => Kind::List,
        "pyMin" | "pyMax" | "pyGet" | "pyMinBy" | "pyMaxBy" | "pyCopy" | "pySetdefault" | "pyPop" | "pyDictPop"
        | "pyPowMod" => Kind::Unknown,
        "pyPartition" | "pyRpartition" | "pyDivmod" | "pyPopitem" => Kind::Tuple,
        "pyDict" => Kind::Dict,
        "pyPrint" => Kind::Scalar,
        "pyIter" | "pyNext" => Kind::Unknown,
        // A class, or a builtin type; an attribute's value.
        "pyType" | "pyClassValue" | "pyGetattr" | "pyEnumValue" | "pyEnumName" => Kind::Unknown,
        "sorted" => Kind::List,
        // `(a, b)` and `tuple(...)`.
        "tuple" | "pyTuple" => Kind::Tuple,
        "set" | "pySetOf" | "pyUnion" | "pyIntersection" | "pyDifference" | "pySymmetricDifference" => Kind::Set,
        // `isinstance(...)` is True or False.
        "pyIsinstance" => Kind::Scalar,
        "pyLt" | "pyLe" | "pyGt" | "pyGe" => Kind::Scalar,
        // A dataclass, a field of one, or a changed copy: any kind.
        "make" | "pyAttr" | "pyDataclassReplace" => Kind::Unknown,
        // `prod(["a"], start=2)` is `"aa"`: Python's `*` along a list.
        "pyMathProd" => Kind::Unknown,
        // A pick from a list: any kind.
        "pyRandomChoice" => Kind::Unknown,
        "pyRandomChoices" | "pyRandomSample" => Kind::List,
        // A JSON document is any kind of value.
        "pyJsonLoads" => Kind::Unknown,
        // A date, a timedelta, or what one of their methods gives.
        name if name.starts_with("pyDt") || name == "pyMethod" => Kind::Unknown,
        // A Counter or a defaultdict is a dict; a deque is its own kind of list.
        "pyColCounter" | "pyColDefaultdict" => Kind::Dict,
        "pyColDeque" => Kind::Unknown,
        // A UUID, a NormalDist and a time zone are records.
        "pyUuid" | "pyUuid4" | "pyUuid5" | "pyStatNormalDist" | "pyStatNormalDistFromSamples" | "pyZoneInfo" => Kind::Unknown,
        name if name.starts_with("pyUuidNamespace") => Kind::Unknown,
        // Every itertools function gives a list here.
        name if name.starts_with("pyIt") => Kind::List,
        "pyFtReduce" => Kind::Unknown,
        // Whatever the function a dict holds gives.
        "pyCall" => Kind::Unknown,
        // A list, a tuple, or one of the data's own values.
        "pyStatMultimode" | "pyStatQuantiles" => Kind::List,
        "pyStatLinearRegression" => Kind::Tuple,
        "pyStatMode" | "pyStatMedian" | "pyStatMedianLow" | "pyStatMedianHigh" => Kind::Unknown,
        "pyReFindall" | "pyReFinditer" | "pyReSplit" => Kind::List,
        "pyReSubn" => Kind::Tuple,
        // A match is a Match or None; a pattern is a Pattern.
        "pyReSearch" | "pyReMatch" | "pyReFullmatch" | "pyReCompile" => Kind::Unknown,
        "pyAsdict" | "pyDictFrom" | "pyDictOf" | "pyDictFromkeys" => Kind::Dict,
        // A comprehension of several `for` clauses, and items taken apart.
        "pyFlat" | "pyDestructureAll" => Kind::List,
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
            if FUNCTIONS.iter().any(|(python, ..)| *python == name.id.as_str()) || matches!(name.id.as_str(), "dict" | "print"))
}

/// Methods that change a list, dict or set in place.
pub(super) const MUTATORS: &[&str] = &[
    "append", "extend", "insert", "remove", "pop", "clear", "sort", "reverse", "update", "subtract",
    "setdefault", "popitem", "add", "discard", "appendleft", "popleft", "extendleft", "rotate",
];

/// Whether an assignment's right-hand side is a `state(...)` call.
/// spidder's lifetime functions, used as statements in a component body.
pub(super) const LIFECYCLE: &[&str] = &["on_mount", "on_cleanup", "every", "after"];

/// A dict's attributes, and a `Counter`'s and a `defaultdict`'s: its
/// methods, which may be read without calling them.
pub(super) const DICT_ATTRIBUTES: &[&str] = &[
    "keys", "values", "items", "get", "pop", "popitem", "setdefault", "update", "clear", "copy", "fromkeys",
    "most_common", "elements", "subtract", "total", "default_factory",
];

/// Functions that declare a request to send: (Python name, HTTP method).
/// `download` asks for a file, and saves what comes.
pub(super) const SENDERS: &[(&str, &str)] =
    &[("post", "POST"), ("put", "PUT"), ("patch", "PATCH"), ("delete", "DELETE"), ("download", "GET")];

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

/// `saved_state("name", "")`: the name it is kept under and the value it
/// starts at. The name is written out, so that what an app keeps can be read
/// in its code, and one made from data can't meet another by accident.
pub(super) fn saved_parts(call: &ast::ExprCall) -> Result<(String, &PyExpr), CompileError> {
    let at = call.range().start();
    let ([key, initial], true) = (&*call.arguments.args, call.arguments.keywords.is_empty()) else {
        return Err(CompileError::new(ErrorKind::SavedStateArgs, at));
    };
    match key {
        PyExpr::Starred(_) => Err(CompileError::new(ErrorKind::SavedStateArgs, at)),
        PyExpr::StringLiteral(text) if !text.value.is_empty() => Ok((text.value.to_string(), initial)),
        other => Err(CompileError::new(ErrorKind::SavedStateName, other.range().start())),
    }
}

/// Refuse a start the browser can't keep, `saved_state("tags", set())`, where
/// the kind is plain from the code. The runtime checks what is inside it.
pub(super) fn saved_kind(kind: Kind, initial: &PyExpr) -> Result<(), CompileError> {
    match kind {
        Kind::Set | Kind::Tuple => {
            Err(CompileError::new(ErrorKind::SavedStateKind { found: kind.describe() }, initial.range().start()))
        }
        _ => Ok(()),
    }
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
