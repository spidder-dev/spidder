//! A small, safe JavaScript minifier for the runtime and generated code.
//!
//! It removes comments and indentation and nothing else: no renaming, no
//! rewriting. Wherever the source had a line break, the output keeps one,
//! so JavaScript's automatic semicolon insertion sees exactly the same
//! statements. That makes it impossible for minifying to change what the code
//! means, which matters more here than the last few hundred bytes: after
//! gzip, comments and indentation are most of what renaming would save.
//!
//! The only hard part is telling code from text: strings, template literals
//! (with `${...}` inside them) and regular expressions are copied untouched.

/// Minify `source`. Panics only on JavaScript this crate did not write, such
/// as an unterminated string.
pub fn minify(source: &str) -> String {
    let mut out = String::with_capacity(source.len() / 2);
    // The last byte of code written, which decides whether the next token
    // needs a space: a source map marker in between is not code, so
    // `else /*@9*/if` keeps its space once the marker is taken out.
    let mut last: Option<u8> = None;
    let mut line_start = true;
    for token in tokens(source) {
        let marker = token.text.starts_with("/*@");
        if !out.is_empty() && token.gap {
            if token.newline {
                out.push('\n');
                line_start = true;
            } else if !marker && !line_start && last.is_some_and(|before| needs_space(before, token.text.as_bytes()[0])) {
                out.push(' ');
            }
        }
        out.push_str(token.text);
        if !marker {
            last = token.text.as_bytes().last().copied();
            line_start = false;
        }
    }
    out.push('\n');
    out
}

/// The words in `source` that can name a top-level declaration: every
/// identifier in its code, including the code inside a template literal's
/// `${...}`, but not the text of strings, templates and regexes, and not a
/// property after `.`, as in `a.every(...)`, nor an object's key, as in
/// `{ eq: same }`. A spread, `...list`, is a name, and so is `{ eq }`.
/// The bundler keeps a runtime declaration whose name is one of these.
pub fn identifiers(source: &str) -> std::collections::BTreeSet<&str> {
    let mut found = std::collections::BTreeSet::new();
    add_identifiers(source, &mut found);
    found
}

fn add_identifiers<'a>(source: &'a str, found: &mut std::collections::BTreeSet<&'a str>) {
    let all = tokens(source);
    for (index, token) in all.iter().enumerate() {
        let first = token.text.as_bytes()[0];
        if first == b'`' {
            for code in template_code(token.text) {
                add_identifiers(code, found);
            }
            continue;
        }
        if !is_word(first) || first.is_ascii_digit() {
            continue;
        }
        let dot = |back: usize| index >= back && all[index - back].text == ".";
        // `a.name` is a property; `...name` is a spread of the variable.
        if dot(1) && !(dot(2) && dot(3)) {
            continue;
        }
        // `{ name: value }` and `, name: value` name a key (or a label), not
        // the variable; `{ name }` is the variable. Neither a `?` before nor
        // a `case`, so `a ? name : b` and `case name:` still count.
        let after_brace_or_comma = index >= 1 && matches!(all[index - 1].text, "{" | ",");
        if after_brace_or_comma && all.get(index + 1).is_some_and(|next| next.text == ":") {
            continue;
        }
        found.insert(token.text);
    }
}

/// The code inside each `${...}` of a template literal.
fn template_code(template: &str) -> Vec<&str> {
    let bytes = template.as_bytes();
    let mut code = Vec::new();
    let mut i = 1;
    while i < bytes.len() - 1 {
        match bytes[i] {
            b'\\' => i += 2,
            b'$' if bytes.get(i + 1) == Some(&b'{') => {
                let end = skip_code_block(bytes, i + 2);
                code.push(&template[i + 2..end - 1]);
                i = end;
            }
            _ => i += 1,
        }
    }
    code
}

/// A token of JavaScript, and what separated it from the one before.
struct Token<'a> {
    text: &'a str,
    /// Whitespace or a comment came before it.
    gap: bool,
    /// That gap held a line break.
    newline: bool,
}

