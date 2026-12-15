//! Source maps: from the JavaScript spidder writes back to the Python lines
//! it came from, so a browser's developer tools show an error, or a
//! breakpoint, in `app.py`.
//!
//! The code generator marks a line with the place in the Python it comes
//! from: `/*@120*/` (a byte offset into the file), or `/*@2:120*/` in a
//! release bundle, where the number before the colon says which file. These
//! markers survive minifying. `extract` then takes them out, and maps each
//! line to the last place marked at or above it: the lines that build an
//! element, write its text and listen to its events all map to the line
//! that wrote the element.
//!
//! The map holds the Python itself (`sourcesContent`), so tools show it
//! without fetching the `.py` file.

/// The start of a marker.
const OPEN: &str = "/*@";

/// A marker for the Python at byte `offset`, written at the start of a line.
pub fn marker(offset: u32) -> String {
    format!("{OPEN}{offset}*/")
}

/// Give every marker in `code` the file it belongs to: `/*@120*/` becomes
/// `/*@2:120*/`, for a bundle that holds several files.
pub fn tag_file(code: &str, file: usize) -> String {
    code.replace(OPEN, &format!("{OPEN}{file}:"))
}

/// `code` without its markers.
pub fn strip(code: &str) -> String {
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(start) = rest.find(OPEN) {
        out.push_str(&rest[..start]);
        let end = rest[start..].find("*/").map_or(rest.len(), |end| start + end + 2);
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// One Python file a map points into.
pub struct Source<'a> {
    /// The name tools show, such as `app.py` or `parts/cart.py`.
    pub name: String,
    pub text: &'a str,
}

/// Take the markers out of `code`, and make the map for what is left:
/// the code, and the map's JSON. `file` is the JavaScript file's name.
pub fn extract(code: &str, file: &str, sources: &[Source]) -> (String, String) {
    let starts: Vec<Vec<usize>> = sources.iter().map(|source| line_starts(source.text)).collect();
    let mut clean = String::with_capacity(code.len());
    let mut mappings = String::new();
    // Each field of a segment is relative to the one before, across lines too,
    // except the generated column, which starts again on each line.
    let mut previous = (0i64, 0i64, 0i64);
    // The place the lines below the last marker map to.
    let mut current: Option<(usize, usize, usize)> = None;

    for (index, line) in code.split('\n').enumerate() {
        if index > 0 {
            clean.push('\n');
            mappings.push(';');
        }
        let mut segments: Vec<(usize, (usize, usize, usize))> = Vec::new();
        let mut rest = line;
        let mut column = 0;
        // A line with no marker of its own goes where the last one went;
        // an empty line goes nowhere.
        let empty = strip(line).trim().is_empty();
        if let (Some(place), false) = (current, empty) {
            segments.push((0, place));
        }
        while let Some(start) = rest.find(OPEN) {
            clean.push_str(&rest[..start]);
            column += rest[..start].encode_utf16().count();
            let end = rest[start..].find("*/").map_or(rest.len(), |end| start + end);
            let inner = &rest[start + OPEN.len()..end];
            rest = &rest[(end + 2).min(rest.len())..];
            let (source, offset) = match inner.split_once(':') {
                Some((source, offset)) => (source.parse().unwrap_or(0), offset.parse().unwrap_or(0)),
                None => (0, inner.parse().unwrap_or(0)),
            };
            let Some(lines) = starts.get(source) else { continue };
            let place = place_of(lines, sources[source].text, offset);
            let place = (source, place.0, place.1);
            current = Some(place);
            if empty {
                continue;
            }
            // A marker where the line starts replaces the carried-over place.
            if segments.last().is_some_and(|(at, _)| *at == column) {
                segments.pop();
            }
            segments.push((column, place));
        }
        clean.push_str(rest);
        let mut generated = 0i64;
        for (number, (column, (source, line, col))) in segments.iter().enumerate() {
            if number > 0 {
                mappings.push(',');
            }
            let fields = [
                *column as i64 - generated,
                *source as i64 - previous.0,
                *line as i64 - previous.1,
                *col as i64 - previous.2,
            ];
            for field in fields {
                vlq(field, &mut mappings);
            }
            generated = *column as i64;
            previous = (*source as i64, *line as i64, *col as i64);
        }
    }

    let names: Vec<String> = sources.iter().map(|source| json_string(&source.name)).collect();
    let contents: Vec<String> = sources.iter().map(|source| json_string(source.text)).collect();
    let map = format!(
        "{{\"version\":3,\"file\":{},\"sources\":[{}],\"sourcesContent\":[{}],\"names\":[],\"mappings\":{}}}\n",
        json_string(file),
        names.join(","),
        contents.join(","),
        json_string(&mappings),
    );
    (clean, map)
}

/// Where each line of `text` starts.
fn line_starts(text: &str) -> Vec<usize> {
    std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).collect()
}

