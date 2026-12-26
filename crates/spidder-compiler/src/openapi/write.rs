//! The file's text.

use std::collections::BTreeMap;

use super::names::is_field;
use super::quoted;
use super::read::{Address, Parameter, Piece};
use super::types::{Field, Hint};

/// Where a line is broken, as Black and Ruff do, so a project's formatter
/// leaves the file as it is.
const WIDTH: usize = 88;

/// A value in a path. `quote` alone would let `..` through, which a browser
/// takes as "the folder above": `/api/orders/../cancel` is `/api/cancel`. And
/// most servers read `%2F` as `/` before they look for the route, so for
/// `/items/{id}`, the value `7/secret` would reach `/items/{id}/secret`.
pub(super) const PART: &str = r#"def _part(value: Any, name: str) -> str:
    text = str(value)
    if text in ("", ".", "..") or "/" in text:
        raise ValueError(f"{name} can't be {text!r} in an address")
    return quote(text, safe="")
"#;

pub(super) const QUERY: &str = r#"def _query(options: list[tuple[str, Any]]) -> str:
    pairs = []
    for name, value in options:
        if value is None:
            continue
        for one in value if isinstance(value, list) else [value]:
            pairs.append((name, str(one)))
    return "?" + urlencode(pairs) if pairs else ""
"#;

pub fn file(hash: &str, models: &BTreeMap<String, Vec<Field>>, addresses: &[Address]) -> String {
    let part = addresses.iter().any(|address| !address.values.is_empty());
    let query = addresses.iter().any(|address| !address.options.is_empty());
    let optional = models.values().flatten().any(|field| !field.required);
    let hints = addresses.iter().flat_map(|address| address.values.iter().chain(&address.options).map(|one| &one.hint));
    let any = part || query || models.values().flatten().map(|field| &field.hint).chain(hints).any(Hint::has_any);

    let mut blocks = Vec::new();
    let mut imports = String::from("from __future__ import annotations\n");
    let from = |module: &str, names: &[(bool, &str)]| {
        let names: Vec<&str> = names.iter().filter(|(used, _)| *used).map(|(_, name)| *name).collect();
        if names.is_empty() { String::new() } else { format!("from {module} import {}\n", names.join(", ")) }
    };
    let more = from("typing", &[(any, "Any"), (optional, "NotRequired"), (!models.is_empty(), "TypedDict")])
        + &from("urllib.parse", &[(part, "quote"), (query, "urlencode")]);
    if !more.is_empty() {
        imports.push('\n');
        imports.push_str(&more);
    }
    blocks.push(imports);
    blocks.extend(models.iter().map(|(name, fields)| model(name, fields)));
    if part {
        blocks.push(PART.to_string());
    }
    if query {
        blocks.push(QUERY.to_string());
    }
    blocks.extend(addresses.iter().map(address));
    format!(
        "{}\n# sha256: {hash}\n\"\"\"The types and addresses of your backend.\"\"\"\n\n{}",
        super::HEADER,
        blocks.join("\n\n")
    )
}

/// A model as a class, or as a call where a field has a name that a class
/// can't have: `class`, `unit-price`.
fn model(name: &str, fields: &[Field]) -> String {
    let may_be_missing = |field: &Field, hint: String| if field.required { hint } else { format!("NotRequired[{hint}]") };
    if fields.iter().all(|field| is_field(&field.name)) {
        let lines: String =
            fields.iter().map(|field| format!("    {}: {}\n", field.name, may_be_missing(field, field.hint.to_string()))).collect();
        // Every field may have been one a page can't use.
        let lines = if lines.is_empty() { "    pass\n".to_string() } else { lines };
        return format!("class {name}(TypedDict):\n{lines}");
    }
    let lines: String = fields
        .iter()
        .map(|field| {
            // Read when the file loads, before the classes below it.
            let hint = field.hint.to_string();
            let hint = if field.hint.has_model() { quoted(&hint) } else { hint };
            format!("        {}: {},\n", quoted(&field.name), may_be_missing(field, hint))
        })
        .collect();
    format!("{name} = TypedDict(\n    {},\n    {{\n{lines}    }},\n)\n", quoted(name))
}

fn address(address: &Address) -> String {
    let takes = |one: &Parameter| {
        if one.required {
            format!("{}: {}", one.name, one.hint)
        } else {
            format!("{}: {} = None", one.name, one.hint.clone().or_nothing())
        }
    };
    let takes: Vec<String> = address.values.iter().chain(&address.options).map(takes).collect();
    let mut def = format!("def {}({}) -> str:", address.name, takes.join(", "));
    if def.len() > WIDTH && !takes.is_empty() {
        def = format!("def {}(\n    {},\n) -> str:", address.name, takes.join(",\n    "));
    }
    let mut parts: Vec<String> = address
        .path
        .iter()
        .map(|piece| match piece {
            Piece::Text(text) => quoted(text),
            Piece::Value(wire) => {
                let value = address.values.iter().find(|value| value.wire == *wire).expect("a value for each piece");
                format!("_part({}, {})", value.name, quoted(&value.name))
            }
        })
        .collect();
    if !address.options.is_empty() {
        let options: Vec<String> =
            address.options.iter().map(|option| format!("({}, {})", quoted(&option.wire), option.name)).collect();
        let line = format!("_query([{}])", options.join(", "));
        let before: usize = parts.iter().map(|part| part.len() + 3).sum();
        parts.push(if "    return ".len() + before + line.len() > WIDTH {
            format!("_query(\n        [\n            {},\n        ]\n    )", options.join(",\n            "))
        } else {
            line
        });
    }
    format!("{def}\n    \"\"\"{}\"\"\"\n    return {}\n", address.about, parts.join(" + "))
}
