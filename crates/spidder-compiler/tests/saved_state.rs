//! `saved_state()`: what it compiles to, and the errors for a mistake.
//! tests/saved-state.mjs opens an app that uses it in a browser.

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
fn it_is_a_signal_kept_under_its_name() {
    let js = compiles(&app(
        "name, set_name = saved_state(\"name\", \"\")",
        "input(value=name, on_input=set_name)",
    ));
    assert!(js.contains(r#"const name = __rt.savedState("name", "");"#), "{js}");
    assert!(js.contains("name.set("), "{js}");
}

#[test]
fn at_the_top_of_a_file_every_component_shares_it() {
    let source = format!(
        "cart, set_cart = saved_state(\"my \\\"cart\\\"\", [])\n\n{}",
        app("", "button(f\"{len(cart)}\", on_click=lambda: set_cart(cart + [1]))")
    );
    let js = compiles(&source);
    assert!(js.contains(r#"const cart = __rt.savedState("my \"cart\"", []);"#), "{js}");
}

#[test]
fn a_def_and_an_optimistic_request_can_set_it() {
    compiles(&app(
        "cart, set_cart = saved_state(\"cart\", [])\n\
         add, adding, error = post(\"/api\", optimistic=lambda item: set_cart(cart + [item]))\n\
         def clear():\n    set_cart([])",
        "div(button(\"Add\", on_click=lambda: add(\"tea\")), button(\"Clear\", on_click=clear))",
    ));
}

#[test]
fn a_release_ships_it_only_when_used() {
    let used = compile_release(&app("a, set_a = saved_state(\"a\", 0)", "button(f\"{a}\", on_click=lambda: set_a(a + 1))")).unwrap();
    assert!(used.contains("spidder-saved:"), "{used}");
    let plain = compile_release(&app("a, set_a = state(0)", "button(f\"{a}\", on_click=lambda: set_a(a + 1))")).unwrap();
    assert!(!plain.contains("spidder-saved") && !plain.contains("localStorage"), "{plain}");
}

#[test]
fn an_app_with_a_function_of_that_name_keeps_it() {
    let source = format!(
        "def saved_state(name):\n    return name + \"!\"\n\n{}",
        app("shown = saved_state(\"a\")", "p(shown)")
    );
    let js = compiles(&source);
    assert!(!js.contains("savedState"), "{js}");
}

#[test]
fn it_takes_a_name_and_a_starting_value() {
    for call in ["saved_state(\"\")", "saved_state()", "saved_state(\"a\", 1, 2)", "saved_state(\"a\", initial=1)", "saved_state(*both)"] {
        let line = format!("kept, set_kept = {call}");
        for source in [app(&line, "p(\"x\")"), format!("{line}\n\n{}", app("", "p(\"x\")"))] {
            let report = error(&source);
            assert!(report.contains("takes the name to keep the value under"), "{call}: {report}");
        }
    }
}

#[test]
fn its_name_is_written_out() {
    for key in ["f\"note-{1}\"", "KEY", "1", "\"\""] {
        let line = format!("kept, set_kept = saved_state({key}, 1)");
        for source in [app(&line, "p(\"x\")"), format!("{line}\n\n{}", app("", "p(\"x\")"))] {
            let report = error(&source);
            assert!(report.contains("written out, in quotes"), "{key}: {report}");
            assert!(report.contains("saved_state(\"notes\", {})"), "{report}");
        }
    }
}

#[test]
fn it_is_given_two_names() {
    let line = "kept = saved_state(\"kept\", 1)";
    assert!(error(&app(line, "p(\"x\")")).contains("must be unpacked into a value and a setter"));
    assert!(error(&format!("{line}\n\n{}", app("", "p(\"x\")"))).contains("must be unpacked into a value and a setter"));
}

#[test]
fn what_a_browser_cannot_keep_is_refused() {
    for (start, found) in [("{1, 2}", "a set"), ("(1, 2)", "a tuple")] {
        let line = format!("kept, set_kept = saved_state(\"kept\", {start})");
        for source in [app(&line, "p(\"x\")"), format!("{line}\n\n{}", app("", "p(\"x\")"))] {
            let report = error(&source);
            assert!(report.contains(&format!("can't keep {found}")), "{report}");
        }
    }
}
