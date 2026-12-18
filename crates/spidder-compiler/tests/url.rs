//! `from urllib.parse import quote, quote_plus, urlencode`: Python's own
//! functions for putting text in a URL, compiled to the runtime's copies of
//! them, with their arguments bound as Python binds them.

use spidder_compiler::compile;

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

#[test]
fn each_function_compiles_to_its_runtime_copy_with_pythons_defaults() {
    let js = compiles(
        r#"from urllib.parse import quote, quote_plus, urlencode
from spidder import component, state, p

@component
def App():
    text, set_text = state("a b")
    return p(quote(text), quote_plus(text), urlencode({"q": text}))
"#,
    );
    // The defaults are Python's: quote keeps "/", quote_plus and urlencode keep nothing.
    assert!(js.contains(r#"__rt.pyQuote(text.get(), "/")"#), "{js}");
    assert!(js.contains(r#"__rt.pyQuotePlus(text.get(), "")"#), "{js}");
    assert!(js.contains(r#"__rt.pyUrlencode(({"q": text.get()}), false, "")"#), "{js}");
    // Nothing is imported from a file called urllib/parse.
    assert!(!js.contains("urllib"), "{js}");
}

#[test]
fn arguments_bind_by_position_and_by_keyword() {
    let js = compiles(
        r#"from urllib.parse import quote, urlencode
from spidder import component, p

@component
def App(tags: list = []):
    return p(quote("a/b", ""), quote("a/b", safe=""), urlencode({"t": tags}, doseq=True), urlencode({"t": tags}, safe="/"))
"#,
    );
    assert_eq!(js.matches(r#"__rt.pyQuote("a/b", "")"#).count(), 2, "{js}");
    assert!(js.contains(r#"__rt.pyUrlencode(({"t": tags()}), true, "")"#), "{js}");
    // A keyword after a left-out one: the one left out takes its default.
    assert!(js.contains(r#"__rt.pyUrlencode(({"t": tags()}), false, "/")"#), "{js}");
}

#[test]
fn an_alias_works_and_works_in_helpers_constants_and_handlers() {
    let js = compiles(
        r#"from urllib.parse import quote as q, urlencode
from spidder import component, state, navigate, a, button, div

HOME = "/search?" + urlencode({"q": "a b"})

def link(name):
    return "/people/" + q(name)

@component
def App():
    text, set_text = state("")
    return div(
        a("Ada", href=link("Ada L")),
        a("Home", href=HOME),
        button("Search", on_click=lambda: navigate("/search?" + urlencode({"q": text}))),
    )
"#,
    );
    assert!(js.contains(r#"__rt.pyQuote(name, "/")"#), "{js}");
    assert!(js.contains(r#"__rt.pyUrlencode(({"q": "a b"}), false, "")"#), "{js}");
    assert!(js.contains(r#"__rt.navigate(("/search?" + __rt.str(__rt.pyUrlencode(({"q": text.get()}), false, ""))))"#), "{js}");
}

#[test]
fn a_function_of_your_own_called_quote_is_still_yours() {
    // Without the import, `quote` is whatever the file defines.
    let js = compiles(
        r#"from spidder import component, p

def quote(text):
    return "'" + text + "'"

@component
def App():
    return p(quote("hi"))
"#,
    );
    assert!(js.contains(r#"quote("hi")"#), "{js}");
    assert!(!js.contains("pyQuote"), "{js}");
}

#[test]
fn a_name_urllib_parse_has_but_spidder_does_not_compile_is_named_with_those_it_does() {
    let report = error(
        r#"from urllib.parse import quote, urljoin
from spidder import component, p

@component
def App():
    return p(quote("a"))
"#,
    );
    assert!(
        report.contains("`urljoin` from `urllib.parse` is not supported yet. From `urllib.parse`, spidder compiles `quote`, `quote_plus`, `urlencode`"),
        "{report}"
    );
    assert!(report.contains("app.py:1:"), "{report}");
}

#[test]
fn a_mistake_in_the_arguments_is_a_compile_error_in_python_terms() {
    let call = |args: &str| {
        error(&format!(
            "from urllib.parse import quote\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(quote({args}))\n"
        ))
    };
    assert!(call("").contains("`quote()` needs `string`"), "{}", call(""));
    assert!(call(r#""a", "/", "x""#).contains("`quote()` takes 1 to 2 arguments, found 3"), "{}", call(r#""a", "/", "x""#));
    assert!(
        call(r#""a", encoding="latin-1""#)
            .contains("`quote()` has no argument `encoding` that spidder compiles. It takes `string`, `safe`"),
        "{}",
        call(r#""a", encoding="latin-1""#)
    );
    assert!(call(r#""a", "/", safe="""#).contains("`quote()` got two values for `safe`"), "{}", call(r#""a", "/", safe="""#));
    assert!(call("*parts").contains("not unpacked with `*`"), "{}", call("*parts"));
}

#[test]
fn calling_it_through_the_module_works_once_the_module_is_imported() {
    let js = compiles(
        r#"import urllib.parse
import urllib.parse as up
from spidder import component, p

@component
def App():
    return p(urllib.parse.quote("a b"), up.urlencode({"q": "x"}))
"#,
    );
    assert!(js.contains(r#"__rt.pyQuote("a b", "/")"#), "{js}");
    assert!(js.contains(r#"__rt.pyUrlencode(({"q": "x"}), false, "")"#), "{js}");
}

#[test]
fn calling_it_through_a_module_not_imported_says_how_to_import_it() {
    let report = error(
        r#"from spidder import component, p

@component
def App():
    return p(urllib.parse.quote("a b"))
"#,
    );
    assert!(
        report.contains("call `quote` by its own name: write `from urllib.parse import quote`, then `quote(...)`"),
        "{report}"
    );
}

#[test]
fn a_prop_of_the_same_name_hides_the_import_as_it_would_in_python() {
    let report = error(
        r#"from urllib.parse import quote
from spidder import component, p

@component
def Card(quote: str):
    return p(quote("a"))
"#,
    );
    // `quote` is the prop, a string here, not Python's function.
    assert!(!report.contains("pyQuote"), "{report}");
    let js = compiles(
        r#"from urllib.parse import quote
from spidder import component, p

@component
def Card(quote: str):
    return p(quote)
"#,
    );
    assert!(!js.contains("pyQuote"), "{js}");
}
