//! `unique_id()` and `focus()`: what they compile to, where they may go, and
//! the errors for a mistake. tests/browser/ids.html runs them in a browser.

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

#[test]
fn unique_id_is_a_plain_value_made_once() {
    let js = compiles(&app(
        "field = unique_id(\"field\")\nplain = unique_id()\ncount, set_count = state(0)",
        "input(id=field, aria_describedby=f\"{field}-error\", title=plain)",
    ));
    assert!(js.contains(r#"const field = __rt.uniqueId("field");"#), "{js}");
    assert!(js.contains("const plain = __rt.uniqueId();"), "{js}");
    // Made before the state, and read as a variable, not a signal.
    assert!(js.find("uniqueId(\"field\")") < js.find("count"), "{js}");
    assert!(!js.contains("field()") && !js.contains("plain()"), "{js}");
}

#[test]
fn a_computed_value_can_build_on_an_id() {
    let js = compiles(&app("field = unique_id(\"field\")\nerror_id = f\"{field}-error\"", "span(\"x\", id=error_id)"));
    assert!(js.contains("const error_id = __rt.computed("), "{js}");
}

#[test]
fn unique_id_goes_on_a_line_of_the_body() {
    let report = error(&app("", "input(id=unique_id())"));
    assert!(report.contains("`unique_id()` goes on a line of its own in a component's body"), "{report}");

    let helper = "def label_for(name):\n    return unique_id(name)\n\n";
    let report = error(&format!("{helper}{}", app("", "p(label_for(\"a\"))")));
    assert!(report.contains("`unique_id()` goes on a line of its own"), "{report}");
}

#[test]
fn unique_id_takes_one_name_and_at_most_a_string() {
    let report = error(&app("a, b = unique_id()", "p(a)"));
    assert!(report.contains("give it one name"), "{report}");
    let report = error(&app("name = \"x\"\nfield = unique_id(name)", "p(field)"));
    assert!(report.contains("takes nothing, or a string"), "{report}");
    let report = error(&app("field = unique_id(\"a\", \"b\")", "p(field)"));
    assert!(report.contains("takes nothing, or a string"), "{report}");
    let report = error(&app("field = unique_id(prefix=\"a\")", "p(field)"));
    assert!(report.contains("takes nothing, or a string"), "{report}");
}

#[test]
fn an_id_does_not_reuse_a_name() {
    let report = error(&app("field = unique_id()\nfield = unique_id()", "p(field)"));
    assert!(report.contains("field"), "{report}");
    let source = "@component\ndef App(field: str):\n    field = unique_id()\n    return p(field)\n";
    let report = error(source);
    assert!(report.contains("field"), "{report}");
}

#[test]
fn focus_is_an_action() {
    let js = compiles(&app(
        "field = unique_id(\"field\")",
        "button(\"Go\", on_click=lambda: focus(field))",
    ));
    assert!(js.contains("__rt.focus(field)"), "{js}");

    let js = compiles(&app("box = unique_id()\non_mount(lambda: focus(box))", "input(id=box)"));
    assert!(js.contains("__rt.onMount(() => __rt.focus(box))"), "{js}");
}

#[test]
fn focus_takes_one_id() {
    let report = error(&app("", "button(\"Go\", on_click=lambda: focus())"));
    assert!(report.contains("`focus()` takes one id"), "{report}");
    let report = error(&app("", "button(\"Go\", on_click=lambda: focus(\"a\", \"b\"))"));
    assert!(report.contains("`focus()` takes one id"), "{report}");
}

#[test]
fn focus_goes_in_a_handler() {
    let report = error(&app("", "p(focus(\"a\"))"));
    assert!(report.contains("goes in an event handler"), "{report}");
}

#[test]
fn a_callback_named_focus_is_the_components_own() {
    let source = "from typing import Callable\n\n@component\ndef Item(focus: Callable[[], None]):\n    return button(\"Go\", on_click=lambda: focus())\n";
    let js = compiles(source);
    assert!(!js.contains("__rt.focus"), "{js}");
}

#[test]
fn a_js_function_named_focus_is_the_apps_own() {
    let source = format!("@js(\"./dom.js\")\ndef focus(selector: str): ...\n\n{}", app("", "button(\"Go\", on_click=lambda: focus(\"#name\"))"));
    let js = compiles(&source);
    assert!(!js.contains("__rt.focus"), "{js}");
}

#[test]
fn a_helper_named_unique_id_is_the_apps_own() {
    let source = format!("def unique_id(name):\n    return name + \"-1\"\n\n{}", app("", "p(unique_id(\"a\"))"));
    let js = compiles(&source);
    assert!(!js.contains("__rt.uniqueId"), "{js}");
}

#[test]
fn a_release_ships_them_only_when_used() {
    let without = compile_release(&app("", "p(\"hi\")")).expect("compiles");
    assert!(!without.contains("uniqueId") && !without.contains("focusNow"), "{without}");

    let with = compile_release(&app(
        "box = unique_id()",
        "input(id=box, on_keydown=lambda key: focus(box) if key == \"Enter\" else None)",
    ))
    .expect("compiles");
    assert!(with.contains("uniqueId") && with.contains("focusNow"), "{with}");
}