/// The line and column, from zero, of byte `offset` in `text`.
fn place_of(starts: &[usize], text: &str, offset: u32) -> (usize, usize) {
    let offset = (offset as usize).min(text.len());
    let line = starts.partition_point(|start| *start <= offset).saturating_sub(1);
    let column = text.get(starts[line]..offset).map_or(0, |part| part.encode_utf16().count());
    (line, column)
}

/// Append `value` in the base64 VLQ of source maps.
fn vlq(value: i64, out: &mut String) {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut rest = if value < 0 { ((-value) << 1) | 1 } else { value << 1 };
    loop {
        let mut digit = rest & 0b11111;
        rest >>= 5;
        if rest > 0 {
            digit |= 0b100000;
        }
        out.push(DIGITS[digit as usize] as char);
        if rest == 0 {
            break;
        }
    }
}

fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vlq_matches_the_spec() {
        // Values from the source map specification's examples.
        let encode = |value| {
            let mut out = String::new();
            vlq(value, &mut out);
            out
        };
        assert_eq!(encode(0), "A");
        assert_eq!(encode(1), "C");
        assert_eq!(encode(-1), "D");
        assert_eq!(encode(15), "e");
        assert_eq!(encode(16), "gB");
        assert_eq!(encode(-17), "jB");
        assert_eq!(encode(1000), "w+B");
    }

    #[test]
    fn markers_map_lines_and_are_removed() {
        let python = "x = 1\ndef f():\n    return 2\n";
        let at_def = python.find("def").unwrap() as u32;
        let at_return = python.find("return").unwrap() as u32;
        let code = format!("{}function f() {{\n{}  return 2;\n}}\n", marker(at_def), marker(at_return));
        let (clean, map) = extract(&code, "app.js", &[Source { name: "app.py".into(), text: python }]);
        assert_eq!(clean, "function f() {\n  return 2;\n}\n");
        assert_eq!(strip(&code), clean);
        // Line 0 -> app.py line 1; line 1 -> line 2, column 4; line 2 carries on.
        assert!(map.contains("\"mappings\":\"AACA;AACI;AAAA;\""), "{map}");
        assert!(map.contains("\"sourcesContent\":[\"x = 1\\ndef f():\\n    return 2\\n\"]"), "{map}");
    }

    #[test]
    fn files_are_told_apart() {
        let a = "one\n";
        let b = "\ntwo\n";
        let code = format!("{}a;\n{}b;\n", tag_file(&marker(0), 0), tag_file(&marker(1), 1));
        let (clean, map) = extract(
            &code,
            "app.js",
            &[Source { name: "a.py".into(), text: a }, Source { name: "b.py".into(), text: b }],
        );
        assert_eq!(clean, "a;\nb;\n");
        // Line 1 points into the second file, at its second line.
        assert!(map.contains("\"mappings\":\"AAAA;ACCA;\""), "{map}");
    }
}
