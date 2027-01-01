//! `clipboard()`: what it compiles to, and the errors for a mistake.
//! tests/clipboard.mjs opens an app that uses it in a browser.

use spidder_compiler::{compile, compile_release};

/// `App`, with `body` as the lines before its `return view`.
fn app(body: &str, view: &str) -> String {
    let body: String = body.lines().map(|line| format!("    {line}\n")).collect();
    format!("@component\ndef App():\n{body}    return {view}\n")
}

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    compile(source).expect_err("should reject").report(source, "app.py")
}

const LINE: &str = "copy, copied, error = clipboard()";

#[test]
fn it_is_a_function_and_two_signals() {
    let js = compiles(&app(LINE, "button(\"Copied!\" if copied else \"Copy\", error, on_click=lambda: copy(\"tea\"))"));
    assert!(js.contains("const copied = __rt.signal(false);"), "{js}");
    assert!(js.contains("const error = __rt.signal(null);"), "{js}");
    assert!(js.contains("const copy = __rt.clipboard(copied, error);"), "{js}");
    assert!(js.contains("copy(\"tea\")"), "{js}");
}

#[test]
fn a_def_an_effect_of_a_request_and_a_child_can_copy() {
    compiles(&format!(
        "from typing import Callable\n\n@component\ndef Child(copy: Callable[[str], None]):\n    return button(\"Copy\", on_click=lambda: copy(\"a\"))\n\n{}",
        app(
            &format!("{LINE}\nshare, sharing, problem = post(\"/api/links\", then=lambda link: copy(link))\ndef both():\n    copy(\"b\")\n    share()"),
            "div(Child(copy=copy), button(\"Both\", on_click=both), input(on_input=copy))",
        )
    ));
}

#[test]
fn a_release_ships_it_only_when_used() {
    let used = compile_release(&app(LINE, "button(\"Copy\", on_click=lambda: copy(\"a\"))")).unwrap();
    assert!(used.contains("writeText"), "{used}");
    let plain = compile_release(&app("a, set_a = state(0)", "button(f\"{a}\", on_click=lambda: set_a(a + 1))")).unwrap();
    assert!(!plain.contains("writeText"), "{plain}");
}

#[test]
fn an_app_with_a_function_of_that_name_keeps_it() {
    let source = format!("def clipboard():\n    return \"a board\"\n\n{}", app("shown = clipboard()", "p(shown)"));
    let js = compiles(&source);
    assert!(!js.contains("__rt.clipboard"), "{js}");
}

#[test]
fn it_takes_nothing_and_gives_three_names() {
    for line in [
        "copy = clipboard()",
        "copy, copied = clipboard()",
        "copy, copied, error, more = clipboard()",
        "copy, copied, error = clipboard(\"text\")",
        "copy, copied, error = clipboard(text=\"text\")",
    ] {
        let report = error(&app(line, "p(\"x\")"));
        assert!(report.contains("`clipboard()` takes nothing and gives three values"), "{line}: {report}");
    }
}

#[test]
fn copy_needs_the_text() {
    for call in ["copy()", "copy(\"a\", \"b\")"] {
        let report = error(&app(LINE, &format!("button(\"Copy\", on_click=lambda: {call})")));
        assert!(report.contains("copy"), "{call}: {report}");
    }
}

#[test]
fn a_click_gives_copy_nothing_to_copy() {
    for (body, view) in [
        (LINE.to_string(), "button(\"Copy\", on_click=copy)"),
        (format!("{LINE}\nevery(1, copy)"), "p(\"x\")"),
    ] {
        let report = error(&app(&body, view));
        assert!(report.contains("`copy`"), "{report}");
    }
}

#[test]
fn it_is_declared_in_the_body() {
    for (source, place) in [
        (app("", "button(\"Copy\", on_click=lambda: clipboard())"), "not in a handler"),
        (app("def save():\n    copy, copied, error = clipboard()", "button(\"Copy\", on_click=save)"), "not in a handler"),
        (app("board = [clipboard()]", "p(\"x\")"), "with names for what it gives"),
    ] {
        let report = error(&source);
        assert!(report.contains(place) && report.contains("copy, copied, error = clipboard()"), "{source}{report}");
    }
}

#[test]
fn a_prop_keeps_its_name() {
    let report = error(&app(LINE, "p(\"x\")").replace("App()", "App(copied)"));
    assert!(report.contains("copied"), "{report}");
}
