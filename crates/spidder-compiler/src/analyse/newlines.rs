//! A source file's line endings, read as CPython reads them: `\r\n`, and a
//! `\r` alone, is a newline, `\n`. ruff keeps the file's own endings in a
//! literal's text, where they can no longer be told from an escape written
//! out as `"\r\n"`, which stays as it is.
//!
//! So a file that has a `\r` is parsed again with its endings translated,
//! and each literal takes its text from there. Everything else in the tree
//! is left as it was: its byte offsets are into the file as it is saved,
//! which is what errors, source maps, breakpoints and editors need.

use std::cell::RefCell;

use ruff_python_ast::visitor::transformer::{Transformer, walk_interpolated_string_element};
use ruff_python_ast::{DebugText, InterpolatedStringElement, Stmt, StringLiteral};

/// Give every literal in `suite`, which is `source` parsed, the text CPython reads.
pub(super) fn rewrite(source: &str, suite: &mut [Stmt]) {
    if !source.contains('\r') {
        return;
    }
    // Every line ending means the same to the parser, so this is the same
    // tree, with the same literals in the same order.
    let translated = ruff_python_parser::parse_module(&translate(source)).expect("it parsed with its own line endings");
    let mut texts = Vec::new();
    Texts::each(&mut translated.into_suite(), |text| texts.push(std::mem::take(text)));
    let mut texts = texts.into_iter();
    Texts::each(suite, |text| *text = texts.next().expect("the same literals in both trees"));
}

fn translate(source: &str) -> String {
    source.replace("\r\n", "\n").replace('\r', "\n")
}

/// Every string's text, and every piece of text in an f-string, in order.
/// Not a bytes literal's: spidder refuses those.
struct Texts<F>(RefCell<F>);

impl<F: FnMut(&mut Box<str>)> Texts<F> {
    fn each(suite: &mut [Stmt], change: F) {
        Texts(RefCell::new(change)).visit_body(suite);
    }
}

impl<F: FnMut(&mut Box<str>)> Transformer for Texts<F> {
    fn visit_string_literal(&self, literal: &mut StringLiteral) {
        self.0.borrow_mut()(&mut literal.value);
    }

    fn visit_interpolated_string_element(&self, element: &mut InterpolatedStringElement) {
        match element {
            InterpolatedStringElement::Literal(literal) => self.0.borrow_mut()(&mut literal.value),
            // `{n=}` shows its code, which is as the file has it: no escape is read in it.
            InterpolatedStringElement::Interpolation(interpolation) => {
                if let Some(code) = &mut interpolation.debug_text {
                    *code = DebugText::new(&translate(code.leading()), &translate(code.expression()), &translate(code.trailing()));
                }
            }
        }
        walk_interpolated_string_element(self, element);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tree of `source`, without where each part of it is.
    fn tree(source: &str) -> String {
        let mut suite = ruff_python_parser::parse_module(source).unwrap().into_suite();
        rewrite(source, &mut suite);
        let tree = format!("{suite:#?}");
        tree.lines().filter(|line| !line.trim_start().starts_with("range: ")).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn every_line_ending_gives_the_same_tree() {
        let source = r#"
TEXT = """a
\r\n\
b""" 'c' r'''\r
'''

@decorated("""d
""")
def f(x: """e
""" = """g
""") -> """h
""":
    match x:
        case """i
""" | {"""j
""": _}:
            return f"""k
{x!r:>{'''l
'''}} {
    x  # why
    = } {{
""" """m
"""
"#;
        let expected = tree(source);
        assert!(expected.contains(r#"leading: "\n    ""#) && expected.contains(r#"trailing: "  # why\n    = ""#), "{expected}");
        assert_eq!(tree(&source.replace('\n', "\r\n")), expected);
        assert_eq!(tree(&source.replace('\n', "\r")), expected);
    }
}
