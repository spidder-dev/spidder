//! Functions kept in a dict, `{"key": "total", "format": money}`, and called
//! from it, `column["format"](value)`. What they answer is checked against
//! CPython by tests/helpers.mjs, and in a page by tests/browser/testing.html.

use spidder_compiler::{compile, compile_release};

const START: &str = "from spidder import component, button, div, p, state\n\n\ndef money(value, sign=\"$\"):\n    return f\"{sign}{value:.2f}\"\n\n\n";

fn compiles(source: &str) -> String {
    let source = format!("{START}{source}");
    compile(&source).unwrap_or_else(|err| panic!("{}", err.report(&source, "app.py")))
}

fn fails(source: &str) -> String {
    let source = format!("{START}{source}");
    compile(&source).expect_err("should not compile").report(&source, "app.py")
}

/// Compact: no spaces, so a test reads the shape, not the indentation.
fn tight(js: &str) -> String {
    js.split_whitespace().collect()
}

#[test]
fn a_dict_holds_a_helper_by_its_name() {
    let js = tight(&compiles("COLUMN = {\"key\": \"total\", \"format\": money}\n\n@component\ndef App():\n    return p(COLUMN[\"format\"](2))\n"));
    assert!(js.contains(r#"COLUMN=({"key":"total","format":money});"#), "{js}");
    assert!(js.contains(r#"__rt.pyCall(__rt.pyKey(COLUMN,"format"),2)"#), "{js}");
}

#[test]
fn a_dict_with_other_keys_holds_one_too() {
    let js = tight(&compiles("SHOWN = {1: money}\n\n@component\ndef App():\n    return p(SHOWN[1](2))\n"));
    assert!(js.contains("__rt.pyDictOf([1,money])"), "{js}");
}

#[test]
fn a_dict_holds_a_lambda_that_reads_state() {
    let js = tight(&compiles(
        "@component\ndef App():\n    unit, set_unit = state(\"%\")\n    column = {\"format\": lambda value: f\"{value}{unit}\"}\n    return p(column[\"format\"](5))\n",
    ));
    assert!(js.contains(r#""format":((value)=>"#) && js.contains("unit.get()"), "{js}");
}

#[test]
fn a_release_keeps_the_helper_a_dict_holds() {
    let source = format!("{START}COLUMN = {{\"format\": money}}\n\n@component\ndef App():\n    return p(COLUMN[\"format\"](2))\n");
    let js = compile_release(&source).unwrap_or_else(|err| panic!("{}", err.report(&source, "app.py")));
    assert!(js.contains(".2f") && js.contains("object is not callable"), "{js}");
}

#[test]
fn an_app_that_calls_none_ships_nothing_for_it() {
    let source = format!("{START}@component\ndef App():\n    return p(money(2))\n");
    let js = compile_release(&source).unwrap_or_else(|err| panic!("{}", err.report(&source, "app.py")));
    assert!(!js.contains("object is not callable"), "{js}");
}

#[test]
fn values_go_in_order_without_names() {
    for call in ["COLUMN[\"format\"](2, sign=\"€\")", "COLUMN[\"format\"](*[2])", "COLUMN[\"format\"](**{\"value\": 2})"] {
        let said = fails(&format!("COLUMN = {{\"format\": money}}\n\n@component\ndef App():\n    return p({call})\n"));
        assert!(said.contains("takes its values in order"), "{said}");
    }
}

#[test]
fn a_helper_elsewhere_says_where_it_can_go() {
    let said = fails("@component\ndef App():\n    return p(money)\n");
    assert!(said.contains("keep it in a dict, `{\"format\": money}`"), "{said}");
}

#[test]
fn a_name_of_the_components_own_hides_the_helper() {
    // The prop, not the helper of the same name.
    let js = tight(&compiles("@component\ndef App(money=1):\n    return p(str({\"format\": money}))\n"));
    assert!(js.contains(r#"{"format":money()}"#) || js.contains(r#"{"format":props.money()}"#) || !js.contains(r#"{"format":money}"#), "{js}");
}

#[test]
fn brackets_on_elements_still_give_classes() {
    let js = compiles("@component\ndef App():\n    return div[\"flex gap-2\"](p(\"Hi\"))\n");
    assert!(js.contains("flex gap-2") && !js.contains("pyCall"), "{js}");
}
