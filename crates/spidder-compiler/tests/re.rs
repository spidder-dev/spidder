//! `import re`: Python's patterns, compiled at run time to JavaScript
//! regexes that match what Python's match, with Pattern and Match objects,
//! `re.sub` with a function, and `re.error` in `except`. What each gives is
//! checked against CPython by tests/stdlib.mjs.

use spidder_compiler::{compile, compile_release};

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

#[test]
fn functions_patterns_matches_and_flags_by_either_import() {
    let js = compiles(
        r#"import re
from re import findall, sub
from spidder import component, state, p

WORD = re.compile(r"(?P<w>\w+)", re.IGNORECASE | re.M)

def double(m):
    return m.group(0) * 2

def first(text):
    m = WORD.search(text)
    return m["w"] if m else m[0]

@component
def App():
    text, set_text = state("a1 b2")
    return p(
        first(text), str(findall(r"\d", text)), sub(r"\d", lambda m: "*", text), re.sub(r"\d", double, text),
        WORD.sub(r"<\g<w>>", text), str(WORD.split(text)), str(re.split(r"\s", text, maxsplit=1)), re.escape("a.b"),
    )
"#,
    );
    assert!(js.contains(r#"__rt.pyReCompile("(?P\u003cw>\\w+)", __rt.pyBitOr(2, 8))"#), "{js}");
    assert!(js.contains(r#"__rt.pyMethod(WORD, "search", [text], ({}))"#), "{js}");
    // `m["w"]` and `m[0]` reach the Match as a key and, through `pyItem`, as `.at()`.
    assert!(js.contains(r#"__rt.pyKey(m, "w")"#) && js.contains("__rt.pyItem(m, 0)"), "{js}");
    assert!(js.contains(r#"__rt.pyReFindall("\\d", text.get(), 0)"#), "{js}");
    assert!(js.contains(r#"__rt.pyReSub("\\d", ((m) => "*"), text.get(), 0, 0)"#), "{js}");
    assert!(js.contains(r#"__rt.pyReSub("\\d", ((__arg0_0) => double(__arg0_0)), text.get(), 0, 0)"#), "{js}");
    assert!(js.contains(r#"__rt.pyMethod(WORD, "sub", ["\u003c\\g\u003cw>>", text.get()], ({}))"#), "{js}");
    // A compiled pattern's split goes through str's split, which hands it on.
    assert!(js.contains("__rt.pySplit(WORD, text.get())"), "{js}");
    assert!(js.contains(r#"__rt.pyReSplit("\\s", text.get(), 1, 0)"#), "{js}");
}

#[test]
fn re_error_and_pattern_error_are_caught() {
    let js = compiles(
        r#"import re
from spidder import component, p

def valid(pattern):
    try:
        made = re.compile(pattern)
        return made.pattern
    except re.error as e:
        return str(e)

def valid_too(pattern):
    try:
        made = re.compile(pattern)
        return made.pattern
    except (re.PatternError, ValueError):
        return ""

@component
def App():
    return p(valid("("), valid_too("("))
"#,
    );
    assert!(js.contains(r#"pyCatches(__e1, ["PatternError"])"#), "{js}");
    assert!(js.contains(r#"pyCatches(__e1, ["PatternError", "ValueError"])"#), "{js}");
}

#[test]
fn a_mistake_is_a_compile_error_in_python_terms() {
    let check = |body: &str, wanted: &str| {
        let source = format!("import re\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str({body}))\n");
        let report = error(&source);
        assert!(report.contains(wanted), "{body}: {report}");
    };
    check("re.purge()", "`purge` from `re` is not supported yet");
    check("re.search(\"a\")", "`search()` needs `string`");
    check("re.error", "`re.error` is an error to catch");
}

#[test]
fn an_app_that_does_not_use_re_keeps_none_of_it() {
    let bundle = |source: &str| compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    let plain = bundle("from spidder import component, p\n\n@component\ndef App():\n    return p(\"a b\".split()[0])\n");
    assert!(!plain.contains("pyRe") && !plain.contains("reTranslate") && !plain.contains("pyMethod"), "{plain}");
    let some = bundle("import re\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(re.findall(r\"\\d\", \"a1\")))\n");
    assert!(some.contains("function pyReFindall(") && some.contains("function reTranslate(") && !some.contains("pyReSubn"), "{some}");
}
