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
    let bytes = source.as_bytes();
    let mut out = String::with_capacity(source.len() / 2);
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
        let token = &source[i..end];

        if !out.is_empty() && gap {
            if gap_newline {
                out.push('\n');
            } else if needs_space(out.as_bytes()[out.len() - 1], token.as_bytes()[0]) {
                out.push(' ');
            }
        }
        out.push_str(token);
        gap = false;
        gap_newline = false;
        last = Last::of(token);
        i = end;
    }
    out.push('\n');
    out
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
    use super::minify;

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
