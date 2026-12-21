//! Props that build elements: a component declares `cell: Callable[[dict,
//! str], Element] = None` and calls `cell(row, key)` in its view; a caller
//! passes a lambda that builds elements there, or gives `None` for the
//! component's own. Each mistake is a compile error at its line.

use spidder_compiler::compile;
use spidder_compiler::explain::explain;

const GRID: &str = r#"from typing import Callable, Optional
from spidder import component, state, Element, div, table, tr, td, span, button

@component
def Grid(rows: list, cell: Callable[[dict, str], Element] = None):
    return table(children=[
        tr(td(cell(row, "name") or span(row["name"]) if cell else span(row["name"])), key=row["id"])
        for row in rows
    ])
"#;

fn compiles(app: &str) -> String {
    let source = format!("{GRID}\n{app}");
    compile(&source).unwrap_or_else(|err| panic!("{}", err.report(&source, "app.py")))
}

fn error(app: &str) -> String {
    let source = format!("{GRID}\n{app}");
    let err = compile(&source).expect_err("should reject");
    err.report(&source, "app.py")
}

#[test]
fn the_component_calls_it_with_live_values_and_its_own_as_the_fallback() {
    let js = compiles("@component\ndef App():\n    return Grid([])\n");
    assert!(js.contains("const cell = __props.cell ?? null;"), "{js}");
    assert!(js.contains("__rt.when(() => __rt.truthy(cell), () => {"), "{js}");
    assert!(
        js.contains(r#"__rt.pick(cell, [{ get: () => row.get() }, { get: () => "name" }], () => {"#),
        "{js}"
    );
}

#[test]
fn a_lambda_is_a_chooser_over_builds_that_closes_over_the_callers_state() {
    let js = compiles(
        r#"@component
def App():
    people, set_people = state([])
    return Grid(people, cell=lambda row, key: button("Delete", on_click=lambda: set_people([])) if row["old"] else None)
"#,
    );
    assert!(js.contains("cell: (row, key) => {\n    const __build"), "{js}");
    assert!(js.contains(r#"return () => (__rt.truthy(__rt.pyKey(row.get(), "old")) ? __build"#), "{js}");
    assert!(js.contains(": null);"), "{js}");
    assert!(js.contains("set_people([])"), "{js}");
}

#[test]
fn every_way_of_writing_the_hint_makes_a_builder() {
    for hint in [
        "Callable[[dict, str], Element]",
        "Callable[[dict, str], Element | None]",
        "Callable[[dict, str], Optional[Element]]",
        "Callable[[dict, str], Element] | None",
        "Optional[Callable[[dict, str], Element]]",
        "Callable[..., Element]",
    ] {
        let source = format!(
            "from typing import Callable, Optional\nfrom spidder import component, Element, div, span\n\n\
             @component\ndef Box(cell: {hint} = None):\n    return div(cell({{}}, \"k\") or span(\"own\"))\n"
        );
        let js = compile(&source).unwrap_or_else(|err| panic!("{hint}: {}", err.report(&source, "app.py")));
        assert!(js.contains("__rt.pick(cell,"), "{hint}: {js}");
    }
}

#[test]
fn a_callable_that_returns_something_else_is_still_a_callback() {
    let source = "from typing import Callable\nfrom spidder import component, div, button\n\n\
                  @component\ndef Box(on_pick: Callable[[str], None] = None):\n    \
                  return div(button(\"x\", on_click=lambda: on_pick(\"x\")))\n";
    let js = compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    assert!(!js.contains("__rt.pick"), "{js}");
}

#[test]
fn passing_it_on_forwards_the_callers_lambda() {
    let js = compiles(
        "@component\ndef Framed(rows: list, cell: Callable[[dict, str], Element] = None):\n    \
         return div(Grid(rows, cell=cell))\n",
    );
    assert!(js.contains("Grid({ rows: () => rows(), cell: cell })"), "{js}");
}

#[test]
fn mistakes_are_compile_errors_that_say_what_to_write() {
    let cases = [
        (
            "@component\ndef App():\n    return Grid([], cell=lambda row: span(\"x\"))\n",
            "`cell` is called with 2 argument(s), so its lambda takes 2, found 1",
        ),
        (
            "@component\ndef App():\n    return Grid([], cell=span(\"x\"))\n",
            "`cell` builds elements, so it takes a lambda that returns them (or `None`)",
        ),
        (
            "@component\ndef App():\n    return Grid([], cell=lambda row, key=1: span(\"x\"))\n",
            "`cell` builds elements, so it takes a lambda",
        ),
        (
            "@component\ndef Box(cell: Callable[[str], Element] = 5):\n    return div(cell(\"a\"))\n",
            "`cell` builds elements, so it can only default to `None`",
        ),
        (
            "@component\ndef Box(cell: Callable[[str], Element] = None):\n    return div(cell(\"a\", \"b\"))\n",
            "`cell(...)` takes 1 argument(s), as its hint says, found 2",
        ),
        (
            "@component\ndef Box(cell: Callable[[str], Element] = None):\n    return div(cell(name=\"a\"))\n",
            "`cell(...)` takes its arguments by position",
        ),
        (
            "@component\ndef Box(cell: Callable[[str], Element] = None):\n    return div(str(cell(\"a\")))\n",
            "`cell` builds elements: call it where they go in the view",
        ),
        (
            "@component\ndef Box(cell: Callable[[str], Element] = None):\n    return div(button(\"x\", disabled=cell))\n",
            "`cell` builds elements: call it where they go in the view",
        ),
        (
            "@component\ndef Box(cell: Callable[[str], Element] = None):\n    return div(Grid([], cell=cell))\n",
            "`cell` is called with 2 argument(s), so its lambda takes 2, found 1",
        ),
    ];
    for (app, expected) in cases {
        let report = error(app);
        assert!(report.contains(expected), "{app}\n--- expected {expected:?} in:\n{report}");
    }
}

#[test]
fn explain_shows_the_lambdas_values_and_what_they_write() {
    let app = r#"@component
def App():
    people, set_people = state([])
    return Grid(people, cell=lambda row, key: button(row["name"]) if row["old"] else None)
"#;
    let source = format!("{GRID}\n{app}");
    let report = explain(&source, "app.py").unwrap_or_else(|err| panic!("{}", err.report(&source, "app.py")));
    assert!(report.contains("row"), "{report}");
    assert!(report.contains("which branch of Grid's `cell` builds"), "{report}");
    assert!(report.contains("inside Grid's `cell`"), "{report}");
    assert!(report.contains("argument 1 of `cell`"), "{report}");
}
