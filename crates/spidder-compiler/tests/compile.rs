//! End-to-end compiler tests: analysis, codegen and error quality.

use spidder_compiler::ir::{Expr, Node};
use spidder_compiler::{analyse, compile};

const COUNTER: &str = r#"
@component
def Counter():
    count, set_count = state(0)
    return div(
        className="wrap",
        children=[
            h1("Clicks: " + count),
            button("Go", on_click=lambda: set_count(count + 1)),
        ],
    )
"#;

#[test]
fn discovers_signals_and_setters() {
    let ir = analyse::analyse(COUNTER).expect("should analyse");
    assert_eq!(ir.name, "Counter");
    assert_eq!(ir.signals.len(), 1);
    assert_eq!(ir.signals[0].name, "count");
    assert_eq!(ir.signals[0].setter, "set_count");
}

#[test]
fn dependency_tracking_finds_only_real_reads() {
    // The dependency set is the compiler's core job: it decides which node
    // updates when a value changes.
    let dynamic = Expr::Concat(vec![
        Expr::Str("Clicks: ".into()),
        Expr::SignalRead("count".into()),
    ]);
    assert_eq!(dynamic.dependencies(), vec!["count".to_string()]);
    assert!(dynamic.is_dynamic());

    let static_text = Expr::Str("Go".into());
    assert!(static_text.dependencies().is_empty());
    assert!(!static_text.is_dynamic());
}

#[test]
fn dependencies_are_deduplicated() {
    let expr = Expr::Concat(vec![
        Expr::SignalRead("count".into()),
        Expr::Str("/".into()),
        Expr::SignalRead("count".into()),
    ]);
    assert_eq!(expr.dependencies(), vec!["count".to_string()]);
}

#[test]
fn static_text_gets_no_effect() {
    let js = compile(COUNTER).expect("should compile");
    // Exactly one effect: the dynamic <h1>. The static button label must not
    // get one, or we would be paying for updates that can never happen.
    assert_eq!(js.matches("effect(() =>").count(), 1);
    assert!(js.contains(r#"__txt5 = document.createTextNode("Go")"#));
}

#[test]
fn emits_no_virtual_dom_and_runs_body_once() {
    let js = compile(COUNTER).expect("should compile");
    assert!(js.contains("document.createElement"));
    // The model is only honest if nothing diffs or re-renders.
    for forbidden in ["diff", "vdom", "virtual", "render(", "reconcile"] {
        assert!(!js.contains(forbidden), "generated code must not contain `{forbidden}`");
    }
}

#[test]
fn handlers_bind_one_listener_per_event() {
    let js = compile(COUNTER).expect("should compile");
    assert_eq!(js.matches("addEventListener").count(), 1);
    assert!(js.contains(r#"addEventListener("click", () => set_count((count.get() + 1)))"#));
}

#[test]
fn fstrings_become_concatenations() {
    let source = r#"
@component
def Label():
    name, set_name = state("Sam")
    return h1(f"Hi {name}!")
"#;
    let ir = analyse::analyse(source).expect("should analyse");
    let Node::Element { children, .. } = &ir.root else { panic!("expected an element") };
    let Node::Text(expr) = &children[0] else { panic!("expected text") };
    assert_eq!(expr.dependencies(), vec!["name".to_string()]);
}

#[test]
fn numeric_concatenation_stays_numeric() {
    let source = r#"
@component
def Sum():
    n, set_n = state(1)
    return button("x", on_click=lambda: set_n(n + 2))
"#;
    let js = compile(source).expect("should compile");
    // No String() coercion when every part is numeric, so `+` still adds.
    assert!(js.contains("set_n((n.get() + 2))"));
    assert!(!js.contains("String(n.get())"));
}

#[test]
fn escapes_strings_safely() {
    let source = r#"
@component
def Risky():
    return div("</script><b>x</b>")
"#;
    let js = compile(source).expect("should compile");
    // A raw `</script>` in generated output would break out of a script tag.
    assert!(!js.contains("</script>"));
    assert!(js.contains("\\u003c"));
}

// --- Error quality -------------------------------------------------------
// These matter as much as codegen: a compiler whose errors point at WASM
// addresses is unusable by the Python developers this targets.

#[test]
fn reports_unknown_name_with_line_number() {
    let source = "@component\ndef Broken():\n    return h1(missing)\n";
    let err = compile(source).expect_err("should reject");
    let report = err.report(source, "app.py");
    assert!(report.contains("app.py:3:"), "report should name file and line:\n{report}");
    assert!(report.contains("`missing` is not defined"), "{report}");
}

#[test]
fn rejects_unknown_element() {
    let source = "@component\ndef Broken():\n    return marquee(\"hi\")\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("unsupported element `marquee`"));
}

#[test]
fn rejects_unknown_setter() {
    let source =
        "@component\ndef Broken():\n    return button(\"x\", on_click=lambda: nope(1))\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("not a state setter"), "{err}");
}

#[test]
fn unsupported_statements_name_the_v2_feature() {
    let source = "@component\ndef Broken():\n    if True:\n        pass\n    return div()\n";
    let err = compile(source).expect_err("should reject");
    // Pointing at the roadmap is kinder than "unsupported statement".
    assert!(err.to_string().contains("V2"), "{err}");
}

#[test]
fn requires_a_component() {
    let err = compile("def plain():\n    return 1\n").expect_err("should reject");
    assert!(err.to_string().contains("no `@component`"));
}

#[test]
fn syntax_errors_are_reported_as_python() {
    let err = compile("@component\ndef Broken(:\n").expect_err("should reject");
    assert!(err.to_string().contains("could not parse Python"), "{err}");
}
