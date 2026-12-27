//! A file saved with Windows line endings, `\r\n`, is the same program as
//! one saved with `\n`: CPython translates newlines as it reads a source
//! file, so a triple-quoted string never holds the file's own endings. A
//! `\r` alone, as old Macs wrote, is a newline too.

use spidder_compiler::compile;

/// Compiles `source` saved with `ending` at the end of each line.
fn saved_with(ending: &str, source: &str) -> String {
    let source = source.replace('\n', ending);
    compile(&source).unwrap_or_else(|err| panic!("{}", err.report(&source, "app.py")))
}

/// What `source` compiles to, which must not depend on its line endings.
fn compiles(source: &str) -> String {
    let js = saved_with("\n", source);
    assert_eq!(saved_with("\r\n", source), js, "saved with \\r\\n");
    assert_eq!(saved_with("\r", source), js, "saved with \\r");
    js
}

#[test]
fn a_triple_quoted_string_holds_newlines() {
    let js = compiles(
        r#"from spidder import component, p, pre

TEXT = """a
b"""

def shown(name: str) -> str:
    return r'''raw \d
''' + name

@component
def App():
    return pre("""one
two""", p(f"{len(TEXT)}"), p(shown("x")))
"#,
    );
    assert!(js.contains(r#"export const TEXT = "a\nb";"#), "{js}");
    assert!(js.contains(r#""raw \\d\n""#), "{js}");
    assert!(js.contains(r#""one\ntwo""#), "{js}");
}

#[test]
fn a_triple_quoted_f_string_holds_newlines() {
    let js = compiles(
        r#"from spidder import component, pre, state

@component
def App():
    n, set_n = state(1)
    return pre(f"""n is
{n:>3}
{'''c
d''' if n else "e"}""" """
end""")
"#,
    );
    assert!(js.contains(r#""n is\n""#), "{js}");
    assert!(js.contains(r#""c\nd""#), "{js}");
    assert!(js.contains(r#""\nend""#), "{js}");
}

#[test]
fn the_code_a_self_documenting_f_string_shows_holds_newlines() {
    let js = compiles(
        r#"from spidder import component, pre, state

@component
def App():
    n, set_n = state(1)
    return pre(f"""{
n  # why
=}""")
"#,
    );
    assert!(js.contains(r#""\nn  \n=""#), "{js}");
}

#[test]
fn an_escape_stays_as_it_is_written() {
    let js = compiles(
        r#"from spidder import component, p

PLAIN = "a\r\nb"
BOTH = """a\r\nb\x0d
c\
d"""
RAW = r"""a\r\n
b"""

@component
def App():
    return p(f"""{PLAIN}\r
{BOTH}""", RAW)
"#,
    );
    assert!(js.contains(r#"export const PLAIN = "a\r\nb";"#), "{js}");
    assert!(js.contains(r#"export const BOTH = "a\r\nb\r\ncd";"#), "{js}");
    assert!(js.contains(r#"export const RAW = "a\\r\\n\nb";"#), "{js}");
    assert!(js.contains(r#"__rt.str(PLAIN) + "\r\n" + __rt.str(BOTH)"#), "{js}");
}

#[test]
fn an_error_after_a_string_is_where_it_is_in_the_file() {
    let source = "from spidder import component, p\n\nTEXT = \"\"\"a\nb\n\"\"\"\n\n@component\ndef App():\n    return p(TEXT, nope)\n";
    let windows = source.replace('\n', "\r\n");
    let err = compile(&windows).expect_err("should reject");
    assert_eq!(&windows[err.offset.to_usize()..][..4], "nope");
    assert_eq!(err.report(&windows, "app.py"), compile(source).expect_err("should reject").report(source, "app.py"));
}