/// Split `source` into tokens, leaving out whitespace and comments. A string,
/// template literal or regex is one token.
fn tokens(source: &str) -> Vec<Token<'_>> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    // Whether the gap since the last token held a line break.
    let mut gap_newline = false;
    let mut gap = false;
    // The last significant token, to tell a regex from a division.
    let mut last = Last::Start;

    while i < bytes.len() {
        let c = bytes[i];

        // Whitespace and comments only record that there was a gap.
        if c == b'\n' {
            gap = true;
            gap_newline = true;
            i += 1;
            continue;
        }
        if c.is_ascii_whitespace() {
            gap = true;
            i += 1;
            continue;
        }
        if c == b'/' && bytes.get(i + 1) == Some(&b'/') {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            gap = true;
            continue;
        }
        // A source map marker (`/*@12*/`, see `sourcemap`) stays, as a token,
        // so a bundle can be mapped once it is minified. It is not code, so
        // it does not count as the last token.
        if source[i..].starts_with("/*@") {
            let end = source[i..].find("*/").expect("unterminated marker") + i + 2;
            tokens.push(Token { text: &source[i..end], gap, newline: gap_newline });
            // The line break goes before the marker; a gap before it still
            // separates the code on either side of it.
            gap_newline = false;
            i = end;
            continue;
        }
        if c == b'/' && bytes.get(i + 1) == Some(&b'*') {
            let end = source[i + 2..].find("*/").expect("unterminated comment") + i + 4;
            if source[i..end].contains('\n') {
                gap_newline = true;
            }
            gap = true;
            i = end;
            continue;
        }

        // The next token.
        let end = match c {
            b'"' | b'\'' => skip_string(bytes, i),
            b'`' => skip_template(bytes, i),
            b'/' if last.allows_regex() => skip_regex(bytes, i),
            c if is_word(c) => {
                let mut end = i;
                while end < bytes.len() && is_word(bytes[end]) {
                    end += 1;
                }
                end
            }
            _ => i + char_len(c),
        };
        let text = &source[i..end];
        tokens.push(Token { text, gap, newline: gap_newline });
        gap = false;
        gap_newline = false;
        last = Last::of(text);
        i = end;
    }
    tokens
}

/// What came before a `/`, which decides whether it starts a regex.
#[derive(Clone, Copy)]
enum Last {
    Start,
    /// An identifier, number, string, `)` or `]`: a `/` after it divides.
    Value,
    /// An operator, an opening bracket, or a keyword like `return`.
    Operator,
}

impl Last {
    fn of(token: &str) -> Self {
        const BEFORE_EXPRESSION: &[&str] = &[
            "return", "typeof", "case", "do", "else", "in", "of", "new", "delete", "void", "throw",
            "instanceof", "yield", "await",
        ];
        let first = token.as_bytes()[0];
        if is_word(first) {
            if BEFORE_EXPRESSION.contains(&token) { Last::Operator } else { Last::Value }
        } else if matches!(first, b'"' | b'\'' | b'`' | b')' | b']') || token.len() > 1 && first == b'/' {
            // A string, a closing bracket, or a regex literal ends a value.
            Last::Value
        } else {
            Last::Operator
        }
    }

    fn allows_regex(self) -> bool {
        !matches!(self, Last::Value)
    }
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_' || c == b'$' || c >= 0x80
}

/// Two tokens that would merge into one if written together.
fn needs_space(before: u8, after: u8) -> bool {
    (is_word(before) && is_word(after))
        || (before == b'+' && after == b'+')
        || (before == b'-' && after == b'-')
        || (before == b'/' && after == b'/')
}

/// Length of the UTF-8 character starting with byte `c`.
fn char_len(c: u8) -> usize {
    match c {
        0xF0..=0xFF => 4,
        0xE0..=0xEF => 3,
        0xC0..=0xDF => 2,
        _ => 1,
    }
}

/// End of the string literal starting at `start`.
fn skip_string(bytes: &[u8], start: usize) -> usize {
    let quote = bytes[start];
    let mut i = start + 1;
    loop {
        match bytes.get(i) {
            Some(b'\\') => i += 2,
            Some(&c) if c == quote => return i + 1,
            Some(_) => i += 1,
            None => panic!("unterminated string"),
        }
    }
}

/// End of the template literal starting at `start`, including any `${...}`.
fn skip_template(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    loop {
        match bytes.get(i) {
            Some(b'\\') => i += 2,
            Some(b'`') => return i + 1,
            Some(b'$') if bytes.get(i + 1) == Some(&b'{') => i = skip_code_block(bytes, i + 2),
            Some(_) => i += 1,
            None => panic!("unterminated template literal"),
        }
    }
}

