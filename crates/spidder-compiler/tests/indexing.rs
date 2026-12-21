//! `d["key"]` and `xs[0]`: a missing key raises KeyError and a position
//! past either end IndexError, as in Python, where they once gave `None`.
//! What each form compiles to; what they answer is checked against CPython by
//! tests/helpers.mjs and tests/python-semantics.mjs.

use spidder_compiler::{compile, compile_release};

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

/// A helper `f(row, xs)` whose body is `body`, called by a component.
fn helper(body: &str) -> String {
    let body: String = body.lines().map(|line| format!("    {line}\n")).collect();
    format!("from spidder import component, p\n\ndef f(row, xs):\n{body}\n@component\ndef E():\n    return p(str(f({{}}, [1])))\n")
}

#[test]
fn a_literal_key_is_read_with_a_check() {
    let js = compiles(&helper("return row[\"name\"]"));
    assert!(js.contains(r#"return __rt.pyKey(row, "name");"#), "{js}");
}

#[test]
fn the_key_proto_takes_the_full_check() {
    // Every object has a `__proto__`, so the quick check would find one.
    let js = compiles(&helper("return row[\"__proto__\"]"));
    assert!(js.contains(r#"return __rt.pyAt(row, "__proto__");"#), "{js}");
}

#[test]
fn a_literal_position_is_read_with_a_check() {
    let js = compiles(&helper("ys = [1, 2]\nreturn [ys[0], ys[-1]]"));
    assert!(js.contains("__rt.pyPosition(ys, 0)") && js.contains("__rt.pyPosition(ys, -1)"), "{js}");
    // Of a value of unknown kind, a dict's key or a list's position.
    let js = compiles(&helper("return xs[0]"));
    assert!(js.contains("return __rt.pyItem(xs, 0);"), "{js}");
}

#[test]
fn a_view_reads_state_with_the_same_checks() {
    let js = compiles(
        "from spidder import component, state, p, div\n\n@component\ndef App():\n    \
         user, set_user = state({\"name\": \"Ada\"})\n    tags, set_tags = state([\"a\"])\n    \
         return div(p(user[\"name\"]), p(tags[0]))\n",
    );
    assert!(js.contains(r#"__rt.pyKey(user.get(), "name")"#), "{js}");
    assert!(js.contains("__rt.pyPosition(tags.get(), 0)"), "{js}");
}

#[test]
fn what_the_compiler_knows_is_there_is_read_plainly() {
    // A class attribute, and a part of a loop's row, are surely there.
    let js = compiles(
        "from enum import Enum\nfrom spidder import component, state, ul, li\n\nclass Color(Enum):\n    RED = \"red\"\n\n\
         @component\ndef App():\n    todos, set_todos = state([\"a\"])\n    \
         return ul([li(f\"{i} {t} {Color.RED.value}\", key=t) for i, t in enumerate(todos)])\n",
    );
    assert!(js.contains(r#"Color["RED"]"#), "{js}");
    assert!(js.contains(".at(0)") && js.contains(".at(1)"), "{js}");
    assert!(!js.contains("pyKey(Color"), "{js}");
}

#[test]
fn a_release_ships_the_checks_only_when_an_app_reads_with_them() {
    let source = "from spidder import component, state, p\n\n@component\ndef App():\n    \
                  n, set_n = state(0)\n    return p(n)\n";
    let js = compile_release(source).expect("compiles");
    assert!(!js.contains("pyKey") && !js.contains("pyPosition"), "{js}");
    let source = "from spidder import component, state, p\n\n@component\ndef App():\n    \
                  user, set_user = state({\"name\": \"Ada\"})\n    return p(user[\"name\"])\n";
    let js = compile_release(source).expect("compiles");
    assert!(js.contains("function pyKey("), "{js}");
}
