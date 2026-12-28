//! Problems: errors and warnings with where they are, for `spidder check`
//! and editors.
//!
//! A `Problem` is what the compiler found wrong, with its file, line and
//! column worked out, its kind as a code that does not change when the
//! message is reworded, and the same report `spidder build` prints. As JSON,
//! it is what an editor reads to underline the code.

use std::fmt;

use crate::error::{self, CompileError};
use crate::lint::Warning;

/// How bad a problem is. An error stops the build; a warning does not.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Error,
    Warning,
}

impl Severity {
    pub fn name(self) -> &'static str {
        match self {
            Severity::Error => "error",
            Severity::Warning => "warning",
        }
    }
}

/// Where a problem is: 1-based lines, and columns counted in characters.
/// The span ends after the name or string the problem points at, or after
/// one character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Span {
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
}

/// One error or warning.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub severity: Severity,
    /// The file as it was named, or as reached from the entry file. None
    /// for a problem with no one file, such as an import cycle.
    pub file: Option<String>,
    pub span: Option<Span>,
    /// A stable name for the kind of problem: `unknown-name`.
    pub code: String,
    pub message: String,
    /// What to write in place of the span, when the problem looks like a
    /// misspelling: `count` for `coutn`.
    pub suggestion: Option<String>,
    /// What `spidder build` prints for it.
    report: String,
}

impl Problem {
    /// An error at a place in `source`, the text of `file`.
    pub fn error(error: &CompileError, source: &str, file: &str) -> Problem {
        Problem {
            severity: Severity::Error,
            file: Some(file.to_string()),
            span: Some(span(source, usize::from(error.offset))),
            code: error.code(),
            message: error.kind.to_string(),
            suggestion: error.suggestion.clone(),
            report: error.report(source, file),
        }
    }

    /// A warning at a place in `source`, the text of `file`.
    pub fn warning(warning: &Warning, source: &str, file: &str) -> Problem {
        Problem {
            severity: Severity::Warning,
            file: Some(file.to_string()),
            span: Some(warning_span(warning, source)),
            code: warning.code.to_string(),
            message: warning.message.clone(),
            suggestion: warning.suggestion.clone(),
            report: warning.report(source, file),
        }
    }

    /// An error that is not at one place in a file's code: a file that
    /// cannot be read, or an import cycle. `report` is what to print, and
    /// starts with `error: `.
    pub fn general(code: &str, file: Option<&str>, report: String) -> Problem {
        let message = report.strip_prefix("error: ").unwrap_or(&report).to_string();
        Problem {
            severity: Severity::Error,
            file: file.map(str::to_string),
            span: None,
            code: code.to_string(),
            message,
            suggestion: None,
            report,
        }
    }

    /// What `spidder build` prints for this problem.
    pub fn report(&self) -> &str {
        &self.report
    }

    /// One JSON object: `severity`, `file`, `line`, `column`, `end_line`,
    /// `end_column`, `code`, `message` and `suggestion`. A problem with no
    /// place has `null` for the place; one with no file, `null` for `file`
    /// too. `suggestion` is what to write in place of the span, or `null`.
    pub fn to_json(&self) -> String {
        let number = |n: Option<usize>| n.map_or("null".to_string(), |n| n.to_string());
        let span = self.span.as_ref();
        format!(
            r#"{{"severity":"{}","file":{},"line":{},"column":{},"end_line":{},"end_column":{},"code":{},"message":{},"suggestion":{}}}"#,
            self.severity.name(),
            self.file.as_deref().map_or("null".to_string(), json_string),
            number(span.map(|s| s.line)),
            number(span.map(|s| s.column)),
            number(span.map(|s| s.end_line)),
            number(span.map(|s| s.end_column)),
            json_string(&self.code),
            json_string(&self.message),
            self.suggestion.as_deref().map_or("null".to_string(), json_string),
        )
    }

    /// The order to show problems in: by file, then place, errors first.
    pub fn sort_key(&self) -> (Option<&str>, Option<&Span>, Severity) {
        (self.file.as_deref(), self.span.as_ref(), self.severity)
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.report)
    }
}

/// The span of a warning, which may say how long it is.
fn warning_span(warning: &Warning, source: &str) -> Span {
    let start = warning.at as usize;
    let span = span(source, start);
    match warning.len.and_then(|len| source.get(start..start + len as usize)) {
        Some(about) => Span { end_column: span.column + about.chars().count(), ..span },
        None => span,
    }
}

/// The span starting at byte `offset`: over a name (`Buton`), a quoted
/// string (`"javascript:x"`), or else one character; never past the line.
fn span(source: &str, offset: usize) -> Span {
    let (line, column) = error::line_col(source, offset);
    let start = source.len().min(offset);
    let start = (0..=start).rev().find(|i| source.is_char_boundary(*i)).unwrap_or(0);
    let rest = &source[start..];
    let rest = &rest[..rest.find('\n').unwrap_or(rest.len())];
    let mut chars = rest.chars();
    let length = match chars.next() {
        None => 1,
        Some(c) if c == '_' || c.is_alphanumeric() => {
            1 + chars.take_while(|c| *c == '_' || c.is_alphanumeric()).count()
        }
        Some(quote @ ('"' | '\'')) => {
            let mut length = 1;
            let mut escaped = false;
            for c in chars {
                length += 1;
                match c {
                    '\\' if !escaped => escaped = true,
                    c if c == quote && !escaped => break,
                    _ => escaped = false,
                }
            }
            length
        }
        Some(_) => 1,
    };
    Span { line, column, end_line: line, end_column: column + length }
}

/// `text` as a JSON string.
pub fn json_string(text: &str) -> String {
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
    use crate::error::ErrorKind;

    fn at(source: &str, needle: &str) -> CompileError {
        let offset = source.find(needle).expect("in the source");
        CompileError::new(ErrorKind::UnknownName { name: "x".into(), place: "component" }, (offset as u32).into())
    }

    #[test]
    fn a_name_is_spanned_whole() {
        let source = "a = 1\nreturn p(Buton(x))\n";
        let problem = Problem::error(&at(source, "Buton"), source, "app.py");
        assert_eq!(problem.span, Some(Span { line: 2, column: 10, end_line: 2, end_column: 15 }));
        assert_eq!(problem.code, "unknown-name");
        assert_eq!(problem.report(), at(source, "Buton").report(source, "app.py"));
    }

    #[test]
    fn a_string_is_spanned_to_its_closing_quote() {
        let source = r#"a(href="java\"script:x", y)"#;
        let problem = Problem::error(&at(source, "\"java"), source, "app.py");
        assert_eq!(problem.span.map(|s| (s.column, s.end_column)), Some((8, 24)));
    }

    #[test]
    fn columns_count_characters() {
        let source = "p(\"é\", Buton)";
        let problem = Problem::error(&at(source, "Buton"), source, "app.py");
        assert_eq!(problem.span.map(|s| (s.column, s.end_column)), Some((8, 13)));
        // The report's caret sits under the name too.
        assert!(problem.report().ends_with("|        ^"), "{}", problem.report());
    }

    #[test]
    fn json_escapes_and_nulls() {
        let problem = Problem::general("import-cycle", None, "error: a → \"b\"".into());
        assert_eq!(
            problem.to_json(),
            r#"{"severity":"error","file":null,"line":null,"column":null,"end_line":null,"end_column":null,"code":"import-cycle","message":"a → \"b\"","suggestion":null}"#
        );
    }
}
