//! A name in `style={...}` that is no CSS property.
//!
//! `style={"colr": "red"}` builds, and the text isn't red: a browser leaves
//! out a property it doesn't know, and nothing says so.
//!
//! The names are those in a dict given to an element's `style=`, which
//! `class_names` reads with the classes. An app has no properties of its own
//! but custom ones, `--gap`, so any other name is reported, with the one that
//! was probably meant. A name with a prefix, `-webkit-line-clamp`, is not
//! judged.

use std::collections::HashSet;
use std::sync::OnceLock;

use crate::analyse::css_name;
use crate::class_names::Word;
use crate::error::closest;
use crate::fields::shown;
use crate::lint::Warning;

/// Names people use for a property, too far from it to be a slip. Several are
/// how Tailwind says it.
const MEANT: &[(&str, &str)] = &[
    ("bg", "background"),
    ("bg-color", "background-color"),
    ("bgcolor", "background-color"),
    ("css-float", "float"),
    ("font-color", "color"),
    ("radius", "border-radius"),
    ("rounded", "border-radius"),
    ("shadow", "box-shadow"),
    ("text-color", "color"),
    ("text-size", "font-size"),
    ("text-weight", "font-weight"),
];

/// CSS's properties, in order.
fn properties() -> impl Iterator<Item = &'static str> {
    include_str!("../vendor/css-properties.txt").lines().filter(|line| !line.starts_with('#')).flat_map(str::split_whitespace)
}

/// The warning for a name in a style's dict, if it needs one.
pub(crate) fn warning(word: &Word) -> Option<Warning> {
    static PROPERTIES: OnceLock<HashSet<&str>> = OnceLock::new();
    let key = word.name.as_str();
    let name = css_name(key).unwrap_or_else(|| key.to_string());
    if name.is_empty() || name.starts_with('-') || PROPERTIES.get_or_init(|| properties().collect()).contains(name.as_str()) {
        return None;
    }
    let guess = meant(&name).map(|guess| written_as(&guess, key));
    let message = match &guess {
        Some(guess) => format!("CSS has no property `{}`, did you mean `{guess}`?", shown(key)),
        None => format!("CSS has no property `{}`, so it gives no style", shown(key)),
    };
    Some(Warning { at: word.at, len: word.len, code: "unknown-style", message, suggestion: guess.filter(|_| word.len.is_some()) })
}

/// The property that `name`, which is none, was probably meant to be.
fn meant(name: &str) -> Option<String> {
    if ["webkit-", "moz-", "ms-"].iter().any(|prefix| name.starts_with(prefix)) {
        return Some(format!("-{name}"));
    }
    let known = MEANT.iter().find(|(other, _)| *other == name).map(|(_, property)| property.to_string());
    known.or_else(|| closest(name, properties()))
}

/// A property as the rest of the dict is likely to have it: `font_size` for
/// one with `_`, `fontSize` for one with capitals.
fn written_as(property: &str, key: &str) -> String {
    if property.starts_with('-') || (key.contains('-') && !key.contains('_')) {
        return property.to_string();
    }
    if !key.contains('_') && key.chars().any(|c| c.is_ascii_uppercase()) {
        let mut words = property.split('-');
        let first = words.next().unwrap_or_default().to_string();
        return words.fold(first, |all, word| all + &word[..1].to_ascii_uppercase() + &word[1..]);
    }
    property.replace('-', "_")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(name: &str) -> Option<String> {
        warning(&Word { at: 0, len: Some(name.len() as u32), name: name.to_string() }).map(|warning| warning.message)
    }

    #[test]
    fn a_property_in_any_spelling_gets_no_warning() {
        for name in [
            "color", "font_size", "font-size", "fontSize", "backgroundColor", "z_index", "float", "word_wrap", "fill",
            "stroke_width", "r", "x", "--gap", "--Any_thing", "-webkit-line-clamp", "WebkitLineClamp", "_webkit_line_clamp", "",
        ] {
            assert_eq!(said(name), None, "{name}");
        }
    }

    #[test]
    fn a_slip_is_named_with_the_property_that_was_meant() {
        for (name, meant) in [
            ("colr", "color"),
            ("colour", "color"),
            ("backgroud_color", "background_color"),
            ("backgroud-color", "background-color"),
            ("backgroudColor", "backgroundColor"),
            ("backgroundcolor", "background_color"),
            ("font size", "font_size"),
            ("widht", "width"),
            ("bg", "background"),
            ("bgColor", "backgroundColor"),
            ("text_color", "color"),
            ("cssFloat", "float"),
            ("webkit_line_clamp", "-webkit-line-clamp"),
        ] {
            assert_eq!(said(name), Some(format!("CSS has no property `{name}`, did you mean `{meant}`?")));
        }
        assert_eq!(said("sparkle").as_deref(), Some("CSS has no property `sparkle`, so it gives no style"));
    }

    #[test]
    fn a_name_meant_is_a_property() {
        let all: HashSet<&str> = properties().collect();
        assert!(all.len() > 500, "{}", all.len());
        for (name, property) in MEANT {
            assert!(all.contains(property) && !all.contains(name), "{name}: {property}");
        }
    }
}