/// Skip code up to and including the `}` that closes a `${`.
fn skip_code_block(bytes: &[u8], start: usize) -> usize {
    let mut depth = 0usize;
    let mut i = start;
    loop {
        match bytes.get(i) {
            Some(b'"' | b'\'') => i = skip_string(bytes, i),
            Some(b'`') => i = skip_template(bytes, i),
            Some(b'{') => {
                depth += 1;
                i += 1;
            }
            Some(b'}') if depth == 0 => return i + 1,
            Some(b'}') => {
                depth -= 1;
                i += 1;
            }
            Some(_) => i += 1,
            None => panic!("unterminated template expression"),
        }
    }
}

/// End of the regex literal starting at `start`, including its flags.
fn skip_regex(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    let mut in_class = false;
    loop {
        match bytes.get(i) {
            Some(b'\\') => i += 2,
            Some(b'[') => {
                in_class = true;
                i += 1;
            }
            Some(b']') => {
                in_class = false;
                i += 1;
            }
            Some(b'/') if !in_class => {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
                    i += 1;
                }
                return i;
            }
            Some(b'\n') | None => panic!("unterminated regex"),
            Some(_) => i += 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{identifiers, minify};

    #[test]
    fn identifiers_are_code_not_text_or_properties() {
        let found = identifiers(
            "const list = a.every((x) => eq(x)); log(`${str(k)} or more`, 'or', \"list\"); f(...rest, b?.keys);",
        );
        let words: Vec<&str> = found.into_iter().collect();
        assert_eq!(words, ["a", "b", "const", "eq", "f", "k", "list", "log", "rest", "str", "x"]);
    }

    #[test]
    fn identifiers_leave_out_object_keys() {
        let found = identifiers(
            "const r = { eq: (a, b) => compare(a, b), str, hash: x ? keys : list }; switch (k) { case FILE: y(); } f({ a, b: c });",
        );
        let words: Vec<&str> = found.into_iter().collect();
        assert_eq!(
            words,
            ["FILE", "a", "b", "c", "case", "compare", "const", "f", "k", "keys", "list", "r", "str", "switch", "x", "y"]
        );
    }

    #[test]
    fn identifiers_follow_nested_templates() {
        let found = identifiers("`a ${b ? `c ${d}` : e} f`");
        let words: Vec<&str> = found.into_iter().collect();
        assert_eq!(words, ["b", "d", "e"]);
    }

    #[test]
    fn removes_comments_and_indentation() {
        let source = "// header\n/** doc\n * more */\nfunction f(a, b) {\n  // why\n  return a + b; /* inline */\n}\n";
        assert_eq!(minify(source), "function f(a,b){\nreturn a+b;\n}\n");
    }

    #[test]
    fn keeps_line_breaks_so_semicolons_are_inferred_the_same() {
        // `return` followed by a line break returns undefined in JavaScript.
        // Joining the lines would change that, so the break must survive.
        assert_eq!(minify("return\nvalue"), "return\nvalue\n");
        assert_eq!(minify("a = b\n(c)"), "a=b\n(c)\n");
    }

    #[test]
    fn copies_strings_untouched() {
        let source = r#"const a = "http://x  /* not a comment */"; const b = 'it\'s // fine';"#;
        assert_eq!(
            minify(source),
            "const a=\"http://x  /* not a comment */\";const b='it\\'s // fine';\n"
        );
    }

    #[test]
    fn copies_template_literals_with_code_inside() {
        let source = "warn(`key ${str(k) + \"}\"} {  } is ${ {a: 1}.a }`);";
        assert_eq!(minify(source), "warn(`key ${str(k) + \"}\"} {  } is ${ {a: 1}.a }`);\n");
    }

    #[test]
    fn tells_regexes_from_division() {
        let source = "s.replace(/\\/\\/ x/g, \"y\"); const half = total / 2 / n; const r = [/[/]/];";
        assert_eq!(
            minify(source),
            "s.replace(/\\/\\/ x/g,\"y\");const half=total/2/n;const r=[/[/]/];\n"
        );
    }

    #[test]
    fn keeps_operators_from_merging() {
        assert_eq!(minify("a + +b; c - -d; x = y / /re/.source.length"), "a+ +b;c- -d;x=y/ /re/.source.length\n");
    }

    #[test]
    fn keeps_spaces_between_words() {
        assert_eq!(minify("export   function   f() { return   typeof x; }"), "export function f(){return typeof x;}\n");
    }
}
