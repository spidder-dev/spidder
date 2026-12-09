//! End-to-end compiler tests: analysis, codegen and error quality.

use spidder_compiler::ir::{CompareOp, Expr, LogicalOp, Node};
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
fn if_statements_point_to_the_supported_form() {
    let source = "@component\ndef Broken():\n    if True:\n        pass\n    return div()\n";
    let err = compile(source).expect_err("should reject");
    // Teaching the working syntax is kinder than "unsupported statement".
    let message = err.to_string();
    assert!(message.contains("runs once"), "{message}");
    assert!(message.contains("if is_open else"), "{message}");
}

#[test]
fn for_loops_point_to_comprehensions() {
    let source = "@component\ndef Broken():\n    for x in y:\n        pass\n    return div()\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("ul([li(t) for t in todos])"), "{err}");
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

// --- Conditional rendering ----------------------------------------------

const TOGGLE: &str = r#"
@component
def Toggle():
    is_open, set_open = state(False)
    return div(
        button("t", on_click=lambda: set_open(not is_open)),
        p("Open") if is_open else p("Closed"),
    )
"#;

fn children(ir: &spidder_compiler::ComponentIR) -> &[Node] {
    match &ir.root {
        Node::Element { children, .. } => children,
        other => panic!("expected an element root, got {other:?}"),
    }
}

#[test]
fn ternary_in_child_position_becomes_show() {
    let ir = analyse::analyse(TOGGLE).expect("should analyse");
    let Node::Show { test, then, otherwise } = &children(&ir)[1] else {
        panic!("expected a Show node, got {:?}", children(&ir)[1]);
    };
    assert_eq!(test.dependencies(), vec!["is_open".to_string()]);
    assert!(then.is_some() && otherwise.is_some());
}

#[test]
fn else_none_renders_nothing() {
    let source = r#"
@component
def Warn():
    n, set_n = state(0)
    return div(span("Too many") if n > 3 else None)
"#;
    let ir = analyse::analyse(source).expect("should analyse");
    let Node::Show { otherwise, .. } = &children(&ir)[0] else { panic!("expected Show") };
    assert!(otherwise.is_none());
    let js = compile(source).expect("should compile");
    assert!(js.contains("}, null);"), "None branch should emit null:\n{js}");
}

#[test]
fn hidden_branches_are_lazy_closures() {
    let js = compile(TOGGLE).expect("should compile");
    // Each branch is a builder closure, so a hidden branch is never built.
    assert!(js.contains("__rt.when(() => is_open.get(), () => {"), "{js}");
    assert_eq!(js.matches("__rt.when(").count(), 1);
}

#[test]
fn text_only_ternary_rewrites_one_text_node() {
    let source = r#"
@component
def Label():
    on, set_on = state(False)
    return button("On" if on else "Off")
"#;
    let js = compile(source).expect("should compile");
    // Same shape on both sides: rewrite text rather than swapping nodes.
    assert!(!js.contains("__rt.when("), "{js}");
    assert!(js.contains(r#"(on.get() ? "On" : "Off")"#), "{js}");
}

#[test]
fn equality_compiles_to_strict_equality() {
    let source = r#"
@component
def Eq():
    n, set_n = state(0)
    return div(p("zero") if n == 0 else p("other"))
"#;
    let js = compile(source).expect("should compile");
    // Loose `==` would make `0 == ""` true in output while false in Python.
    assert!(js.contains("(n.get() === 0)"), "{js}");
    assert!(!js.contains(" == "), "{js}");
}

#[test]
fn chained_comparisons_expand_like_python() {
    let source = r#"
@component
def Range():
    n, set_n = state(5)
    return div(p("in range") if 0 < n < 10 else None)
"#;
    let ir = analyse::analyse(source).expect("should analyse");
    let Node::Show { test, .. } = &children(&ir)[0] else { panic!("expected Show") };
    let Expr::Logical { op: LogicalOp::And, operands, .. } = test else {
        panic!("`0 < n < 10` should become an `and`, got {test:?}");
    };
    assert_eq!(operands.len(), 2);
    assert!(matches!(operands[0], Expr::Compare { op: CompareOp::Lt, .. }));
    let js = compile(source).expect("should compile");
    assert!(js.contains("((0 < n.get()) && (n.get() < 10))"), "{js}");
}

#[test]
fn not_and_boolean_operators_compile() {
    let source = r#"
@component
def Logic():
    a, set_a = state(True)
    b, set_b = state(False)
    name, set_name = state("")
    return div(
        button("x", on_click=lambda: set_a(not a)),
        p("both") if a and b else None,
        p(name or "Anonymous"),
    )
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("set_a((!a.get()))"), "{js}");
    assert!(js.contains("(a.get() && b.get())"), "{js}");
    assert!(js.contains(r#"(name.get() || "Anonymous")"#), "{js}");
}

#[test]
fn is_none_compiles() {
    let source = r#"
@component
def Maybe():
    v, set_v = state(None)
    return div(p("empty") if v is None else p("set"))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("(v.get() === null)"), "{js}");
}

#[test]
fn membership_tests_use_python_semantics() {
    let source = r#"
@component
def Member():
    v, set_v = state("a")
    tags, set_tags = state(["x"])
    return div(p("yes") if v in "abc" else None, p("no") if v not in tags else None)
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"__rt.contains("abc", v.get())"#), "{js}");
    assert!(js.contains("(!__rt.contains(tags.get(), v.get()))"), "{js}");
}

#[test]
fn nested_conditionals_nest() {
    let source = r#"
@component
def Nested():
    a, set_a = state(True)
    b, set_b = state(True)
    return div((p("A") if b else p("B")) if a else None)
"#;
    let ir = analyse::analyse(source).expect("should analyse");
    let Node::Show { then: Some(inner), .. } = &children(&ir)[0] else { panic!("outer Show") };
    assert!(matches!(inner.as_ref(), Node::Show { .. }), "inner should be Show");
    let js = compile(source).expect("should compile");
    assert_eq!(js.matches("__rt.when(").count(), 2);
}

// --- Identifier safety --------------------------------------------------

#[test]
fn runtime_is_namespaced_so_state_names_cannot_shadow_it() {
    let source = r#"
@component
def Shadow():
    effect, set_effect = state("x")
    signal, set_signal = state("y")
    return p(effect + signal)
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("import * as __rt from"), "{js}");
    assert!(js.contains("const effect = __rt.signal("), "{js}");
    assert!(js.contains("__rt.effect(() =>"), "{js}");
}

#[test]
fn a_state_named_document_is_renamed() {
    let source = r#"
@component
def Doc():
    document, set_document = state("draft")
    return p(document)
"#;
    let js = compile(source).expect("should compile");
    // Shadowing `document` would break every createElement call after it.
    assert!(js.contains("const document_ = __rt.signal("), "{js}");
    assert!(js.contains("document.createElement"), "{js}");
}

#[test]
fn fstrings_format_values_like_python() {
    let source = r#"
@component
def Fmt():
    on, set_on = state(True)
    return p(f"on={on}")
"#;
    let js = compile(source).expect("should compile");
    // `String(true)` is "true"; Python prints "True".
    assert!(js.contains("__rt.str(on.get())"), "{js}");
    assert!(!js.contains("String("), "{js}");
}

// --- Keyed lists --------------------------------------------------------

const TODOS: &str = r#"
@component
def Todos():
    todos, set_todos = state([{"id": 1, "text": "a"}])
    return ul([li(todo["text"], key=todo["id"]) for todo in todos])
"#;

#[test]
fn comprehension_in_child_position_becomes_each() {
    let ir = analyse::analyse(TODOS).expect("should analyse");
    let Node::Each { source, var, key, row } = &children(&ir)[0] else {
        panic!("expected Each, got {:?}", children(&ir)[0]);
    };
    assert_eq!(var, "todo");
    assert_eq!(source, &Expr::SignalRead("todos".into()));
    // The key is computed from the plain item...
    assert_eq!(key.as_ref().expect("key").dependencies(), Vec::<String>::new());
    // ...while the row reads its item reactively.
    let Node::Element { children: row_children, .. } = row.as_ref() else { panic!("row") };
    let Node::Text(text) = &row_children[0] else { panic!("row text") };
    assert_eq!(text.dependencies(), vec!["todo".to_string()]);
}

#[test]
fn each_emits_key_function_and_row_builder() {
    let js = compile(TODOS).expect("should compile");
    assert!(
        js.contains(r#"__rt.each(() => todos.get(), (todo) => todo["id"], (todo) => {"#),
        "{js}"
    );
    assert!(js.contains(r#"__rt.str(todo.get()["text"])"#), "{js}");
}

#[test]
fn rows_without_key_are_keyed_by_item() {
    let source = r#"
@component
def Tags():
    tags, set_tags = state(["a", "b"])
    return ul([li(tag) for tag in tags])
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("__rt.each(() => tags.get(), null, (tag) => {"), "{js}");
}

#[test]
fn text_rows_are_allowed() {
    let source = r#"
@component
def Words():
    words, set_words = state(["a"])
    return p([w for w in words])
"#;
    let ir = analyse::analyse(source).expect("should analyse");
    let Node::Each { row, .. } = &children(&ir)[0] else { panic!("expected Each") };
    assert!(matches!(row.as_ref(), Node::Text(_)));
}

#[test]
fn filtered_lists_filter_the_source() {
    let source = r#"
@component
def Open():
    todos, set_todos = state([{"id": 1, "done": False}])
    return ul([li(t["id"], key=t["id"]) for t in todos if not t["done"]])
"#;
    let js = compile(source).expect("should compile");
    assert!(
        js.contains(r#"__rt.each(() => todos.get().filter((t) => (!__rt.truthy(t["done"]))), (t) => t["id"], (t) => {"#),
        "{js}"
    );
}

#[test]
fn loop_variables_shadow_signals() {
    let source = r#"
@component
def Shadow():
    item, set_item = state("outer")
    items, set_items = state(["a"])
    return ul([li(item) for item in items])
"#;
    let ir = analyse::analyse(source).expect("should analyse");
    let Node::Each { row, .. } = &children(&ir)[0] else { panic!("expected Each") };
    let Node::Element { children: row_children, .. } = row.as_ref() else { panic!("row") };
    // Inside the row, `item` is the row's item, as in Python.
    assert_eq!(row_children[0], Node::Text(Expr::SignalRead("item".into())));
}

#[test]
fn key_must_not_read_state() {
    let source = r#"
@component
def Bad():
    n, set_n = state(0)
    xs, set_xs = state([1])
    return ul([li(x, key=n) for x in xs])
"#;
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("stays stable"), "{err}");
}

#[test]
fn key_outside_a_list_is_rejected() {
    let source = "@component\ndef Bad():\n    return div(\"x\", key=1)\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("only applies to the element a list comprehension"), "{err}");
}

#[test]
fn conditional_row_roots_are_rejected() {
    let source = r#"
@component
def Bad():
    xs, set_xs = state([1])
    return ul([li(x) if x else None for x in xs])
"#;
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("Wrap it in an element"), "{err}");
}

#[test]
fn in_place_mutation_is_rejected_with_the_fix() {
    let source = r#"
@component
def Bad():
    todos, set_todos = state([])
    return button("add", on_click=lambda: todos.append("x"))
"#;
    let err = compile(source).expect_err("should reject");
    let message = err.to_string();
    assert!(message.contains("`todos.append(...)` changes the value in place"), "{message}");
    assert!(message.contains("`set_todos(todos + [item])`"), "{message}");
}

#[test]
fn list_concatenation_inlines_literals() {
    let source = r#"
@component
def Add():
    todos, set_todos = state([])
    return button("add", on_click=lambda: set_todos(todos + ["new"]))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"set_todos([...todos.get(), "new"])"#), "{js}");
}

#[test]
fn concatenating_a_list_and_a_string_is_a_type_error() {
    let source = r#"
@component
def Bad():
    todos, set_todos = state([])
    return button("x", on_click=lambda: set_todos(todos + "oops"))
"#;
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("TypeError"), "{err}");
}

#[test]
fn truthiness_wraps_only_collections() {
    let source = r#"
@component
def T():
    flag, set_flag = state(False)
    items, set_items = state([])
    return div(
        button("a", on_click=lambda: set_flag(not flag)),
        p("empty") if not items else None,
    )
"#;
    let js = compile(source).expect("should compile");
    // A bool needs no help; a list does, since `![]` is false in JavaScript.
    assert!(js.contains("set_flag((!flag.get()))"), "{js}");
    assert!(js.contains("(!__rt.truthy(items.get()))"), "{js}");
}

#[test]
fn equality_on_collections_compares_by_value() {
    let source = r#"
@component
def E():
    a, set_a = state([1])
    b, set_b = state([1])
    n, set_n = state(0)
    return div(p("same") if a == b else None, p("zero") if n == 0 else None)
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("__rt.eq(a.get(), b.get())"), "{js}");
    assert!(js.contains("(n.get() === 0)"), "{js}");
}

#[test]
fn or_on_collections_uses_python_semantics_and_short_circuits() {
    let source = r#"
@component
def O():
    items, set_items = state([])
    return p(len(items or ["fallback"]))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"__rt.or(items.get(), () => ["fallback"])"#), "{js}");
}

#[test]
fn value_comprehensions_filter_and_map() {
    let source = r#"
@component
def C():
    todos, set_todos = state([{"id": 1, "done": False}])
    return div(
        button("clear", on_click=lambda: set_todos([t for t in todos if not t["done"]])),
        button("all", on_click=lambda: set_todos([{**t, "done": True} for t in todos])),
    )
"#;
    let js = compile(source).expect("should compile");
    // Keeping items as-is needs no `.map`.
    assert!(js.contains(r#"todos.get().filter((t) => (!__rt.truthy(t["done"]))))"#), "{js}");
    assert!(js.contains(r#"todos.get().map((t) => ({...t, "done": true}))"#), "{js}");
}

#[test]
fn indexing_supports_keys_and_negative_positions() {
    let source = r#"
@component
def I():
    xs, set_xs = state(["a", "b"])
    return p(xs[-1])
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("xs.get().at(-1)"), "{js}");

    let sliced = "@component\ndef S():\n    xs, set_xs = state([1])\n    return p(xs[1:])\n";
    let err = compile(sliced).expect_err("slices should be rejected");
    assert!(err.to_string().contains("a slice"), "{err}");
}

#[test]
fn builtins_in_child_position_render_as_text() {
    let source = r#"
@component
def L():
    xs, set_xs = state([1, 2])
    return p(len(xs))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("__rt.str(__rt.len(xs.get()))"), "{js}");
}

#[test]
fn unsupported_calls_name_the_supported_builtins() {
    let source = "@component\ndef U():\n    return p(max(1, 2))\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("len, list, reversed, sorted"), "{err}");
}
