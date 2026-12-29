//! `style={"color": "red", "padding": 16}`: styles as a dict, for an element
//! styled without Tailwind.
//!
//! A dict that never changes becomes CSS text here, written once like any
//! constant attribute, so it needs nothing of the runtime. Any other goes
//! through the runtime's `styleText`, which follows the same rules: the two
//! must agree (see `tests/browser/styles.html`).

use super::*;

/// The CSS properties for which a number says something without a unit:
/// `"opacity": 0.5`. For any other it is pixels: `"padding": 16`. The runtime
/// asks the browser instead, and `tests/browser/styles.html` checks that every
/// browser agrees with this list. SVG's `cx`, `r` and `x` are not in it: only
/// Chrome takes `"r": 5`, and `5px` is the same in all of them.
const UNITLESS: &[&str] = &[
    "-webkit-line-clamp", "animation", "animation-iteration-count", "aspect-ratio", "border-image",
    "border-image-outset", "border-image-slice", "border-image-width", "column-count", "columns", "fill-opacity",
    "flex", "flex-grow", "flex-line-count", "flex-shrink", "flood-opacity", "font-size-adjust", "font-weight",
    "grid-area", "grid-column", "grid-column-end", "grid-column-start", "grid-row", "grid-row-end", "grid-row-start",
    "hyphenate-limit-chars", "hyphenate-limit-lines", "initial-letter", "line-clamp", "line-height", "mask-border",
    "mask-border-outset", "mask-border-slice", "mask-border-width", "math-depth", "max-lines", "opacity", "order",
    "orphans", "reading-order", "scale", "shape-image-threshold", "stop-opacity", "stroke-dasharray",
    "stroke-dashoffset", "stroke-miterlimit", "stroke-opacity", "stroke-width", "tab-size", "widows", "z-index",
    "zoom",
];

impl Analyser<'_> {
    /// The value of `style=`: CSS text as it is, and a dict as CSS text.
    pub(super) fn style(&self, value: Expr) -> Expr {
        if let Expr::Dict(entries) = &value
            && let Some(text) = constant_style(entries)
        {
            return if text.is_empty() { Expr::None } else { Expr::Str(text) };
        }
        if self.never_a_dict(&value) { value } else { Expr::Call { function: "styleText".into(), args: vec![value] } }
    }

    /// Whether a value is a string, a number, a bool or `None` whatever
    /// happens. A state's first value says nothing of the ones it is set to,
    /// nor does an unhinted prop's default of the ones it is given.
    fn never_a_dict(&self, value: &Expr) -> bool {
        match value {
            Expr::SignalRead(_) => false,
            Expr::PropRead(name) => self.prop(name).is_some_and(|prop| prop.hint.is_some() && prop.kind == Kind::Scalar),
            Expr::Cond { then, otherwise, .. } => self.never_a_dict(then) && self.never_a_dict(otherwise),
            Expr::Logical { operands, .. } => operands.iter().all(|operand| self.never_a_dict(operand)),
            other => self.kind(other) == Kind::Scalar,
        }
    }
}

/// The CSS text of a dict of constants, or `None` when the runtime has to
/// make it: something in it changes, or a value could hold more than itself.
fn constant_style(entries: &[DictEntry]) -> Option<String> {
    let mut declarations = Vec::new();
    for entry in entries {
        let DictEntry::Pair(key, value) = entry else { return None };
        let name = css_name(key)?;
        let text = match value {
            Expr::None | Expr::Bool(_) => continue,
            Expr::Str(text) if text.trim().is_empty() => continue,
            Expr::Str(text) if stands_alone(text) => text.trim().to_string(),
            Expr::Num(number) => with_unit(&name, number)?,
            _ => return None,
        };
        declarations.push(format!("{name}: {text}"));
    }
    Some(declarations.join("; "))
}

/// The CSS name of a key: `background_color`, `background-color` and React's
/// `backgroundColor` are one property. A custom property, `--gap`, is a name
/// of the app's own, left as it is. `None` if it can't be a name at all.
pub(crate) fn css_name(key: &str) -> Option<String> {
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')) {
        return None;
    }
    if key.starts_with("--") {
        return Some(key.to_string());
    }
    let mut name = String::new();
    for c in key.chars() {
        match c {
            '_' => name.push('-'),
            c if c.is_ascii_uppercase() => {
                name.push('-');
                name.push(c.to_ascii_lowercase());
            }
            c => name.push(c),
        }
    }
    Some(name)
}

/// A number as CSS: `16px`, or `0.5` where a plain number means something.
/// `None` where only the browser can tell: a property with a prefix.
fn with_unit(name: &str, number: &str) -> Option<String> {
    if number.parse::<f64>().is_ok_and(|value| value == 0.0) {
        return Some("0".to_string());
    }
    if !number.chars().all(|c| c.is_ascii_digit() || matches!(c, '-' | '.')) {
        return None;
    }
    if name.starts_with("--") || UNITLESS.contains(&name) {
        return Some(number.to_string());
    }
    if name.starts_with('-') { None } else { Some(format!("{number}px")) }
}

/// Whether a value ends where it seems to: no `;` that would start another
/// property, and each quote and bracket closed.
fn stands_alone(text: &str) -> bool {
    let even = |quote: char| text.matches(quote).count().is_multiple_of(2);
    let mut open = 0;
    let closed = text.chars().all(|c| {
        open += i32::from(c == '(') - i32::from(c == ')');
        open >= 0
    });
    closed
        && open == 0
        && even('"')
        && even('\'')
        && !text.contains([';', '{', '}', '[', ']', '\\', '\n', '\r'])
        && !text.contains("/*")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_property_has_three_spellings() {
        for key in ["background_color", "background-color", "backgroundColor"] {
            assert_eq!(css_name(key).as_deref(), Some("background-color"));
        }
        assert_eq!(css_name("WebkitLineClamp").as_deref(), Some("-webkit-line-clamp"));
        assert_eq!(css_name("--Card_gap").as_deref(), Some("--Card_gap"));
        assert_eq!(css_name("color: red; x"), None);
        assert_eq!(css_name(""), None);
    }

    #[test]
    fn a_number_is_pixels_where_a_plain_one_means_nothing() {
        for (name, number, expected) in [
            ("padding", "16", Some("16px")),
            ("margin-top", "-8", Some("-8px")),
            ("width", "0.5", Some("0.5px")),
            ("width", "0.0", Some("0")),
            ("opacity", "0.5", Some("0.5")),
            ("z-index", "10", Some("10")),
            ("r", "5", Some("5px")),
            ("--columns", "3", Some("3")),
            ("-webkit-line-clamp", "2", Some("2")),
            ("-webkit-box-flex", "1", None),
            ("width", "1e300", None),
            ("width", "Infinity", None),
        ] {
            assert_eq!(with_unit(name, number).as_deref(), expected, "{name}: {number}");
        }
    }

    #[test]
    fn a_value_that_could_hold_more_is_left_to_the_browser() {
        for text in ["red", "1px solid #ddd", "calc(100% - 2rem)", "\"Inter\", sans-serif", "url(/a.png)", "red !important"] {
            assert!(stands_alone(text), "{text}");
        }
        for text in ["red; color: blue", "url(data:image/png;base64,AA)", "\"Inter", "calc(1px", ")(", "red } p {", "red /* ", "\\"] {
            assert!(!stands_alone(text), "{text}");
        }
    }
}
