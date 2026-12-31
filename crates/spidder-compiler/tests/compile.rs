//! End-to-end compiler tests: analysis, codegen and error quality.

use spidder_compiler::ir::{CompareOp, Expr, LogicalOp, Node};
use spidder_compiler::{ComponentIR, analyse, compile};

/// Analyse `source` and return its first component.
fn first(source: &str) -> ComponentIR {
    let module = analyse::analyse(source).expect("should analyse");
    module.components.into_iter().next().expect("at least one component")
}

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
    let ir = first(COUNTER);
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
    let ir = first(source);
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
    let err = err.to_string();
    assert!(err.starts_with("unsupported element `marquee` (supported: div, span, "), "{err}");
    assert!(err.ends_with(" more)"), "{err}");

    // A misspelled one: the suggestion says it all.
    let err = compile("@component\ndef Broken():\n    return buton(\"hi\")\n").expect_err("should reject");
    assert_eq!(err.to_string(), "unsupported element `buton`");
    assert_eq!(err.suggestion.as_deref(), Some("button"));
}

#[test]
fn rejects_unknown_setter() {
    let source =
        "@component\ndef Broken():\n    return button(\"x\", on_click=lambda: nope(1))\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("not a state setter"), "{err}");
}

#[test]
fn async_and_await_say_what_to_use_instead() {
    let instead = "nothing here waits. Load with `data, loading, error = fetch(url)`, send with `send, sending, error = post(url)`";
    let app = |body: &str| format!("@component\ndef App():\n{body}    return button(\"Load\")\n");
    for (body, line) in [
        ("    async def load():\n        pass\n", 3),
        ("    await load()\n", 3),
        ("    users = await load()\n", 3),
        ("    def load():\n        await ask()\n", 4),
        ("    def load():\n        users = await ask()\n", 4),
        ("    def load():\n        async def ask():\n            pass\n", 4),
    ] {
        rejects(&app(body), instead, line);
    }
}

#[test]
fn a_request_in_a_handler_says_where_it_goes() {
    let in_def = |line: &str| format!("@component\ndef App():\n    def save():\n        {line}\n    return button(\"Save\", on_click=save)\n");
    let body = "goes on a line of the component's body, not in a handler";
    rejects(&in_def("send, saving, error = put(\"/api/x\")"), body, 4);
    rejects(
        &in_def("send, saving, error = put(\"/api/x\")"),
        "`send, sending, error = put(\"/api/x\")` declares the request once, and the handler calls `send(...)`",
        4,
    );
    rejects(&in_def("post(\"/api/x\")"), "`post()` goes on a line", 4);
    rejects(&in_def("rows, loading, error, reload = fetch(url)"), "`data, loading, error, reload = fetch(...)` loads it, and a handler calls `reload()`", 4);
    rejects(&in_def("text, reading, error = read_text(file)"), "`read_text()` goes on a line", 4);
    let lambda = "@component\ndef App():\n    return button(\"Remove\", on_click=lambda: delete(\"/api/x\"))\n";
    rejects(lambda, "`delete()` goes on a line", 3);
    // An app's own `put` is its own.
    let own = "def put(url):\n    return url\n\n@component\ndef App():\n    def save():\n        put(\"/api/x\")\n    return button(\"Save\", on_click=save)\n";
    compile(own).expect("an app's own put()");
    // So is a `def` of the component's, called from a lambda or a handler.
    for name in ["delete", "post", "put", "patch", "fetch", "read_text"] {
        let own = format!(
            "@component\ndef Files():\n    files, set_files = state([\"a\", \"b\"])\n    def {name}(n):\n        set_files([f for f in files if f != n])\n    def clear():\n        {name}(\"a\")\n    return div(button(\"x\", on_click=lambda: {name}(\"b\")), button(\"Clear\", on_click=clear))\n"
        );
        let js = compile(&own).unwrap_or_else(|err| panic!("a def named {name}: {err}"));
        // `delete` is JavaScript's word, so the function is `delete$` there.
        assert!(js.contains(&format!("{name}(\"b\")")) || js.contains(&format!("{name}$(\"b\")")), "{js}");
    }
}

#[test]
fn a_request_outside_a_component_says_to_return_the_address() {
    let app = |helper: &str| format!("{helper}\n\n@component\ndef App():\n    rows, loading, error = load()\n    return div(p(str(rows)))\n");
    let place = "goes on a line of the component's body, not in a function outside it";
    let load = app("def load():\n    return fetch(\"/api/rows\")");
    rejects(&load, &format!("`fetch()` {place}"), 2);
    rejects(
        &load,
        "have the function return the address, `return \"/api/rows\"`, and use it in the component: `data, loading, error, reload = fetch(load())`",
        2,
    );
    // It takes something, so the call in the message does too.
    rejects(&app("def load(page=1):\n    return fetch(f\"/api/rows?page={page}\")"), "`return ...`, and use it in the component: `data, loading, error, reload = fetch(load(...))`", 2);
    // Unpacked, or on a line of its own, in the function.
    rejects(&app("def load():\n    rows, loading, error = fetch(\"/api/rows\")\n    return rows"), place, 2);
    rejects(&app("def load():\n    post(\"/api/rows\")\n    return 1"), &format!("`post()` {place}"), 2);
    for sender in ["post", "put", "patch", "delete", "download"] {
        rejects(&app(&format!("def load():\n    return {sender}(\"/api/rows\")")), &format!("`send, sending, error = {sender}(load())`"), 2);
    }
    rejects(&app("def load(file=None):\n    return read_text(file)"), "have the function take the text, and read the file in the component: `text, reading, error = read_text(file)`", 2);
    // A method is outside a component too.
    rejects(
        &app("class Api:\n    def rows(self):\n        return fetch(\"/api/rows\")\n\ndef load():\n    return 1"),
        place,
        3,
    );
    // What the message says to write compiles.
    let fixed = "def load(page=1):\n    return f\"/api/rows?page={page}\"\n\n@component\ndef App():\n    data, loading, error, reload = fetch(load(2))\n    return div(p(str(data)))\n";
    compile(fixed).expect("a function that returns the address");
}

#[test]
fn a_request_in_a_block_or_a_value_says_where_it_goes() {
    let under_if = |line: &str| format!("@component\ndef App(on: bool = True):\n    data = None\n    if on:\n        {line}\n    return div(p(str(data)))\n");
    let block = "goes on a line of the component's body, not under an `if` or in a loop";
    rejects(&under_if("data, loading, error = fetch(\"/api/x\")"), &format!("`fetch()` {block}"), 5);
    rejects(&under_if("data, loading, error = fetch(\"/api/x\")"), "fetch `None` at the others: `data, loading, error, reload = fetch(url if ready else None)`", 5);
    rejects(&under_if("send, sending, error = post(\"/api/x\")"), "nothing is sent until a handler calls `send(...)`", 5);
    compile("@component\ndef App(on: bool = True):\n    data, loading, error, reload = fetch(\"/api/x\" if on else None)\n    return div(p(str(data)))\n")
        .expect("a fetch of None at times");
    let in_view = "@component\ndef App():\n    return div(p(str(fetch(\"/api/x\"))))\n";
    rejects(in_view, "`fetch()` goes on a line of the component's body, with names for what it gives: `data, loading, error, reload = fetch(\"/api/x\")` loads it", 3);
}

#[test]
fn a_handler_that_is_called_says_to_pass_the_function() {
    let body = "@component\ndef E():\n    text, set_text = state(\"\")\n    send, sending, error = post(\"/api\")\n\n    def save():\n        set_text(\"\")\n\n";
    rejects(&format!("{body}    return form(on_submit=send({{}}))\n"), "`on_submit=send(...)` calls `send` once, while the page is being built", 9);
    rejects(&format!("{body}    return form(on_submit=send({{}}))\n"), "`on_submit=lambda: send(...)`", 9);
    rejects(&format!("{body}    return button(\"x\", on_click=save())\n"), "Pass the function itself: `on_click=save`", 9);
    rejects(&format!("{body}    return input(value=text, on_input=set_text(\"x\"))\n"), "Pass the setter itself, which gets the event's value: `on_input=set_text`", 9);
    // Anything else gets the message that lists what a handler can be, a `def` first.
    rejects(&format!("{body}    return button(\"x\", on_click=print)\n"), "`on_click` takes the function to run when it happens: a `def` of the component's", 9);
}

#[test]
fn a_block_that_sets_nothing_says_so() {
    let source = "@component\ndef Broken():\n    if True:\n        pass\n    return div()\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("sets nothing the component reads"), "{err}");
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
    let ir = first(TOGGLE);
    let Node::Show { test, then, otherwise, .. } = &children(&ir)[1] else {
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
    let ir = first(source);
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
    let ir = first(source);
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
    let ir = first(source);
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
    assert!(js.contains("const document$ = __rt.signal("), "{js}");
    assert!(js.contains("document.createElement"), "{js}");
}

#[test]
fn a_state_named_v_keeps_a_setter_that_works() {
    // A setter's parameter is `v`: for a state called `v`, it would hide it,
    // and `set_v(2)` would call `.set` on 2.
    let source = r#"
@component
def Count():
    v, set_v = state(1)
    n, set_n = state(1)
    return button(str(v), on_click=lambda: (set_v(v + 1), set_n(n + 1)))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("const set_v = (value) => v.set(value);"), "{js}");
    assert!(js.contains("const set_n = (v) => n.set(v);"), "{js}");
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
    let ir = first(TODOS);
    let Node::Each { source, var, key, row, .. } = &children(&ir)[0] else {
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
        js.contains(r#"__rt.each(() => todos.get(), (todo) => __rt.pyKey(todo, "id"), (todo) => {"#),
        "{js}"
    );
    assert!(js.contains(r#"__rt.str(__rt.pyKey(todo.get(), "text"))"#), "{js}");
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
    let ir = first(source);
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
        js.contains(r#"__rt.each(() => todos.get().filter((t) => (!__rt.truthy(__rt.pyKey(t, "done")))), (t) => __rt.pyKey(t, "id"), (t) => {"#),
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
    let ir = first(source);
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
    assert!(js.contains(r#"todos.get().filter((t) => (!__rt.truthy(__rt.pyKey(t, "done")))))"#), "{js}");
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
    assert!(js.contains("__rt.pyPosition(xs.get(), -1)"), "{js}");

    let sliced = "@component\ndef S():\n    xs, set_xs = state([1])\n    return p(xs[1:])\n";
    let js = compile(sliced).expect("slices compile");
    assert!(js.contains("__rt.pySlice(xs.get(), 1, null, null)"), "{js}");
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
fn a_dict_key_read_as_an_attribute_is_refused() {
    let constant = "ACCOUNT = {\"name\": \"Ada\"}\n\n@component\ndef App():\n    return p(ACCOUNT.name)\n";
    rejects(constant, "`ACCOUNT` is a dict, so `ACCOUNT.name` raises AttributeError: a dict's keys are read with `ACCOUNT[\"name\"]`", 5);
    let prop = "@component\ndef Card(user: dict):\n    return p(user.name)\n";
    rejects(prop, "`user` is a dict", 3);
    // A dict's own methods, read without calling them.
    let method = "ACCOUNT = {\"name\": \"Ada\"}\n\n@component\ndef App():\n    return p(str(ACCOUNT.items))\n";
    compile(method).expect("a dict's method");
    // A state's first value says nothing of the next.
    let state = "@component\ndef App():\n    user, set_user = state({})\n    return p(user.name)\n";
    compile(state).expect("a state that starts as a dict");
}

#[test]
fn unsupported_calls_say_where_the_builtins_are_listed() {
    let source = "@component\ndef U():\n    return p(callable(1))\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("`callable()` is not supported"), "{err}");
    assert!(err.to_string().contains("the builtins under \"Everyday Python\" in the README"), "{err}");
}

// --- Dynamic attributes ---------------------------------------------------

#[test]
fn constant_classes_are_written_once() {
    let js = compile(COUNTER).expect("should compile");
    assert!(js.contains(r#".className = "wrap";"#));
    assert!(!js.contains("__rt.attr("), "{js}");
}

#[test]
fn dynamic_classes_get_one_effect() {
    let source = r#"
@component
def Item():
    done, set_done = state(False)
    return span("Task", className="line-through" if done else "")
"#;
    let js = compile(source).expect("should compile");
    assert!(
        js.contains(r#"__rt.effect(() => __rt.attr(__el1, "class", (done.get() ? "line-through" : "")));"#),
        "{js}"
    );
    assert_eq!(js.matches("effect(").count(), 1, "the static label must not get an effect");
}

#[test]
fn fstring_classes_are_dynamic() {
    let source = r#"
@component
def Item():
    tone, set_tone = state("red")
    return span("x", className=f"text-{tone}-600")
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"__rt.attr(__el1, "class", ("text-" + __rt.str(tone.get()) + "-600"))"#), "{js}");
}

#[test]
fn boolean_and_none_attributes_follow_html_rules() {
    let source = r#"
@component
def Form():
    busy, set_busy = state(False)
    return div(
        button("a", disabled=True),
        button("b", disabled=False, aria_label=None),
        button("c", disabled=busy),
        textarea(rows=3),
    )
"#;
    let js = compile(source).expect("should compile");
    // Before Phase 2 every one of these was silently dropped.
    assert!(js.contains(r#".setAttribute("disabled", "");"#), "{js}");
    assert_eq!(js.matches(r#""disabled""#).count(), 2, "False must not set the attribute:\n{js}");
    assert!(!js.contains("aria-label"), "None must not set the attribute:\n{js}");
    assert!(js.contains(r#"__rt.effect(() => __rt.attr(__el6, "disabled", busy.get()));"#), "{js}");
    assert!(js.contains(r#".setAttribute("rows", "3");"#), "{js}");
}

// --- Components and props -------------------------------------------------

const COMPOSED: &str = r#"
from typing import Callable

@component
def App():
    count, set_count = state(0)
    return div(
        Badge(f"Count {count}", tone="red"),
        Badge("Static"),
        Button("Add", on_click=lambda: set_count(count + 1)),
    )

@component
def Badge(label: str, tone: str = "slate"):
    return span(label, className=f"badge-{tone}")

@component
def Button(label: str, on_click: Callable[[], None]):
    return button(label, on_click=on_click)
"#;

#[test]
fn every_component_is_exported_in_source_order() {
    let module = analyse::analyse(COMPOSED).expect("should analyse");
    let names: Vec<&str> = module.components.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["App", "Badge", "Button"]);

    let js = compile(COMPOSED).expect("should compile");
    assert!(js.contains("export function App() {"));
    assert!(js.contains("export function Badge(__props = {}) {"));
    // Components return their root; `mount` puts it on the page.
    assert!(!js.contains("__target"), "{js}");
}

#[test]
fn a_component_can_use_one_defined_later() {
    // App calls Badge before Badge's definition, as Python allows.
    assert!(compile(COMPOSED).is_ok());
}

#[test]
fn props_are_getters_with_defaults() {
    let js = compile(COMPOSED).expect("should compile");
    assert!(js.contains("const label = __props.label;"), "{js}");
    assert!(js.contains(r#"const tone = __props.tone ?? (() => "slate");"#), "{js}");
    // Reading a prop calls its getter, which is what subscribes.
    assert!(js.contains("__rt.str(label())"), "{js}");
}

#[test]
fn arguments_are_passed_as_getters_and_bound_by_name() {
    let js = compile(COMPOSED).expect("should compile");
    assert!(
        js.contains(r#"Badge({ label: () => ("Count " + __rt.str(count.get())), tone: () => "red" })"#),
        "{js}"
    );
    // A prop left out is not passed: the child applies its default.
    assert!(js.contains(r#"Badge({ label: () => "Static" })"#), "{js}");
}

#[test]
fn prop_reads_are_dynamic() {
    let module = analyse::analyse(COMPOSED).expect("should analyse");
    let badge = module.component("Badge").expect("Badge");
    let Node::Element { children, .. } = &badge.root else { panic!("expected an element") };
    let Node::Text(expr) = &children[0] else { panic!("expected text") };
    assert_eq!(expr, &Expr::PropRead("label".into()));
    assert!(expr.is_dynamic(), "the parent may pass state, so the child must track it");
}

#[test]
fn callbacks_are_plain_functions() {
    let js = compile(COMPOSED).expect("should compile");
    assert!(js.contains("on_click: () => set_count((count.get() + 1))"), "{js}");
    // Bound on the element without passing the DOM event on, and skipped
    // when the callback is None.
    assert!(js.contains(r#"addEventListener("click", () => { if (on_click) on_click(); });"#), "{js}");
}

#[test]
fn callbacks_take_arguments_and_can_be_forwarded() {
    let source = r#"
from typing import Callable

@component
def App():
    picked, set_picked = state("")
    return Toolbar(on_pick=lambda value: set_picked(value))

@component
def Toolbar(on_pick: Callable[[str], None]):
    return Picker(on_pick=on_pick)

@component
def Picker(on_pick: Callable[[str], None]):
    return button("A", on_click=lambda: on_pick("a"))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("Toolbar({ on_pick: (value) => set_picked(value) })"), "{js}");
    assert!(js.contains("Picker({ on_pick: on_pick })"), "{js}");
    assert!(js.contains(r#"addEventListener("click", () => on_pick("a"))"#), "{js}");
}

#[test]
fn lambda_parameters_shadow_state() {
    let source = r#"
@component
def App():
    value, set_value = state(0)
    return Child(on_set=lambda value: set_value(value))

@component
def Child(on_set):
    return button("x", on_click=lambda: on_set(1))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("on_set: (value) => set_value(value)"), "{js}");
}

#[test]
fn children_are_built_by_the_child() {
    let source = r#"
@component
def App():
    count, set_count = state(0)
    return Card("Title", children=[p(f"{count}"), p("two")])

@component
def Card(title: str, children=None):
    return div(h2(title), div(children))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("const children = __props.children ?? null;"), "{js}");
    assert!(
        js.contains("const __slot5 = children ? children() : document.createDocumentFragment();"),
        "{js}"
    );
    // Several children arrive as one fragment, built lazily.
    assert!(js.contains("children: () => {"), "{js}");
    assert!(js.contains("document.createDocumentFragment();\n"), "{js}");
}

#[test]
fn star_children_take_the_extra_arguments_in_order() {
    let source = r#"
@component
def App():
    count, set_count = state(0)
    return Card("Title", p(f"{count}"), "text", [p("a"), p("b")], None)

@component
def Card(title: str, *children):
    return div(h2(title), children)
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("const children = __props.children ?? null;"), "{js}");
    assert!(js.contains(r#"Card({ title: () => "Title", children: () => {"#), "{js}");
    // Every extra argument, in order: an element, text, a list's elements;
    // `None` places nothing, as `children=None` does.
    let order: Vec<usize> = ["count.get()", r#"createTextNode("text")"#, r#"createTextNode("a")"#, r#"createTextNode("b")"#]
        .iter()
        .map(|part| js.find(part).unwrap_or_else(|| panic!("{part} missing:\n{js}")))
        .collect();
    assert!(order.windows(2).all(|pair| pair[0] < pair[1]), "out of order:\n{js}");
    assert!(!js.contains(r#""None""#), "{js}");

    // Nothing passed by position: nothing placed.
    let empty = source.replace(r#"Card("Title", p(f"{count}"), "text", [p("a"), p("b")], None)"#, r#"Card("Title")"#);
    let js = compile(&empty).expect("should compile");
    assert!(js.contains(r#"Card({ title: () => "Title" })"#), "{js}");
}

#[test]
fn a_component_takes_content_by_position_and_by_children() {
    // `*items, children=None` keeps both calls valid Python.
    let source = r#"
@component
def Stack(*items, children=None, gap: str = "md"):
    return div(items, children, className=gap)

@component
def App():
    return div(Stack(p("a"), gap="lg"), Stack(children=[p("b")]), Stack(p("c"), children=[p("d")]))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("const items = __props.items ?? null;"), "{js}");
    assert!(js.contains("Stack({ items: () => {"), "{js}");
    assert!(js.contains(r#"}, gap: () => "lg" })"#), "{js}");
    assert!(js.contains("Stack({ children: () => {"), "{js}");
    // Both, in the signature's order.
    let both = js.rfind("Stack({ items: () => {").expect("third call");
    assert!(js[both..].contains("}, children: () => {"), "{js}");
}

#[test]
fn classes_in_brackets_come_first() {
    // `div["..."](...)` is `div(..., className="...")`: the same code, classes on top.
    let brackets = r#"
@component
def App():
    error, set_error = state(False)
    return div["flex items-center gap-3"](
        p("Ada", className="text-sm font-medium"),
        div["px-2 " + ("bg-red-50" if error else "bg-white")](p("status")),
        button["rounded px-3"]("Toggle", on_click=lambda: set_error(not error)),
        ul["divide-y"]([li(n) for n in ["a", "b"]]),
    )
"#;
    let keyword = r#"
@component
def App():
    error, set_error = state(False)
    return div(
        p("Ada", className="text-sm font-medium"),
        div(p("status"), className="px-2 " + ("bg-red-50" if error else "bg-white")),
        button("Toggle", on_click=lambda: set_error(not error), className="rounded px-3"),
        ul([li(n) for n in ["a", "b"]], className="divide-y"),
        className="flex items-center gap-3",
    )
"#;
    assert_eq!(compile(brackets).expect("brackets compile"), compile(keyword).expect("className= compiles"));

    // The checks on classes see them too.
    let pieces = "@component\ndef App():\n    n, set_n = state(2)\n    return div[f\"gap-{n}\"](p(\"x\"))\n";
    let warnings = spidder_compiler::lint::warnings(&spidder_compiler::analyse::analyse(pieces).expect("compiles"));
    assert!(warnings.iter().any(|w| w.message.contains("put together from pieces")), "{:?}", warnings.iter().map(|w| &w.message).collect::<Vec<_>>());
}

#[test]
fn classes_in_brackets_are_checked() {
    let source = "@component\ndef App():\n    return div[\"a\"](p(\"x\"), className=\"b\")\n";
    rejects(source, "`div[...]` and `className=` both give the classes: keep one", 3);
    let source = "@component\ndef App():\n    return div[\"a\"](p(\"x\"), class_name=\"b\")\n";
    rejects(source, "both give the classes", 3);
    let source = "@component\ndef App():\n    return div[\"flex\", \"gap-3\"](p(\"x\"))\n";
    rejects(source, "`div[...]` takes the classes as one string", 3);
    let source = "@component\ndef App():\n    return div[1:2](p(\"x\"))\n";
    rejects(source, "takes the classes as one string", 3);

    // Brackets on a component, or on their own, say what to write.
    let source = "@component\ndef Card(title: str, *children, className: str = \"\"):\n    return div(title, children, className=className)\n\n@component\ndef App():\n    return Card[\"p-4\"](\"T\", p(\"a\"))\n";
    rejects(source, "components take `className=`, not brackets: `Card(..., className=\"p-4\")`", 7);
    let source = "@component\ndef App():\n    shown = div[\"flex\"]\n    return p(\"a\")\n";
    rejects(source, "`div[...]` gives the classes; call it with the children", 3);

    // A name the file binds is its own, even an element's: `b` here is a
    // parameter, so `b[0](...)` is indexing, not classes.
    let source = "def first(b: list, x):\n    return b[0](x)\n\n@component\ndef App():\n    return p(\"x\")\n";
    if let Err(err) = compile(source) {
        assert!(!err.to_string().contains("classes"), "{err}");
    }
}

#[test]
fn positional_and_keyword_only_parameters_bind_like_python() {
    let source = r#"
@component
def App():
    return Pair("a", "b", third="c")

@component
def Pair(first, second, *, third="z"):
    return p(f"{first}{second}{third}")
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"Pair({ first: () => "a", second: () => "b", third: () => "c" })"#), "{js}");

    let too_many = source.replace(r#"Pair("a", "b", third="c")"#, r#"Pair("a", "b", "c")"#);
    let err = compile(&too_many).expect_err("third is keyword-only");
    assert!(err.to_string().contains("takes at most 2 positional"), "{err}");
}

#[test]
fn type_hints_decide_python_semantics() {
    let source = r#"
@component
def App():
    return div(Child("x", []))

@component
def Child(name: str, items: list):
    return div(
        p("no name") if not name else None,
        p("no items") if not items else None,
    )
"#;
    let js = compile(source).expect("should compile");
    // A `str` agrees with JavaScript's truthiness; a `list` does not.
    assert!(js.contains("(!name())"), "{js}");
    assert!(js.contains("(!__rt.truthy(items()))"), "{js}");
}

#[test]
fn optional_hints_are_still_scalars() {
    for hint in ["Optional[str]", "str | None"] {
        let source = format!(
            "@component\ndef App():\n    return Child(None)\n\n@component\ndef Child(name: {hint}):\n    return p(\"x\") if name else None\n"
        );
        let js = compile(&source).expect("should compile");
        assert!(js.contains("__rt.when(() => name()"), "{hint}:\n{js}");
    }
}

#[test]
fn component_rows_are_keyed() {
    let source = r#"
@component
def App():
    items, set_items = state([{"id": 1, "name": "a"}])
    return ul([Row(item, key=item["id"]) for item in items])

@component
def Row(item: dict):
    return li(item["name"])
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"__rt.each(() => items.get(), (item) => __rt.pyKey(item, "id"), (item) => {"#), "{js}");
    // The row's item is reactive, so the child's prop tracks it.
    assert!(js.contains("Row({ item: () => item.get() })"), "{js}");
}

// --- Component errors -------------------------------------------------------

/// Compile `source`, expecting an error whose message contains `expected`,
/// reported on `line`.
fn rejects(source: &str, expected: &str, line: usize) {
    let err = compile(source).expect_err("should reject");
    let report = err.report(source, "app.py");
    assert!(err.to_string().contains(expected), "expected `{expected}`, got:\n{report}");
    assert!(report.contains(&format!("app.py:{line}:")), "expected line {line}:\n{report}");
}

const BADGE: &str = "@component\ndef Badge(label: str, tone: str = \"slate\"):\n    return span(label)\n";

#[test]
fn unknown_props_name_the_parameters() {
    let source = format!("{BADGE}\n@component\ndef App():\n    return Badge(\"x\", colour=\"red\")\n");
    rejects(&source, "`Badge()` has no parameter `colour` (it takes: label, tone)", 7);
}

#[test]
fn missing_props_are_reported() {
    let source = format!("{BADGE}\n@component\ndef App():\n    return Badge(tone=\"red\")\n");
    rejects(&source, "`Badge()` is missing the argument `label`", 7);
}

#[test]
fn duplicate_props_are_reported() {
    let source = format!("{BADGE}\n@component\ndef App():\n    return Badge(\"x\", label=\"y\")\n");
    rejects(&source, "`Badge()` got two values for `label`", 7);
}

#[test]
fn prop_types_are_checked_at_the_call() {
    let source = format!("{BADGE}\n@component\ndef App():\n    return Badge([\"x\"])\n");
    rejects(&source, "`Badge()` expects `label: str`, found a list", 7);

    // Without a hint, the default's kind is the promise.
    let source = "@component\ndef Tag(names=[]):\n    return p(\"x\")\n\n@component\ndef App():\n    return Tag(\"a\")\n";
    rejects(source, "`Tag()` expects `names` to be a list, found a str, number, bool or None", 7);
}

#[test]
fn a_str_prop_warns_of_a_value_that_is_surely_not_text() {
    // #191: a number, a bool, a date or an object, where a `str` goes. It
    // compiles: a component that only shows the value shows it right.
    let warnings = |source: &str| -> Vec<(usize, String)> {
        compile(source).expect("a warning doesn't stop the build");
        let analysis = analyse::analyse_module(source, &[]).unwrap_or_else(|err| panic!("{err}"));
        assert!(analysis.warnings.iter().all(|warning| warning.code == "prop-not-text"));
        analysis.warnings.iter().map(|warning| (source[..warning.at as usize].lines().count(), warning.message.clone())).collect()
    };
    let call = |setup: &str, arg: &str| {
        format!(
            "from datetime import date, datetime\nfrom dataclasses import dataclass\n\n@dataclass\nclass Todo:\n    text: str\n\n{BADGE}\n@component\ndef App():\n    n, set_n = state(0)\n    {setup}\n    return Badge({arg})\n"
        )
    };
    let marked = [
        ("x = 1", "5", "found an int: give it as text, `str(5)` or an f-string"),
        ("x = 1", "label=2.5 * 2", "found a float: give it as text, with `str()` or an f-string"),
        ("x = 1", "True", "found a bool"),
        ("x = 1", "n", "found an int: give it as text, `str(n)` or an f-string"),
        ("x = 1", "len([1])", "found an int"),
        ("start = date(2027, 1, 5)", "start", "found a date: give it as text, `start.isoformat()` gives it as \"2027-01-05\""),
        ("x = 1", "datetime.now()", "found a datetime: give it as text, its `.isoformat()`"),
        ("x = 1", "Todo(\"milk\")", "found a `Todo`: give it as text, one of its fields, or an f-string"),
    ];
    for (setup, arg, expected) in marked {
        let found = warnings(&call(setup, arg));
        assert_eq!(found.len(), 1, "Badge({arg}): {found:?}");
        assert!(found[0].1.starts_with("`Badge()` expects `label: str`, "), "{found:?}");
        assert!(found[0].1.contains(expected), "Badge({arg}): {found:?}");
    }
    // Text, or a value that may be text, is fine.
    for arg in ["f\"{n}\"", "str(n)", "\"a\" * 3", "date(2027, 1, 5).isoformat()", "\"x\" if n else \"y\""] {
        assert_eq!(warnings(&call("x = 1", arg)), [], "Badge({arg})");
    }
    // A hint that takes more than text takes the number.
    let wider = "@component\ndef Tag(label: str | int):\n    return span(label)\n\n@component\ndef App():\n    return Tag(3)\n";
    assert_eq!(warnings(wider), []);
    let optional = "from typing import Optional\n\n@component\ndef Tag(label: Optional[str] = None):\n    return span(label)\n\n@component\ndef App():\n    return Tag(3)\n";
    assert_eq!(warnings(optional), [(9, "`Tag()` expects `label: Optional[str]`, found an int: give it as text, `str(3)` or an f-string".to_string())]);
    // Each once, in the order of the file, wherever the call is: in a loop,
    // in a branch, in `children=`, and two in one call.
    let many = "@component\ndef Tag(label: str, note: str = \"\"):\n    return span(label, note)\n\n@component\ndef App():\n    n, set_n = state(0)\n    return div(\n        Tag(1) if n else Tag(\"none\"),\n        [Tag(2) for i in range(3)],\n        div(children=[Tag(3, note=4)]),\n    )\n";
    let found: Vec<(usize, String)> = warnings(many).into_iter().map(|(line, message)| (line, message.split('`').nth(5).unwrap_or("").to_string())).collect();
    let expected = [(9, "str(1)"), (10, "str(2)"), (11, "str(3)"), (11, "str(4)")].map(|(line, fix)| (line, fix.to_string()));
    assert_eq!(found, expected);
}

#[test]
fn only_children_can_hold_elements() {
    let source = format!("{BADGE}\n@component\ndef App():\n    return Badge(b(\"x\"))\n");
    let source = source.replace("b(\"x\")", "span(\"x\")");
    rejects(&source, "`label` takes a value, not elements", 7);

    // Before a `*children` parameter, the first arguments still fill the
    // declared ones, as in Python: here `title`, which holds a value.
    let source = "@component\ndef Card(title: str, *children):\n    return div(title, children)\n\n@component\ndef App():\n    return Card(p(\"a\"), p(\"b\"))\n";
    rejects(
        source,
        "`title` takes a value, not elements. Only a parameter named `children`, or a `*` parameter such as `*children`, can hold elements",
        7,
    );
}

#[test]
fn star_children_are_filled_by_position_only() {
    // Python rejects `Card(children=[...])` for `def Card(*children)`.
    let source = "@component\ndef Card(*children):\n    return div(children)\n\n@component\ndef App():\n    return Card(children=[p(\"a\")])\n";
    rejects(source, "`children` takes `Card()`'s extra arguments by position, as in Python", 7);

    // Without a `*` parameter, extra arguments are still too many.
    let source = format!("{BADGE}\n@component\ndef App():\n    return Badge(\"a\", \"b\", span(\"c\"))\n");
    rejects(&source, "takes at most 2 positional", 7);
}

#[test]
fn lambdas_need_a_callback_prop() {
    let source = format!("{BADGE}\n@component\ndef App():\n    n, set_n = state(0)\n    return Badge(lambda: set_n(1))\n");
    rejects(&source, "`label` is not a callback prop", 8);
}

#[test]
fn callback_props_need_a_function() {
    let source = "@component\ndef Button(on_click):\n    return button(\"x\", on_click=on_click)\n\n@component\ndef App():\n    return Button(on_click=\"go\")\n";
    rejects(
        source,
        "callback prop `on_click` takes the function to run: a `def` of the component's, `on_click=save`; \
         a lambda, `on_click=lambda: set_count(count + 1)`; a state setter, `on_click=set_count`; \
         or a callback prop of this component's",
        7,
    );
}

#[test]
fn a_called_handler_on_a_callback_prop_says_what_happened() {
    let app = |arg: &str| {
        format!(
            "from typing import Callable\n\n\n@component\ndef Button(label: str, on_click):\n    return button(label, on_click=on_click)\n\n\
             @component\ndef Picker(on_pick: Callable[[int], None]):\n    return button(\"x\", on_click=lambda: on_pick(1))\n\n\
             @component\ndef App():\n    step, set_step = state(1)\n\n    def go(to):\n        set_step(to)\n\n    \
             def back():\n        set_step(step - 1)\n\n    return div({arg})\n"
        )
    };
    // The same words as on an element's event.
    rejects(
        &app("Button(\"Back\", on_click=go(step - 1))"),
        "`on_click=go(...)` calls `go` once, while the page is being built, not when the event happens. \
         Wrap the call in a lambda, `on_click=lambda: go(...)`, or call it in a `def` and pass that",
        22,
    );
    rejects(&app("Button(\"Back\", on_click=back())"), "`on_click=back()` calls `back` once, while the page is being built, not when the event happens. Pass the function itself: `on_click=back`", 22);
    rejects(&app("Picker(on_pick=set_step(2))"), "Pass the setter itself, which gets the event's value: `on_pick=set_step`", 22);
    // What it says to write compiles.
    compile(&app("Button(\"Back\", on_click=lambda: go(step - 1))")).expect("a lambda");
    compile(&app("Button(\"Back\", on_click=back)")).expect("a def");
    compile(&app("Picker(on_pick=set_step)")).expect("a setter");
}

#[test]
fn callback_arity_is_checked_against_the_hint() {
    let source = "from typing import Callable\n\n@component\ndef Picker(on_pick: Callable[[str], None]):\n    return button(\"x\", on_click=lambda: on_pick())\n";
    rejects(source, "callback `on_pick` takes 1 argument(s), found 0", 5);

    let source = "from typing import Callable\n\n@component\ndef Picker(on_pick: Callable[[str], None]):\n    return button(\"x\", on_click=on_pick)\n";
    rejects(source, "callback `on_pick` takes 1 argument(s), found 0", 5);

    let source = "from typing import Callable\n\n@component\ndef Picker(on_pick: Callable[[str], None]):\n    return p(\"x\")\n\n@component\ndef App():\n    return Picker(on_pick=lambda: None)\n";
    rejects(source, "callback `on_pick` takes 1 argument(s), found 0", 9);
}

#[test]
fn element_handlers_take_no_parameters() {
    let source = "@component\ndef App():\n    n, set_n = state(0)\n    return button(\"x\", on_click=lambda e: set_n(1))\n";
    rejects(source, "`on_click` does not give a value, so its lambda takes no parameter", 4);
}

#[test]
fn a_def_handler_takes_only_what_its_event_gives() {
    let app = |def: &str, element: &str| {
        format!("@component\ndef App():\n    at, set_at = state(0)\n    {def}\n        set_at(1)\n    return {element}\n")
    };
    rejects(
        &app("def started(seconds):", "video(src=\"/a.mp4\", on_play=started)"),
        "`on_play` does not give a value, so `started` takes no parameter: `def started():`. A value comes with `on_input` \
         and `on_change` (what was typed or picked), `on_keydown` and `on_keyup` (the key) and `on_drop` (the files dropped); \
         on a video or an audio, `on_timeupdate`",
        6,
    );
    rejects(&app("def go(e):", "button(\"x\", on_click=go)"), "`on_click` does not give a value, so `go` takes no parameter: `def go():`", 6);
    rejects(&app("def typed(a, b):", "input(on_input=typed)"), "`on_input` gives one value, so `typed` takes at most one parameter, which receives it", 6);
    // A parameter with a default, or one the event gives, is fine.
    compile(&app("def started(seconds=0):", "video(src=\"/a.mp4\", on_play=started)")).expect("a default");
    compile(&app("def moved(seconds):", "video(src=\"/a.mp4\", on_timeupdate=moved)")).expect("a value event");
}

#[test]
fn state_cannot_shadow_a_prop() {
    let source = "@component\ndef Counter(count):\n    count, set_count = state(0)\n    return p(count)\n";
    rejects(source, "`count` is both a prop and a state value", 3);
}

#[test]
fn children_and_callbacks_are_not_values() {
    let source = "@component\ndef Card(children):\n    return p(f\"{len(children)}\")\n";
    rejects(source, "`children` holds elements, so it can only be placed in the view", 3);
    let source = "@component\ndef Card(*items):\n    return p(f\"{len(items)}\")\n";
    rejects(source, "`items` holds elements, so it can only be placed in the view", 3);

    let source = "@component\ndef Button(on_click):\n    return p(on_click)\n";
    rejects(source, "`on_click` is a callback", 3);
}

#[test]
fn components_are_not_values() {
    let source = format!("{BADGE}\n@component\ndef App():\n    return p(len(Badge(\"x\")))\n");
    rejects(&source, "`Badge` is a component, so it renders elements", 7);
}

#[test]
fn component_rows_must_render_one_element() {
    let source = "@component\ndef Maybe(item):\n    return p(item) if item else None\n\n@component\ndef App():\n    items, set_items = state([1])\n    return ul([Maybe(i) for i in items])\n";
    rejects(source, "`Maybe` cannot be a list row", 8);
}

#[test]
fn component_definitions_are_checked() {
    rejects("@component\ndef A():\n    return p(\"a\")\n\n@component\ndef A():\n    return p(\"b\")\n", "two components named `A`", 5);
    rejects("@component\ndef div():\n    return p(\"a\")\n", "cannot be named `div`: that name is an HTML element", 1);
    rejects("@component\ndef A(**props):\n    return p(\"a\")\n", "unsupported component parameter: `**kwargs`", 2);
    rejects("@component\ndef A(label, /):\n    return p(label)\n", "unsupported component parameter: positional-only parameters", 2);
    rejects("@component\ndef A(key):\n    return p(key)\n", "reserved for list rows", 2);
    rejects("@component\ndef A(*key):\n    return p(\"a\")\n", "reserved for list rows", 2);
    // A parameter named twice, which Python rejects as "duplicate argument".
    rejects("@component\ndef A(label: str, label: str = \"\"):\n    return p(label)\n", "two parameters named `label`, which Python rejects", 2);
    rejects(
        "@component\ndef A(*children, children=None):\n    return p(\"a\")\n",
        "two parameters named `children`, which Python rejects. To take content by position and by `children=`, give the `*` parameter another name: `*items, children=None`",
        2,
    );
    rejects("def shout(text, text):\n    return text\n\n@component\ndef A():\n    return p(shout(\"a\", \"b\"))\n", "two parameters named `text`", 1);
    rejects("@component\ndef A(on_click=print):\n    return p(\"a\")\n", "callback prop `on_click` can only default to `None`", 2);
    rejects("@component\ndef A(children=\"x\"):\n    return p(\"a\")\n", "`children` can only default to `None` or `[]`", 2);
}

#[test]
fn a_spread_list_of_children_goes_in_as_it_is() {
    // `Card("T", *rows)`: pass the list itself, which places each element.
    let card = "@component\ndef Card(title: str, *children):\n    return div(title, children)\n\n";
    let source = format!("{card}@component\ndef App():\n    return Card(\"T\", *[p(\"a\"), p(\"b\")])\n");
    rejects(&source, "`*` here: pass the list itself, without `*`. `Card(..., rows)` places each element of `rows`, in order", 7);
    compile(&source.replace("*[p", "[p")).expect("the list itself compiles");

    let source = "@component\ndef App():\n    names = [\"a\", \"b\"]\n    return ul(*[li(n) for n in names])\n";
    rejects(source, "`ul(..., rows)` places each element of `rows`", 4);

    // A component without a `*` parameter: its arguments are values, so the
    // spread is explained as before.
    let source = format!("{BADGE}\n@component\ndef App():\n    args = [\"a\", \"b\"]\n    return Badge(*args)\n");
    rejects(&source, "spread a list inside a list", 8);
}

// --- Found by review of Phase 2 ----------------------------------------------

#[test]
fn code_after_return_is_rejected() {
    // Python returns the first view; the second never runs. Accepting it
    // once made the compiler render one and the row check inspect the other.
    let source = "@component\ndef Row(label: str):\n    return li(label)\n    return p(\"never\")\n";
    rejects(source, "code after `return` never runs", 4);
}

#[test]
fn javascript_reserved_words_are_renamed() {
    let source = r#"
@component
def App():
    return Child("a", "b", "c")

@component
def Child(extends: str, eval: str, interface: str):
    return p(f"{extends}{eval}{interface}")
"#;
    let js = compile(source).expect("should compile");
    for name in ["extends", "eval", "interface"] {
        assert!(js.contains(&format!("const {name}$ = __props.{name};")), "{name}:\n{js}");
    }
    // `new` and `new_` are both valid Python names and must stay distinct.
    let source = "@component\ndef App():\n    new, set_new = state(1)\n    new_, set_new_ = state(2)\n    return p(f\"{new}{new_}\")\n";
    let js = compile(source).expect("should compile");
    assert!(js.contains("const new$ = ") && js.contains("const new_ = "), "{js}");
}

#[test]
fn explicit_none_children_render_nothing() {
    let source = r#"
@component
def Card(title: str, children=None):
    return div(title, children)

@component
def Panel(children):
    return div(children)

@component
def App():
    return div(Card("t", children=None), Panel(children=None))
"#;
    let js = compile(source).expect("should compile");
    assert!(!js.contains(r#""None""#), "None must not render as text:\n{js}");
    assert!(js.contains(r#"Card({ title: () => "t" })"#), "{js}");
    assert!(js.contains("Panel({ children: null })"), "{js}");
}

#[test]
fn optional_callbacks_can_be_none() {
    let source = r#"
from typing import Callable, Optional

@component
def Dialog(on_close=None, on_pick: Optional[Callable[[int], None]] = None):
    return div(button("x", on_click=on_close), button("y", on_click=lambda: on_pick(1)))

@component
def App():
    return div(Dialog(), Dialog(on_close=None))
"#;
    let js = compile(source).expect("`Optional[Callable]` is a callback and None is allowed");
    assert!(js.contains("if (on_close) on_close();"), "{js}");
    assert_eq!(js.matches("Dialog()").count(), 2, "an explicit None is left out:\n{js}");

    let source = "from typing import Callable\n\n@component\ndef P(on_pick: Callable[[int], None] | None = None):\n    return button(\"y\", on_click=lambda: on_pick())\n";
    rejects(source, "callback `on_pick` takes 1 argument(s), found 0", 5);
}

// --- Event values and forms ----------------------------------------------------

#[test]
fn input_handlers_receive_the_value() {
    let source = r#"
@component
def Form():
    name, set_name = state("")
    return input(value=name, on_input=lambda text: set_name(text))
"#;
    let js = compile(source).expect("should compile");
    // The event object stays in JavaScript; Python code gets the value.
    assert!(
        js.contains(r#"addEventListener("input", (__e) => { const text = __rt.value(__e); set_name(text); });"#),
        "{js}"
    );
}

#[test]
fn key_handlers_receive_the_key_and_can_branch() {
    let source = r#"
@component
def Box():
    text, set_text = state("")
    items, set_items = state([])
    return input(
        value=text,
        on_input=lambda t: set_text(t),
        on_keydown=lambda key: (set_items(items + [text]), set_text("")) if key == "Enter" else None,
    )
"#;
    let js = compile(source).expect("should compile");
    assert!(
        js.contains(r#"const key = __rt.value(__e); ((key === "Enter") ? (set_items([...items.get(), text.get()]), set_text("")) : undefined);"#),
        "{js}"
    );
}

#[test]
fn submitting_a_form_never_reloads_the_page() {
    let source = r#"
@component
def Form():
    sent, set_sent = state(False)
    return form(button("Send", type="submit"), on_submit=lambda: set_sent(True))
"#;
    let js = compile(source).expect("should compile");
    assert!(
        js.contains(r#"addEventListener("submit", (__e) => { __e.preventDefault(); set_sent(true); });"#),
        "{js}"
    );
}

#[test]
fn a_tuple_runs_several_calls_in_order() {
    let source = r#"
@component
def Reset():
    a, set_a = state(1)
    b, set_b = state(2)
    return button("Reset", on_click=lambda: (set_a(0), set_b(0)))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"addEventListener("click", () => (set_a(0), set_b(0)));"#), "{js}");
}

#[test]
fn forwarded_callbacks_receive_the_value() {
    let source = r#"
from typing import Callable

@component
def Field(value: str, on_input: Callable[[str], None]):
    return input(value=value, on_input=on_input)

@component
def Button(on_click: Callable[[], None]):
    return button("x", on_click=on_click)
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("{ if (on_input) on_input(__rt.value(__e)); }"), "{js}");
    assert!(js.contains(r#"addEventListener("click", () => { if (on_click) on_click(); });"#), "{js}");
}

#[test]
fn value_events_belong_on_form_controls() {
    let source = "@component\ndef App():\n    t, set_t = state(\"\")\n    return div(on_input=lambda v: set_t(v))\n";
    rejects(source, "`on_input` gives what was typed or picked, so it belongs on an `input`", 4);
}

#[test]
fn a_misspelled_event_is_refused_with_the_one_meant() {
    let app = |handler: &str| format!("@component\ndef App():\n    n, set_n = state(0)\n    return button(\"Go\", {handler}=lambda: set_n(n + 1))\n");
    for (written, meant) in [
        ("on_clik", "on_click"),
        ("on_sumbit", "on_submit"),
        ("on_double_click", "on_dblclick"),
        ("on_mouse_enter", "on_mouseenter"),
        ("on_key_down", "on_keydown"),
        ("on_mouseEnter", "on_mouseenter"),
        ("on_hover", "on_mouseenter"),
        ("on_right_click", "on_contextmenu"),
    ] {
        let source = app(written);
        let event = &written["on_".len()..];
        rejects(&source, &format!("`{written}` listens for `{event}`, which is not an event the browser fires"), 4);
        let err = compile(&source).expect_err("refused");
        assert_eq!(err.suggestion.as_deref(), Some(meant), "{written}");
    }
    // The DOM's own events compile, and a name close to none is a custom event.
    for handler in ["on_click", "on_dblclick", "on_mouseenter", "on_contextmenu", "on_pointerdown", "on_item_picked"] {
        let js = compile(&app(handler)).expect(handler);
        assert!(js.contains(&format!("addEventListener(\"{}\"", &handler["on_".len()..])), "{js}");
    }
    // A component's own callback props are its to name.
    compile("@component\ndef Row(on_clik=None):\n    return p(\"r\")\n\n@component\ndef App():\n    n, set_n = state(0)\n    return Row(on_clik=lambda: set_n(1))\n")
        .expect("a prop named on_clik");
}

#[test]
fn a_value_handler_takes_at_most_one_parameter() {
    let source = "@component\ndef App():\n    t, set_t = state(\"\")\n    return input(on_input=lambda a, b: set_t(a))\n";
    rejects(source, "`on_input` takes at most one parameter", 4);
}

#[test]
fn aria_and_data_attributes_are_passed_through() {
    let source = "@component\ndef App():\n    return div(\"x\", aria_live=\"polite\", data_test_id=\"box\", role=\"status\")\n";
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"setAttribute("aria-live", "polite")"#), "{js}");
    assert!(js.contains(r#"setAttribute("data-test-id", "box")"#), "{js}");
    assert!(js.contains(r#"setAttribute("role", "status")"#), "{js}");
}

#[test]
fn a_conditional_handler_runs_its_else_branch() {
    let source = r#"
@component
def Box():
    last, set_last = state("")
    return input(on_keydown=lambda key: set_last(key) if key != "Escape" else set_last("esc"))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"((key !== "Escape") ? set_last(key) : set_last("esc"))"#), "{js}");
}

// --- Lifetime functions and fetch -----------------------------------------------

#[test]
fn lifetime_functions_compile_to_runtime_calls() {
    let source = r#"
@component
def Clock(on_gone):
    seconds, set_seconds = state(0)
    every(1, lambda: set_seconds(seconds + 1))
    after(0.5, lambda: set_seconds(0))
    on_mount(lambda: set_seconds(1))
    on_cleanup(lambda: on_gone())
    return p(f"{seconds}s")
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("__rt.every(() => 1, () => set_seconds((seconds.get() + 1)));"), "{js}");
    assert!(js.contains("__rt.after(() => 0.5, () => set_seconds(0));"), "{js}");
    assert!(js.contains("__rt.onMount(() => set_seconds(1));"), "{js}");
    assert!(js.contains("__rt.onCleanup(() => on_gone());"), "{js}");
}

#[test]
fn fetch_fills_three_signals_and_can_reload() {
    let source = r#"
@component
def Users():
    user_id, set_user_id = state(1)
    users, loading, error, reload = fetch(f"/api/users/{user_id}")
    return div(
        p("...") if loading else p(users["name"]),
        button("Reload", on_click=reload),
        button("Again", on_click=lambda: reload()),
    )
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("const users = __rt.signal(null);"), "{js}");
    assert!(js.contains("const loading = __rt.signal(true);"), "{js}");
    assert!(js.contains("const error = __rt.signal(null);"), "{js}");
    // No setters: only the fetch writes these.
    assert!(!js.contains("set_users"), "{js}");
    // The URL is a getter, read inside an effect: changing user_id fetches again.
    assert!(
        js.contains(r#"const reload = __rt.fetchJson(() => ("/api/users/" + __rt.str(user_id.get())), users, loading, error);"#),
        "{js}"
    );
    assert!(js.contains("{ if (reload) reload(); }"), "{js}");
    assert!(js.contains(r#"addEventListener("click", () => reload());"#), "{js}");
}

#[test]
fn reload_can_be_passed_to_a_component() {
    let source = r#"
from typing import Callable

@component
def Button(label: str, on_click: Callable[[], None]):
    return button(label, on_click=on_click)

@component
def App():
    data, loading, error, reload = fetch("/x")
    return Button("Reload", on_click=reload)
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"Button({ label: () => "Reload", on_click: reload })"#), "{js}");
}

#[test]
fn fetch_misuse_is_reported() {
    let source = "@component\ndef App():\n    data, loading = fetch(\"/x\")\n    return p(\"x\")\n";
    rejects(source, "`fetch()` gives three or four values to unpack", 3);

    let source = "@component\ndef App():\n    data, loading, error = fetch()\n    return p(\"x\")\n";
    rejects(source, "`fetch()` takes one URL", 3);

    let source = "@component\ndef App():\n    data, loading, error, reload = fetch(\"/x\")\n    return p(reload)\n";
    rejects(source, "`reload` is a callback", 4);

    let source = "@component\ndef App():\n    data, loading, error, reload = fetch(\"/x\")\n    return button(\"x\", on_click=lambda: reload(1))\n";
    rejects(source, "callback `reload` takes 0 argument(s), found 1", 4);
}

#[test]
fn lifetime_calls_take_a_function_by_name() {
    // `every(1, tick)` is `every(1, lambda: tick())`, for each of the four,
    // with a function the component defines, a callback prop or `reload`.
    let app = |line: &str| {
        format!(
            "@component\ndef App(on_done: Callable[[], None]):\n    n, set_n = state(0)\n    data, loading, error, reload = fetch(\"/x\")\n\n    def tick():\n        set_n(n + 1)\n\n    {line}\n    return p(n)\n"
        )
    };
    for (by_name, by_lambda) in [
        ("every(1, tick)", "every(1, lambda: tick())"),
        ("after(2, on_done)", "after(2, lambda: on_done())"),
        ("on_mount(reload)", "on_mount(lambda: reload())"),
        ("on_cleanup(tick)", "on_cleanup(lambda: tick())"),
    ] {
        let named = compile(&app(by_name)).unwrap_or_else(|err| panic!("{by_name}: {}", err.report(&app(by_name), "app.py")));
        let lambda = compile(&app(by_lambda)).expect("the lambda compiles");
        assert_eq!(named, lambda, "{by_name}");
    }
    // A function that needs a value can't be given one.
    let source = "@component\ndef App():\n    n, set_n = state(0)\n\n    def add(step):\n        set_n(n + step)\n\n    every(1, add)\n    return p(n)\n";
    rejects(source, "callback `add` takes 0 argument(s), found 1", 8);
    // A setter needs a value too: the lambda says which.
    let source = "@component\ndef App():\n    n, set_n = state(0)\n    every(1, set_n)\n    return p(n)\n";
    rejects(source, "`every()` takes a lambda with no parameters, or a function of the component's", 4);
}

#[test]
fn lifetime_misuse_is_reported() {
    let source = "@component\ndef App():\n    n, set_n = state(0)\n    every(lambda: set_n(1))\n    return p(\"x\")\n";
    rejects(source, "`every()` takes a lambda with no parameters, or a function of the component's that needs none, after the number of seconds", 4);

    let source = "@component\ndef App():\n    n, set_n = state(0)\n    on_mount(lambda x: set_n(1))\n    return p(\"x\")\n";
    rejects(source, "`on_mount()` takes a lambda with no parameters", 4);

    let source = "@component\ndef App(on_mount):\n    on_mount(lambda: on_mount())\n    return p(\"x\")\n";
    rejects(source, "`on_mount` is the name of spidder's `on_mount()`", 3);
}

#[test]
fn lifetime_calls_elsewhere_say_where_they_go() {
    // In a handler, or under an `if` in the body: the component's lifetime
    // starts and stops them, so each is on a line of the body.
    let app = |body: &str| format!("@component\ndef App():\n    shown, set_shown = state(False)\n{body}");
    let in_handler = |line: &str| app(&format!("    def show():\n        {line}\n\n    return button(\"x\", on_click=show)\n"));
    let under_if = |line: &str| app(&format!("    if shown:\n        {line}\n    return p(\"x\")\n"));
    let place = "goes on a line of its own in a component's body, outside any `if` or loop";
    rejects(&in_handler("after(5, lambda: set_shown(False))"), &format!("`after()` {place}"), 5);
    rejects(&under_if("after(5, lambda: set_shown(False))"), "have the handler show a component with `after()` in its body", 5);
    rejects(&in_handler("every(1, lambda: set_shown(True))"), "`Stopwatch() if running else None`", 5);
    rejects(&in_handler("on_mount(lambda: set_shown(True))"), &format!("`on_mount()` {place}: it runs once, when the component appears"), 5);
    rejects(&under_if("on_cleanup(lambda: set_shown(False))"), "it runs once, when the component leaves", 5);
}

#[test]
fn a_list_of_elements_can_be_passed_positionally() {
    let source = "@component\ndef App():\n    return ul([li(\"Ada\"), li(\"Grace\")], className=\"names\")\n";
    let js = compile(source).expect("a positional list is several children");
    assert_eq!(js.matches(r#"document.createElement("li")"#).count(), 2, "{js}");
    assert_eq!(js.matches(".appendChild(__el").count(), 2, "{js}");
}

#[test]
fn an_element_used_as_a_value_says_so() {
    let source = "@component\ndef App():\n    return p(len(li(\"x\")))\n";
    rejects(source, "`li(...)` makes an element, so it cannot be used as a value here", 3);
}

// --- Sending data -------------------------------------------------------------

#[test]
fn post_gives_a_function_and_pending_and_error() {
    let source = r#"
@component
def Todos():
    todos, loading, error, reload = fetch("/api/todos")
    text, set_text = state("")
    create, creating, create_error = post("/api/todos", then=reload)
    return form(
        on_submit=lambda: create({"text": text}),
        children=[button("Add", type="submit", disabled=creating)],
    )
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains("const creating = __rt.signal(false);"), "{js}");
    assert!(js.contains("const create_error = __rt.signal(null);"), "{js}");
    assert!(
        js.contains(r#"const create = __rt.send("POST", () => "/api/todos", creating, create_error, null, reload, null);"#),
        "{js}"
    );
    assert!(js.contains(r#"create(({"text": text.get()}))"#), "{js}");
}

#[test]
fn every_method_and_a_result_and_a_then_lambda() {
    let source = r#"
@component
def Row(todo: dict):
    saved, set_saved = state("")
    remove, removing, error = delete(f"/api/todos/{todo['id']}")
    edit, editing, edit_error, edited = put(f"/api/todos/{todo['id']}", then=lambda answer: set_saved(answer["text"]))
    change, changing, change_error = patch("/api/x")
    return li(button("x", on_click=remove), button("e", on_click=lambda: edit({"text": "new"})))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"__rt.send("DELETE", () => ("/api/todos/" + __rt.str(__rt.pyKey(todo(), "id"))), removing, error, null, null, null)"#), "{js}");
    assert!(js.contains(r#"__rt.send("PUT", () => ("/api/todos/" + __rt.str(__rt.pyKey(todo(), "id"))), editing, edit_error, edited, (answer) => set_saved(__rt.pyKey(answer, "text")), null)"#), "{js}");
    assert!(js.contains(r#"__rt.send("PATCH", () => "/api/x""#), "{js}");
    assert!(js.contains("const edited = __rt.signal(null);"), "{js}");
}

#[test]
fn download_saves_the_answer_as_a_file() {
    let source = r#"
@component
def App(token: str):
    last, set_last = state("")
    save, saving, error, saved = download("/api/x.csv", headers={"Authorization": token}, then=set_last)
    named, naming, name_error = download(f"/api/{token}", name=f"{token}.csv")
    return div(button("Save", on_click=save, disabled=saving), button("Stop", on_click=save.cancel), button("Named", on_click=lambda: named()))
"#;
    let js = compile(source).expect("should compile");
    assert!(
        js.contains(r#"__rt.send("GET", () => "/api/x.csv", saving, error, saved, set_last, { headers: () => ({"Authorization": token()}), reading: (response) => __rt.saveResponse(response, null) })"#),
        "{js}"
    );
    assert!(js.contains(r#"{ reading: (response) => __rt.saveResponse(response, (__rt.str(token()) + ".csv")) }"#), "{js}");
    assert!(js.contains("save.cancel()"), "{js}");
}

#[test]
fn download_misuse_is_reported() {
    let app = |line: &str| format!("@component\ndef App():\n    {line}\n    return p(\"x\")\n");
    rejects(&app("save = download(\"/x\")"), "`download()` gives three or four values to unpack", 3);
    rejects(&app("save, saving, error, name, progress = download(\"/x\")"), "`save, saving, error = download(url)`", 3);
    rejects(&app("save, saving, error = download(\"/x\", \"x.csv\")"), "`download()` takes one URL", 3);
    rejects(
        &app("save, saving, error = download(\"/x\", optimistic=None)"),
        "`download()` does not take `optimistic=`; it takes `name=`, `headers=`, `credentials=`, `retries=` and `then=`",
        3,
    );
    rejects(&app("send, sending, error = post(\"/x\", name=\"a\")"), "`post()` does not take `name=`", 3);
    // It sends nothing, so it takes nothing.
    let source = "@component\ndef App():\n    save, saving, error = download(\"/x\")\n    return button(\"x\", on_click=lambda: save({}))\n";
    rejects(source, "save", 4);
    let source = "@component\ndef App():\n    return button(\"x\", on_click=lambda: download(\"/x\"))\n";
    rejects(source, "`send, sending, error = download(\"/x\")` declares the request once", 3);
}

#[test]
fn an_apps_own_download_stays_its_own() {
    let source = r#"
def download(name: str) -> str:
    return name + ".csv"

@component
def App():
    picked, set_picked = state("")
    file = download("sales")
    return button(file, on_click=lambda: set_picked(download("x")))
"#;
    let js = compile(source).expect("should compile");
    assert!(js.contains(r#"download("sales")"#) && js.contains(r#"set_picked(download("x"))"#) && !js.contains("__rt.send"), "{js}");
}

#[test]
fn headers_and_credentials_are_passed_as_options() {
    let source = r#"
@component
def Me(token: str):
    me, loading, error = fetch("/api/me", headers={"Authorization": f"Bearer {token}"}, credentials="include")
    save, saving, save_error = post("/api/me", headers={"X-Test": "yes"})
    return p(me["name"] if me else "-")
"#;
    let js = compile(source).expect("should compile");
    assert!(
        js.contains(r#"__rt.fetchJson(() => "/api/me", me, loading, error, { headers: () => ({"Authorization": ("Bearer " + __rt.str(token()))}), credentials: "include" });"#),
        "{js}"
    );
    assert!(js.contains(r#"{ headers: () => ({"X-Test": "yes"}) }"#), "{js}");
}

#[test]
fn sending_misuse_is_reported() {
    let source = "@component\ndef App():\n    save, saving = post(\"/x\")\n    return p(\"x\")\n";
    rejects(source, "`post()` gives three to five values to unpack", 3);

    let source = "@component\ndef App():\n    save, saving, error = post(\"/x\", {\"a\": 1})\n    return p(\"x\")\n";
    rejects(source, "`post()` takes one URL", 3);

    let source = "@component\ndef App():\n    save, saving, error = post(\"/x\", body={})\n    return p(\"x\")\n";
    rejects(source, "`post()` does not take `body=`; it takes `headers=`, `credentials=`, `retries=`, `stream=`, `then=` and `optimistic=`", 3);

    let source = "@component\ndef App():\n    data, loading, error = fetch(\"/x\", then=None)\n    return p(\"x\")\n";
    rejects(source, "`fetch()` does not take `then=`, and needs none", 3);
    let err = compile(source).expect_err("rejects").to_string();
    assert!(err.contains("then=reload") && !err.contains("except"), "{err}");

    let source = "@component\ndef App():\n    data, loading, error = fetch(\"/x\", timeout=5)\n    return p(\"x\")\n";
    rejects(source, "`fetch()` does not take `timeout=`; it takes `headers=`, `credentials=`, `retries=` and `stream=`", 3);

    let source = "@component\ndef App():\n    save, saving, error = post(\"/x\", credentials=\"all\")\n    return p(\"x\")\n";
    rejects(source, "`credentials=` is \"omit\", \"same-origin\" or \"include\"", 3);

    let source = "@component\ndef App():\n    save, saving, error = post(\"/x\", then=\"done\")\n    return p(\"x\")\n";
    rejects(source, "`then=` takes a function to run after it succeeds", 3);

    // A `def` the component defines.
    let source = "@component\ndef App():\n    def saved(answer):\n        print(answer)\n    def shown():\n        print(1)\n    save, saving, error = post(\"/x\", then=saved, optimistic=shown)\n    return p(\"x\")\n";
    let js = compile(source).expect("a def as then= and optimistic=");
    assert!(js.contains(", saved, { optimistic: shown"), "{js}");
    let source = "@component\ndef App():\n    def saved(answer, extra):\n        print(answer)\n    save, saving, error = post(\"/x\", then=saved)\n    return p(\"x\")\n";
    rejects(source, "callback `saved` takes 1 argument(s), found 2", 5);

    let source = "@component\ndef App():\n    save, saving, error = post(\"/x\")\n    return button(\"x\", on_click=lambda: save(1, 2))\n";
    rejects(source, "callback `save` takes 1 argument(s), found 2", 4);
}

// --- Everyday Python (Phase 8) ----------------------------------------------

/// The JavaScript for `p(<expr>)` in a component with a few values.
fn expr_js(expr: &str) -> String {
    let source = format!(
        "@component\ndef E():\n    n, set_n = state(7)\n    s, set_s = state(\"ab\")\n    xs, set_xs = state([1, 2])\n    d, set_d = state({{\"a\": 1}})\n    return p({expr})\n"
    );
    compile(&source).unwrap_or_else(|err| panic!("`{expr}` should compile: {err}"))
}

#[test]
fn arithmetic_follows_python() {
    // Each operator goes through the runtime, which behaves like Python:
    // `-7 // 2` is -4, `"ab" * 3` repeats, dividing by zero raises.
    for (op, function) in [("-", "pySub"), ("*", "pyMul"), ("/", "pyDiv"), ("//", "pyFloordiv"), ("%", "pyMod"), ("**", "pyPow")] {
        let js = expr_js(&format!("n {op} 2"));
        assert!(js.contains(&format!("__rt.{function}(n.get(), 2)")), "{op}: {js}");
    }
    assert!(expr_js("-n").contains("__rt.pyNeg(n.get())"));
    assert!(expr_js("+n").contains("__rt.pyPos(n.get())"));
    // A negative literal stays a literal.
    assert!(expr_js("-3").contains("(-3)") || expr_js("-3").contains("-3"));
}

#[test]
fn builtins_and_methods_call_the_runtime() {
    assert!(expr_js("round(n / 3, 2)").contains("__rt.pyRound(__rt.pyDiv(n.get(), 3), 2)"));
    assert!(expr_js("max(n, 10)").contains("__rt.pyMax(n.get(), 10)"));
    assert!(expr_js("s.upper()").contains("__rt.pyUpper(s.get())"));
    assert!(expr_js("\", \".join(s.split())").contains("__rt.pyJoin(\", \", __rt.pySplit(s.get()))"));
    assert!(expr_js("d.get(\"b\", 0)").contains("__rt.pyGet(d.get(), \"b\", 0)"));
    // With no argument, `str()`, `int()` and friends are constants, written once.
    assert!(expr_js("int()").contains("createTextNode(\"0\")"), "{}", expr_js("int()"));
}

#[test]
fn slices_and_computed_indexes() {
    assert!(expr_js("xs[1:]").contains("__rt.pySlice(xs.get(), 1, null, null)"));
    assert!(expr_js("s[::-1]").contains("__rt.pySlice(s.get(), null, null, (-1))") || expr_js("s[::-1]").contains("__rt.pySlice(s.get(), null, null, -1)"));
    assert!(expr_js("xs[n]").contains("__rt.pyAt(xs.get(), n.get())"));
    // A literal position keeps the direct form.
    assert!(expr_js("xs[0]").contains("__rt.pyPosition(xs.get(), 0)"));
}

#[test]
fn format_specs_and_repr() {
    let js = expr_js("f\"{n:05d} {s!r}\"");
    assert!(js.contains("__rt.pyFormat(n.get(), \"05d\", false)"), "{js}");
    assert!(js.contains("__rt.pyFormat(s.get(), \"\", true)"), "{js}");
    // A formatted part is already text: no `str()` around it.
    assert!(!js.contains("__rt.str(__rt.pyFormat"), "{js}");
}

#[test]
fn loops_unpack_into_names() {
    let source = "@component\ndef L():\n    xs, set_xs = state([\"a\"])\n    return ul([li(f\"{i}:{x}\", key=x) for i, x in enumerate(xs)])\n";
    let js = compile(source).expect("compiles");
    // The key function destructures; the row reads positions of its item.
    assert!(js.contains("__rt.pyEnumerate(xs.get()), ([i, x]) => x"), "{js}");
    assert!(js.contains(".get().at(0)") && js.contains(".get().at(1)"), "{js}");

    // As a value (not rows), the item is destructured in the parameter.
    let value = expr_js("str([a * b for a, b in zip(xs, xs)])");
    assert!(value.contains(".map(([a, b]) => __rt.pyMul(a, b))"), "{value}");
}

#[test]
fn everyday_python_errors() {
    let wrap = |expr: &str| format!("@component\ndef E():\n    s, set_s = state(\"x\")\n    return p({expr})\n");
    rejects(&wrap("s.expandtabs()"), "expandtabs", 4);
    rejects(&wrap("round(1, 2, 3)"), "round", 4);
    rejects(&wrap("f\"{s:q}\""), "q", 4);
    rejects(&wrap("f\"{s!a}\""), "", 4);
}

#[test]
fn constants_and_helpers_at_the_top_of_a_file() {
    let source = r#"
TAX = 0.2
SIZES: list = ["S", "M"]

def money(amount, places=2):
    """Format an amount."""
    rounded = round(amount, places)
    return f"${rounded:,.2f}"

def taxed(amount, *, rate=TAX):
    return amount * (1 + rate)

@component
def Cart():
    price, set_price = state(10)
    return div(p(money(taxed(price, rate=0.1))), p(SIZES[-1]), p(money(price, places=0)))
"#;
    let js = compile(source).expect("compiles");
    assert!(js.contains("export const TAX = 0.2;"), "{js}");
    assert!(js.contains("export const SIZES = [\"S\", \"M\"];"), "{js}");
    assert!(js.contains("export function money(amount, places = 2) {"), "{js}");
    assert!(js.contains("  let rounded;\n  rounded = __rt.pyRound(amount, places);"), "{js}");
    assert!(js.contains("export function taxed(amount, rate = TAX) {"), "{js}");
    // Keywords become positions; the call is live because `price` is read.
    assert!(js.contains("money(taxed(price.get(), 0.1))"), "{js}");
    assert!(js.contains("money(price.get(), 0)"), "{js}");
    assert!(js.contains("__rt.pyPosition(SIZES, -1)"), "{js}");
}

#[test]
fn helpers_can_assign_a_name_again() {
    let source = "def shout(text):\n    text = text.strip()\n    loud = text.upper()\n    loud = loud + \"!\"\n    return loud\n\n@component\ndef E():\n    return p(shout(\" hi \"))\n";
    let js = compile(source).expect("compiles");
    // Declared once; a second `let`, or `let` on a parameter, is a
    // JavaScript syntax error.
    assert!(js.contains("  text = __rt.pyStrip(text);"), "{js}");
    assert!(js.contains("  let loud;\n  text = __rt.pyStrip(text);\n  loud = __rt.pyUpper(text);"), "{js}");
    assert!(js.contains("  loud = (__rt.str(loud) + \"!\");"), "{js}");
    assert_eq!(js.matches("let ").count(), 1, "{js}");
}

#[test]
fn helper_calls_are_checked() {
    let helper = "def area(w, h=1):\n    return w * h\n\n";
    let wrap = |call: &str| format!("{helper}@component\ndef E():\n    return p({call})\n");
    rejects(&wrap("area()"), "`area()` is missing its argument `w`", 6);
    rejects(&wrap("area(1, 2, 3)"), "`area()` takes 2 positional arguments but 3 were given", 6);
    rejects(&wrap("area(1, depth=2)"), "`area()` has no parameter `depth`", 6);
    rejects(&wrap("area(1, w=2)"), "`area()` got two values for `w`", 6);
    rejects(&wrap("str(area)"), "`area` is a function: call it here", 6);
    // A middle argument left to its default is `undefined` in JavaScript.
    let js = compile("def box(a, b=1, c=2):\n    return a + b + c\n\n@component\ndef E():\n    return p(box(1, c=5))\n").expect("compiles");
    assert!(js.contains("box(1, undefined, 5)"), "{js}");
}

#[test]
fn helper_and_constant_errors() {
    rejects("def f(x):\n    async def g():\n        return 1\n    return g()\n\n@component\ndef E():\n    return p(f(1))\n", "cannot contain an `async def`: write a plain `def`", 2);
    rejects("A = B\nB = 1\n\n@component\ndef E():\n    return p(A)\n", "`B` is used before it is defined", 1);
    rejects("a, b = 1, 2\n\n@component\ndef E():\n    return p(a)\n", "unpacking assignment", 1);
    rejects("def span(x):\n    return x\n\n@component\ndef E():\n    return p(\"x\")\n", "cannot be named `span`: that name is an HTML element", 1);
    rejects("def f(a, /):\n    return a\n\n@component\ndef E():\n    return p(f(a=1))\n", "takes `a` by position only", 6);
    // Module dunders are metadata, not constants.
    compile("__all__ = [\"E\"]\n\n@component\ndef E():\n    return p(\"x\")\n").expect("compiles");
    // Inside a component, a prop or state shadows a module name, as in Python.
    let js = compile("N = 1\n\n@component\ndef E(N: int = 2):\n    return p(N)\n").expect("compiles");
    assert!(js.contains("__rt.str(N())"), "{js}");
}

#[test]
fn top_level_statements_that_would_never_run_are_errors() {
    let app = "\n\n@component\ndef E():\n    return p(\", \".join(PEOPLE))\n";
    // Once these were left out of the build without a word: the page showed
    // the list unsorted where Python sorts it.
    rejects(&format!("PEOPLE = [\"b\", \"a\"]\nPEOPLE.sort(){app}"), "`PEOPLE.sort()` at the top of a file is never run", 2);
    rejects(&format!("PEOPLE = [\"b\", \"a\"]\nPEOPLE.sort(){app}"), "`PEOPLE = sorted([...])`", 2);
    rejects(&format!("PEOPLE = [\"b\"]\nPEOPLE.append(\"a\"){app}"), "`PEOPLE = [...]`", 2);
    rejects(&format!("PEOPLE = []\nN = 1\nN += 1{app}"), "`N += ...` at the top of a file", 3);
    rejects(&format!("PEOPLE = []\nfor x in range(3):\n    PEOPLE = PEOPLE + [x]{app}"), "A `for` loop at the top of a file", 2);
    rejects(&format!("PEOPLE = []\nif len(PEOPLE) == 0:\n    PEOPLE = [\"a\"]{app}"), "`NAME = a if test else b`", 2);
    rejects(&format!("PEOPLE = []\nprint(PEOPLE){app}"), "A call on a line of its own at the top of a file", 2);
    // What plain Python runs and the browser has no use for is still left out.
    compile(&format!("\"\"\"Docs.\"\"\"\nPEOPLE = []\n...\nif __name__ == \"__main__\":\n    print(PEOPLE){app}")).expect("compiles");
    compile(&format!("from typing import TYPE_CHECKING\nPEOPLE = []\nif TYPE_CHECKING:\n    pass{app}")).expect("compiles");
}

#[test]
fn changing_a_constant_in_a_body_says_to_work_out_a_new_value() {
    let constant = "PEOPLE = [\"b\", \"a\"]\n\n@component\ndef E():\n";
    rejects(&format!("{constant}    PEOPLE.sort()\n    return p(\"x\")\n"), "`PEOPLE.sort()` changes `PEOPLE`, a constant of the file", 5);
    rejects(&format!("{constant}    PEOPLE.sort()\n    return p(\"x\")\n"), "`people = sorted(PEOPLE)`", 5);
    rejects(&format!("{constant}    PEOPLE.append(\"c\")\n    return p(\"x\")\n"), "`people = PEOPLE + [item]`", 5);
}

// --- Statements in helpers -------------------------------------------------

/// A helper whose body is `body` (indented four spaces), called by a component.
fn helper_with(body: &str) -> String {
    let body: String = body.lines().map(|line| format!("    {line}\n")).collect();
    format!("def f(x):\n{body}\n@component\ndef E():\n    return p(f([1]))\n")
}

#[test]
fn helpers_branch_loop_and_catch() {
    let js = compile(&helper_with(
        "total = 0\nfor i, n in enumerate(x):\n    if n < 0:\n        continue\n    elif n > 9:\n        break\n    total += n\nwhile total > 100:\n    total //= 2\ntry:\n    total = 1 / total\nexcept (ZeroDivisionError, KeyError) as e:\n    return str(e)\nfinally:\n    pass\nreturn total",
    ))
    .expect("compiles");
    // Every local declared once, at the top, as Python scopes them.
    assert!(js.contains("  let total, i, n, e;\n"), "{js}");
    assert!(js.contains("  for ([i, n] of __rt.pyEnumerate(x)) {"), "{js}");
    assert!(js.contains("    } else if ((n > 9)) {\n      break;"), "{js}");
    assert!(js.contains("total = __rt.pyAdd(total, n);"), "{js}");
    assert!(js.contains("  while ((total > 100)) {"), "{js}");
    assert!(js.contains("if (__rt.pyCatches(__e1, [\"ZeroDivisionError\", \"KeyError\"])) {"), "{js}");
    assert!(js.contains("e = __rt.pyMessage(__e1);"), "{js}");
    assert!(js.contains("} else {\n      throw __e1;"), "{js}");
}

#[test]
fn helpers_return_none_when_they_fall_off_the_end() {
    let js = compile(&helper_with("if x:\n    return 1")).expect("compiles");
    assert!(js.contains("    return 1;\n  }\n  return null;\n}"), "{js}");
    let js = compile(&helper_with("return 2")).expect("compiles");
    assert!(!js.contains("return null"), "{js}");
}

#[test]
fn helpers_guard_reads_that_might_come_before_a_value() {
    // `y` is set on one branch only: reading it may raise UnboundLocalError.
    let js = compile(&helper_with("if x:\n    y = 1\nreturn y")).expect("compiles");
    assert!(js.contains("return __rt.pyBound(y, \"y\");"), "{js}");
    // Set on both branches: certain, so read plainly.
    let js = compile(&helper_with("if x:\n    y = 1\nelse:\n    y = 2\nreturn y")).expect("compiles");
    assert!(js.contains("return y;"), "{js}");
    // A comprehension's own name is never guarded.
    let js = compile(&helper_with("out = [y for y in x]\nreturn out")).expect("compiles");
    assert!(!js.contains("pyBound"), "{js}");
}

#[test]
fn helpers_change_only_what_they_made() {
    let js = compile(&helper_with("rows = list(x)\nrows.append(1)\nrows[0] = 2\ncounts = {}\ncounts[\"a\"] = 1\ndel counts[\"a\"]\nreturn rows"))
        .expect("compiles");
    assert!(js.contains("rows.push(1);"), "{js}");
    assert!(js.contains("__rt.pySetAt(rows, 0, 2);"), "{js}");
    assert!(js.contains("__rt.pyDelAt(counts, \"a\");"), "{js}");
    // A parameter, or another name for it, belongs to the caller.
    rejects(&helper_with("x.append(1)\nreturn x"), "`x.append()` changes `x`, which this function did not make", 2);
    rejects(&helper_with("y = x\ny[0] = 1\nreturn y"), "Change a copy: `mine = list(y)` or `mine = {**y}`", 3);
    rejects(&helper_with("d = {}\nd.sort()\nreturn d"), "`sort()` is not something a dict this function made can do here", 3);
    rejects(&helper_with("r = []\nr.insert(1)\nreturn r"), "`r.insert()` takes 2 arguments, found 1", 3);
}

#[test]
fn helper_statement_errors() {
    rejects(&helper_with("break"), "`break` or `continue` outside a loop", 2);
    rejects(&helper_with("raise"), "a bare `raise` outside an `except`", 2);
    rejects(&helper_with("raise MyError()"), "`MyError` is not an error spidder knows", 2);
    rejects(&helper_with("try:\n    return 1\nexcept Oops:\n    return 2"), "`Oops` is not an error spidder knows", 4);
    rejects(&helper_with("with x as (a, b):\n    pass\nreturn 1"), "this `with ... as` target: name it", 2);
    rejects(&helper_with("x.upper()\nreturn 1"), "a line that computes a value and drops it", 2);
    rejects(&helper_with("a = b = 1\nreturn a"), "a chained assignment", 2);
    rejects(&helper_with("try:\n    return 1\nexcept:\n    return 2\nexcept ValueError:\n    return 3"), "a bare `except:` before another `except`", 4);
    rejects(&helper_with("global y\nreturn 1"), "a `global` name that is not a constant set at the top of this file", 2);
    rejects(&helper_with("nonlocal y\nreturn 1"), "a `nonlocal` name no function around it has", 2);
}

// --- Shared state ------------------------------------------------------------

const SHARED: &str = r#"
count, set_count = state(0)

@component
def Show():
    return p(f"{count} clicks")

@component
def Add():
    return button("+", on_click=lambda: set_count(count + 1))
"#;

#[test]
fn shared_state_is_one_signal_for_every_component() {
    let js = compile(SHARED).expect("compiles");
    // Made once, when the file loads, with a setter any component can call.
    assert!(js.contains("export const count = __rt.signal(0);"), "{js}");
    assert!(js.contains("export const set_count = (v) => count.set(v);"), "{js}");
    assert_eq!(js.matches("__rt.signal(").count(), 1, "{js}");
    // Read and set like a component's own state.
    assert!(js.contains("__rt.effect(() => { __txt2.data = (__rt.str(count.get()) + \" clicks\"); });"), "{js}");
    assert!(js.contains("set_count((count.get() + 1))"), "{js}");
}

#[test]
fn a_components_own_names_shadow_shared_state() {
    // As in Python, a local name hides the module's.
    let source = "count, set_count = state(0)\n\n@component\ndef Own():\n    count, set_count = state(5)\n    return p(count)\n\n@component\ndef Prop(count: int):\n    return p(count)\n";
    let js = compile(source).expect("compiles");
    assert!(js.contains("  const count = __rt.signal(5);"), "{js}");
    assert!(js.contains("__rt.str(count())"), "{js}");
}

#[test]
fn shared_state_errors() {
    let helper = |body: &str| format!("cart, set_cart = state([])\n\ndef f():\n    {body}\n\n@component\ndef E():\n    return p(f())\n");
    rejects(&helper("return len(cart)"), "`cart` is shared state, which only a component reads or sets", 4);
    rejects(&helper("return set_cart([])"), "`set_cart` is shared state", 4);
    rejects("cart, set_cart = state([])\nN = len(cart)\n\n@component\ndef E():\n    return p(N)\n", "`cart` is shared state", 2);
    rejects("cart = state([])\n\n@component\ndef E():\n    return p(\"x\")\n", "`state()` must be unpacked into a value and a setter", 1);
    rejects("x, y = state(1, 2)\n\n@component\ndef E():\n    return p(x)\n", "`state()` takes exactly one initial value", 1);
    rejects("cart, set_cart = state([])\ncart = 1\n\n@component\ndef E():\n    return p(\"x\")\n", "two components named `cart`", 2);
}

#[test]
fn a_helper_that_sets_shared_state_says_only_a_component_can() {
    let store = "account, set_account = state(None)\n\ndef sign_in(name):\n    set_account({\"name\": name})\n\n";
    // The helper's line.
    let shown = format!("{store}@component\ndef Login():\n    return p(str(account))\n");
    rejects(
        &shown,
        "`set_account()` sets shared state, and only a component sets state: a function outside any component can't, \
         since its change would not reach what shows it. Set it in a component's handler, `on_click=lambda: set_account(...)`, \
         or in a `def` inside the component",
        4,
    );
    // A handler that calls a helper on its own.
    let called = "def sign_in(name):\n    return name\n\n@component\ndef Login():\n    who, set_who = state(\"\")\n    return button(\"Sign in\", on_click=lambda: sign_in(\"Ada\"))\n";
    rejects(
        called,
        "`sign_in()` is a function outside the component: it can work out a value, but it can't set state, so a handler's lambda can't call it alone. \
         Set the state with its setter, `on_click=lambda: set_x(...)`, or move `sign_in` into the component as a `def`",
        7,
    );
    // What it suggests compiles: a `def` of the component's sets shared state.
    compile("account, set_account = state(None)\n\n@component\ndef Login():\n    def sign_in(name):\n        set_account({\"name\": name})\n    return button(\"Sign in\", on_click=lambda: sign_in(\"Ada\"))\n")
        .expect("a def of the component's");
    // A helper's result, used, is still fine in a handler.
    compile("def double(n):\n    return n * 2\n\n@component\ndef C():\n    n, set_n = state(1)\n    return button(\"x\", on_click=lambda: set_n(double(n)))\n")
        .expect("a helper's value");
}

// --- Calling JavaScript --------------------------------------------------------

#[test]
fn js_functions_are_imported_and_called() {
    let source = r#"
@js("https://cdn.jsdelivr.net/npm/canvas-confetti@1.9.3/+esm", name="default")
def confetti(options: dict = {"spread": 70}): ...

@js("./chart.js", name="drawChart")
def draw_chart(element, points: list): ...

@js("./text.js")
def shout(text: str) -> str: ...

@component
def App():
    points, set_points = state([1, 2])
    return div(
        div(use=lambda el: draw_chart(el, points)),
        p(shout("a") + shout("b")),
        button("Party", on_click=lambda: confetti()),
    )
"#;
    let js = compile(source).expect("compiles");
    assert!(js.contains("import { default as __js_confetti } from \"https://cdn.jsdelivr.net/npm/canvas-confetti@1.9.3/+esm\";\nexport const confetti = __rt.jsFunction(__js_confetti);"), "{js}");
    assert!(js.contains("import { drawChart as __js_draw_chart } from \"./chart.js\";"), "{js}");
    // Given the element once it is on the page; `points` is read inside, so it runs again.
    assert!(js.contains("__rt.use(__el2, (el) => draw_chart(el, points.get()));"), "{js}");
    // `-> str` says both sides are strings, so `+` needs no run-time check.
    assert!(js.contains("(shout(\"a\") + shout(\"b\"))"), "{js}");
    // A default written in Python is passed: JavaScript cannot see it.
    assert!(js.contains("confetti(({\"spread\": 70}))"), "{js}");

    let release = spidder_compiler::compile_release(source).expect("bundles");
    assert!(release.starts_with("import{default as __js1}from\"https://cdn.jsdelivr.net/npm/canvas-confetti@1.9.3/+esm\";"), "{release}");
    // Made callable as Python calls it: a class with `new`.
    assert!(release.contains("const draw_chart=__rt.jsFunction(__js2)"), "{release}");
}

#[test]
fn js_errors() {
    let with = |decorator: &str, body: &str| format!("{decorator}\ndef f(x) -> str:\n    {body}\n\n@component\ndef E():\n    return p(f(1))\n");
    rejects(&with("@js(\"chart.js\")", "..."), "`chart.js` is a package name, which needs a bundler", 1);
    rejects(&with("@js(\"./chart.css\")", "..."), "is not a JavaScript file", 1);
    rejects(&with("@js(\"./chart.js\")", "return x"), "functions are written in JavaScript", 3);
    rejects(&with("@js(\"./chart.js\", label=\"x\")", "..."), "takes one keyword, `name=", 1);
    compile(&with("@js(\"./chart.js\")", "\"\"\"Draws it.\"\"\"\n    ...")).expect("a docstring and `...` compile");
    rejects("@js(\"./a.js\")\ndef f(x): ...\n\n@component\ndef E():\n    return p(f())\n", "`f()` is missing its argument `x`", 6);
    rejects("@component\ndef E():\n    return div(use=lambda: 1)\n", "`use=` takes a lambda of one name", 3);
}

#[test]
fn js_given_a_browser_object_or_a_data_url_says_what_to_write() {
    let app = |decorator: &str, def: &str| format!("{decorator}\n{def}\n\n@component\ndef App():\n    return p(\"x\")\n");
    rejects(
        &app("@js(\"localStorage\", name=\"getItem\")", "def get_item(key: str) -> str: ..."),
        "`localStorage` is the browser's, not a module: write the function in a file beside this one, storage.js, as \
         `export function getItem(key) { return localStorage.getItem(key); }`, and name that file: `@js(\"./storage.js\", name=\"getItem\")`",
        1,
    );
    rejects(
        &app("@js(\"navigator.clipboard\", name=\"writeText\")", "def copy_text(text: str): ..."),
        "`export function writeText(text) { return navigator.clipboard.writeText(text); }`, and name that file: `@js(\"./clipboard.js\", name=\"writeText\")`",
        1,
    );
    // Without `name=`, the function's own name is the export.
    rejects(&app("@js(\"window\")", "def alert(text: str): ..."), "browser.js, as `export function alert(text) { return window.alert(text); }`", 1);
    rejects(
        &app("@js(\"data:text/javascript,export function hello() { return 'hi'; }\", name=\"hello\")", "def hello() -> str: ..."),
        "`@js` takes a JavaScript file beside this one, `@js(\"./hello.js\")`, or an `https://` URL, not a `data:` URL: put the code in a file",
        1,
    );
    // A package name still gets its own advice.
    rejects(&app("@js(\"chart.js\")", "def draw(el): ..."), "`chart.js` is a package name, which needs a bundler", 1);
}

#[test]
fn the_result_of_a_js_function_is_used_only_when_it_says_what_it_returns() {
    let app = |line: &str| {
        format!(
            "@js(\"./lib.js\", name=\"copyText\")\ndef copy_text(text: str): ...\n\n@component\ndef App():\n    said, set_said = state(\"\")\n    def copy():\n        {line}\n    return div(button(\"Copy\", on_click=copy), div(use=lambda el: copy_text(said)), p(said))\n"
        )
    };
    rejects(
        &app("ok = copy_text(\"hello\")\n        set_said(f\"ok is {ok}\")"),
        "`copy_text` doesn't say what it returns, so its result can't be used: what JavaScript returns may be \
         nothing Python can read (a Promise shows as `{}`). Add the return type it has (`-> bool`, `-> str`), \
         or call it on a line of its own",
        8,
    );
    // Called for what it does: on a line of its own, in a handler's lambda,
    // on_mount's, and `use=`, whose result is spidder's to clean up with.
    let js = compile(&app("copy_text(\"hello\")")).expect("a line of its own");
    assert!(js.contains("copy_text(\"hello\");"), "{js}");
    compile(
        "@js(\"./lib.js\")\ndef copy_text(text: str): ...\n\n@component\ndef App():\n    on_mount(lambda: copy_text(\"x\"))\n    return button(\"Copy\", on_click=lambda: copy_text(\"y\"))\n",
    )
    .expect("lambdas that call it");
    // With a return type, its result is a value like any other.
    compile("@js(\"./lib.js\")\ndef shout(text: str) -> str: ...\n\n@component\ndef App():\n    return p(shout(\"hi\"))\n").expect("-> str");
}

#[test]
fn a_js_function_takes_a_handler_where_its_hint_says_callable() {
    let app = |hint: &str, given: &str| {
        format!(
            "from typing import Callable\n\n@js(\"./lib.js\", name=\"watchClicks\")\ndef watch_clicks(element, report{hint}): ...\n\n@component\ndef App():\n    clicks, set_clicks = state(0)\n    def counted(n: int):\n        set_clicks(clicks + n)\n    def double(n):\n        return n * 2\n    return div(div(\"Go\", use=lambda el: watch_clicks(el, {given})), p(clicks))\n"
        )
    };
    let hinted = ": Callable[[int], None]";
    // A lambda and a def run later, as a handler does, and read what is current then.
    let js = compile(&app(hinted, "lambda n: set_clicks(clicks + n)")).expect("a lambda");
    assert!(js.contains("watch_clicks(el, ((n) => set_clicks(__rt.pyAdd(clicks.get(), n))))"), "{js}");
    let js = compile(&app(hinted, "counted")).expect("a def");
    assert!(js.contains("watch_clicks(el, (counted))"), "{js}");
    let js = compile(&app(hinted, "report=lambda n: set_clicks(n)")).expect("a keyword");
    assert!(js.contains("watch_clicks(el, ((n) => set_clicks(n)))"), "{js}");
    // A setter is a value, with a hint or without.
    compile(&app(hinted, "set_clicks")).expect("a setter, hinted");
    compile(&app("", "set_clicks")).expect("a setter, no hint");
    // So is a def that only works out a value.
    compile(&app("", "double")).expect("a def that changes nothing");
    rejects(&app(hinted, "lambda: set_clicks(1)"), "callback `report` takes 1 argument(s), found 0", 13);
    rejects(
        &app("", "lambda n: set_clicks(n)"),
        "`report` of `watch_clicks()` takes a handler only when its hint says so: `report: Callable[[int], None]`",
        13,
    );
    rejects(&app("", "counted"), "takes a handler only when its hint says so", 13);
}

// --- map, filter and isinstance ----------------------------------------------

#[test]
fn map_and_filter_are_comprehensions() {
    let source = "def f(xs):\n    return [list(map(str.upper, xs)), list(filter(lambda x: x != \"b\", xs)), list(map(len, xs)), isinstance(xs, (list, dict))]\n\n@component\ndef E():\n    return p(str(f([\"a\"])))\n";
    let js = compile(source).expect("compiles");
    // `list(...)` around a list that is new already copies nothing.
    assert!(js.contains("__rt.list(xs).map((__each1) => __rt.pyUpper(__each1))"), "{js}");
    assert!(!js.contains("__rt.list(__rt.list("), "{js}");
    assert!(js.contains(".filter((x) => (x !== \"b\"))"), "{js}");
    assert!(js.contains("__rt.len(__each1)"), "{js}");
    assert!(js.contains("__rt.pyIsinstance(xs, [\"list\", \"dict\"])"), "{js}");
}

#[test]
fn map_filter_and_isinstance_errors() {
    let with = |call: &str| format!("def f(xs):\n    return {call}\n\n@component\ndef E():\n    return p(str(f([1])))\n");
    rejects(&with("list(map(print, xs))"), "`map()` takes a lambda, a builtin such as `str`", 2);
    rejects(&with("list(map(lambda a, b: a, xs))"), "`map()` takes a lambda of one argument", 2);
    rejects(&with("list(map(str, xs, xs))"), "`map()` takes a function and one list here", 2);
    rejects(&with("isinstance(xs, frozenset)"), "`isinstance()` checks str, int, float, bool, list, tuple, set, dict and a class of the app's", 2);
    rejects("def two(a, b):\n    return a\n\ndef f(xs):\n    return list(map(two, xs))\n\n@component\ndef E():\n    return p(str(f([1])))\n", "must take one argument", 5);
    // The names are Python's, so a helper cannot take them.
    rejects("def map(f, xs):\n    return xs\n\n@component\ndef E():\n    return p(\"x\")\n", "cannot be named `map`: that name is a Python builtin", 1);
}

// --- Tuples ------------------------------------------------------------------

#[test]
fn tuples_are_marked_arrays() {
    let source = "def bounds(xs):\n    return min(xs), max(xs)\n\ndef f(point: tuple, n):\n    low, high = bounds([1])\n    moved = point + (1,)\n    return [moved, tuple(), n < 0, point < moved]\n\n@component\ndef E():\n    return p(str(f((1, 2), 3)))\n";
    let js = compile(source).expect("compiles");
    assert!(js.contains("return __rt.tuple([__rt.pyMin(xs), __rt.pyMax(xs)]);"), "{js}");
    assert!(js.contains("[low, high] = __rt.pyUnpack(bounds([1]), 2);"), "{js}");
    // A tuple joins only tuples, and stays one.
    assert!(js.contains("moved = __rt.pyAdd(point, __rt.tuple([1]));"), "{js}");
    assert!(js.contains("__rt.tuple([])"), "{js}");
    // `<` is JavaScript's with a number on one side, Python's otherwise.
    assert!(js.contains("(n < 0)"), "{js}");
    assert!(js.contains("__rt.pyLt(point, moved)"), "{js}");
}

#[test]
fn tuple_errors() {
    let with = |body: &str| format!("def f(xs: list):\n    return {body}\n\n@component\ndef E():\n    return p(str(f([1])))\n");
    rejects(&with("(1, 2) + [3]"), "can only concatenate a list to a list, and a tuple to a tuple", 2);
    // A tuple is not a list this function made: it cannot change.
    rejects("def f():\n    t = (1, 2)\n    t[0] = 5\n    return t\n\n@component\ndef E():\n    return p(str(f()))\n", "which this function did not make", 3);
}

// --- Sets --------------------------------------------------------------------

#[test]
fn sets_compile_to_the_runtimes_set() {
    let source = "def f(xs):\n    seen = set()\n    seen.add(1)\n    tags = {x for x in xs}\n    return [seen | tags, seen - tags, {1, 2}, {}, tags < seen]\n\n@component\ndef E():\n    return p(str(f([1])))\n";
    let js = compile(source).expect("compiles");
    // `set()` is a new set each call, which a helper may change.
    assert!(js.contains("seen = __rt.set([]);"), "{js}");
    assert!(js.contains("__rt.pySetAdd(seen, 1);"), "{js}");
    assert!(js.contains("tags = __rt.set(__rt.list(xs));"), "{js}");
    assert!(js.contains("__rt.pyBitOr(seen, tags)"), "{js}");
    assert!(js.contains("__rt.pySub(seen, tags)"), "{js}");
    assert!(js.contains("__rt.set([1, 2])"), "{js}");
    // `{}` is still a dict.
    assert!(js.contains("({})"), "{js}");
    assert!(js.contains("__rt.pyLt(tags, seen)"), "{js}");
}

/// `|`, `&` and `^` of values the compiler can't tell could be sets or dicts,
/// and an empty one of those is false in Python and true in JavaScript.
#[test]
fn what_an_operator_on_sets_or_dicts_gives_is_not_taken_for_a_number() {
    for op in ["|", "&", "^"] {
        let js = compile(&format!(
            "def f(a, b):\n    return \"some\" if a {op} b else \"none\"\n\n@component\ndef E():\n    return p(f({{1}}, {{2}}))\n"
        ))
        .expect("compiles");
        assert!(js.contains("__rt.truthy(__rt.pyBit"), "{js}");
    }
    // A number on either side, and it's a number: tested as it is.
    let js = compile("def f(n: int):\n    return \"odd\" if n & 1 else \"even\"\n\n@component\ndef E():\n    return p(f(3))\n")
        .expect("compiles");
    assert!(js.contains("__rt.pyBitAnd(n, 1) ?"), "{js}");
}

#[test]
fn two_dicts_join() {
    let js = compile(
        "BASE = {\"padding\": 4}\n\ndef f(more):\n    mine = {\"a\": 1} | more\n    mine[\"b\"] = 2\n    return mine\n\n@component\ndef E():\n    return div(p(str(f({}))), p(\"x\", style=BASE | {\"margin\": 8}))\n",
    )
    .expect("compiles");
    // A new dict, which a helper may change.
    assert!(js.contains("mine = __rt.pyBitOr(({\"a\": 1}), more);"), "{js}");
    assert!(js.contains("__rt.styleText(__rt.pyBitOr(BASE, ({\"margin\": 8})))"), "{js}");
    // Of two values that aren't dicts made here, nothing says it is new.
    rejects(
        "def f(a, b):\n    mine = a | b\n    mine[\"c\"] = 1\n    return mine\n\n@component\ndef E():\n    return p(str(f({}, {})))\n",
        "which this function did not make",
        3,
    );
}

#[test]
fn set_errors() {
    let with = |body: &str| format!("def f(tags):\n    {body}\n\n@component\ndef E():\n    return p(str(f([1])))\n");
    rejects(&with("return {1} + {2}"), "sets join with `|`", 2);
    rejects(&with("tags.add(1)"), "Change a copy: `mine = set(tags)`", 2);
    rejects("def f():\n    s = set()\n    s.append(1)\n    return s\n\n@component\ndef E():\n    return p(str(f()))\n", "a set this function made can do here (it can: add, discard, remove, update, clear)", 3);
}

// --- Dataclasses -------------------------------------------------------------

const TODO: &str = "from dataclasses import dataclass, field, replace, asdict\n\n@dataclass\nclass Todo:\n    id: int\n    text: str\n    done: bool = False\n    tags: list = field(default_factory=list)\n\n";

#[test]
fn dataclasses_are_records() {
    let source = format!("{TODO}@component\ndef E():\n    todos, set_todos = state([Todo(1, \"milk\")])\n    return ul([li(t.text, on_click=lambda: set_todos([replace(t, done=True)])) for t in todos], data_info=str(asdict(Todo(**{{\"id\": 2, \"text\": \"x\"}}))))\n");
    let js = compile(&source).expect("compiles");
    // The class knows its fields, and makes each instance its own `tags` list.
    assert!(js.contains("export const Todo = __rt.record(\"Todo\", [\"id\", \"text\", \"done\", \"tags\"], () => ({\"done\": false, \"tags\": []}));"), "{js}");
    // Positional arguments become named fields, checked when it compiles.
    assert!(js.contains("__rt.make(Todo, ({\"id\": 1, \"text\": \"milk\"}))"), "{js}");
    assert!(js.contains("__rt.pyAttr(t.get(), \"text\")"), "{js}");
    assert!(js.contains("__rt.pyDataclassReplace(t.get(), ({\"done\": true}))"), "{js}");
    // `**row` is checked when it runs.
    assert!(js.contains("__rt.pyAsdict(__rt.make(Todo, ({...({\"id\": 2, \"text\": \"x\"})})))"), "{js}");
}

#[test]
fn dataclass_errors() {
    let call = |args: &str| format!("{TODO}@component\ndef E():\n    return p(str(Todo({args})))\n");
    rejects(&call("1"), "`Todo()` is missing its argument `text`", 12);
    rejects(&call("1, \"x\", colour=\"red\""), "`Todo()` has no parameter `colour`", 12);
    let class = |body: &str| format!("from dataclasses import dataclass\n\n@dataclass\nclass T:\n{body}\n\n@component\ndef E():\n    return p(\"x\")\n");
    rejects(&class("    tags: list = []"), "has a mutable default: use `field(default_factory=list)`", 5);
    rejects(&class("    a: int = 1\n    b: int"), "field `b` without a default follows one with a default", 6);
    rejects(&class("    a: int\n    def __init__(self):\n        self.a = 1"), "makes its own `__init__`", 4);
    rejects("class Plain(Unknown):\n    a: int\n\n@component\ndef E():\n    return p(\"x\")\n", "inherits from `Unknown`, which spidder does not know", 1);
    rejects("from dataclasses import dataclass\n\n@dataclass(eq=False)\nclass T:\n    a: int\n\n@component\ndef E():\n    return p(\"x\")\n", "takes `frozen=True` or `order=True`", 3);
    rejects(&format!("{TODO}def f(t):\n    t.done = True\n    return t\n\n@component\ndef E():\n    return p(str(f(1)))\n"), "`t.done = ...` changes `t`, an object this function did not make", 11);
}

// --- Computed values (Phase 9) ----------------------------------------------

#[test]
fn assignments_in_a_component_are_computed_values() {
    let source = r#"
@component
def Cart(rate: float = 0.2):
    items, set_items = state([1, 2])
    total = sum(items)
    taxed: float = total * (1 + rate)
    return div(p(f"{taxed:.2f}"), button("x", on_click=lambda: set_items([total])))
"#;
    let js = compile(source).expect("compiles");
    // In source order, each reading the values above it.
    assert!(js.contains("  const total = __rt.computed(() => __rt.pySum(items.get()));"), "{js}");
    assert!(js.contains("  const taxed = __rt.computed(() => __rt.pyMul(total.get(), (1 + rate())));"), "{js}");
    assert!(js.find("const total").unwrap() < js.find("const taxed").unwrap(), "{js}");
    // Shown like state, and read by a handler like state.
    assert!(js.contains("__rt.pyFormat(taxed.get(), \".2f\", false)"), "{js}");
    assert!(js.contains("set_items([total.get()])"), "{js}");
}

#[test]
fn a_state_changed_with_op_equals_in_a_handler_says_to_call_its_setter() {
    let handler = |lines: &str| {
        format!(
            "@component\ndef C():\n    step, set_step = state(0)\n    users, loading, error = fetch(\"/api/users\")\n    def go():\n{lines}\n    return button(f\"{{step}}\", on_click=go)\n"
        )
    };
    rejects(
        &handler("        step += 1\n        set_step(step)"),
        "`step += 1` makes `step` a new local name of this function, which Python can't read before it is set, \
         so it would fail with UnboundLocalError when it runs. `step` is state: to change it, call its setter, \
         `set_step(step + 1)`",
        6,
    );
    rejects(&handler("        step = step * 2\n        set_step(step)"), "`step = ...` makes `step` a new local name", 6);
    rejects(&handler("        users += [1]"), "`users` is set by its request: give this local a name of its own", 6);
    // A local of its own, or one of the state's name set before it is read, is fine.
    compile(&handler("        n = 0\n        n += 1\n        set_step(step + n)")).expect("a plain local");
    compile(&handler("        step = 5\n        step += 1\n        set_step(step)")).expect("set before it is read");
    compile(&handler("        total = 0\n        for step in range(3):\n            total += step\n        set_step(total)"))
        .expect("a loop's variable");
    // Shared state, whose setter is a name of its own.
    let shared = "cart, set_cart = state([])\n\n@component\ndef C():\n    def add():\n        cart += [1]\n    return button(\"Add\", on_click=add)\n";
    rejects(shared, "`cart` is shared state: to change it, call its setter, `set_cart(cart + ...)`", 6);
}

#[test]
fn preview_of_the_whole_list_says_to_take_one_file() {
    let photo = |src: &str| {
        format!(
            "@component\ndef Photo():\n    files, set_files = state([])\n    return div(\n        input(type=\"file\", on_change=set_files),\n        img(src={src}, alt=\"Preview\") if files else None,\n    )\n"
        )
    };
    rejects(
        &photo("preview(files)"),
        "`preview()` takes one picked file, and `files` is a list, as a file input's `on_change` gives: \
         `preview(files[0])`, or one each, `[img(src=preview(f)) for f in files]`",
        6,
    );
    // One file, from the list or from a loop over it, is what it takes.
    compile(&photo("preview(files[0])")).expect("one file");
    let each = "@component\ndef Photo():\n    files, set_files = state([])\n    return div(input(type=\"file\", multiple=True, on_change=set_files), div([img(src=preview(f), alt=f.name) for f in files]))\n";
    compile(each).expect("one each");
}

#[test]
fn computed_values_have_kinds() {
    // A computed list is a list: its truthiness and `==` follow Python.
    let source = "@component\ndef C():\n    xs, set_xs = state([1])\n    evens = [x for x in xs if x % 2 == 0]\n    return p(\"some\" if evens else \"none\")\n";
    let js = compile(source).expect("compiles");
    assert!(js.contains("__rt.truthy(evens.get())"), "{js}");
}

#[test]
fn computed_value_errors() {
    let body = |line: &str| format!("@component\ndef C(label: str):\n    n, set_n = state(1)\n    {line}\n    return p(\"x\")\n");
    rejects(&body("label = label.strip()"), "`label` is a prop, and a prop keeps its name", 4);
    rejects(&body("n = n + 1"), "`n` is state, and the body works out values from it: change it in a handler, with `set_n(...)`", 4);
    rejects(&body("n += 1"), "`n` is state", 4);
    rejects(&body("set_n = 1"), "`set_n` is already defined in this component", 4);
    rejects(&body("a = b = n"), "a computed value is assigned to one name", 4);
    // As in Python, only names defined above can be used.
    rejects(&body("double = later * 2\n    later = n"), "`later` is not defined", 4);
}

#[test]
fn setters_can_be_passed_as_callbacks() {
    let source = r#"
from typing import Callable

@component
def Picker(on_pick: Callable[[str], None]):
    return button("L", on_click=lambda: on_pick("L"))

@component
def App():
    size, set_size = state("M")
    user, set_user = state(None)
    save, saving, error = post("/api/x", then=set_user)
    return div(input(value=size, on_input=set_size), Picker(on_pick=set_size))
"#;
    let js = compile(source).expect("compiles");
    // `on_input=set_size` is `lambda v: set_size(v)`.
    assert!(js.contains("set_size(__rt.value(__e))"), "{js}");
    assert!(js.contains("Picker({ on_pick: set_size })"), "{js}");
    assert!(js.contains("__rt.send(\"POST\", () => \"/api/x\", saving, error, null, set_user, null)"), "{js}");

    // A click gives no value, so a setter there would set nothing.
    let click = "@component\ndef C():\n    open, set_open = state(False)\n    return button(\"x\", on_click=set_open)\n";
    rejects(click, "`set_open` needs the new value, and `on_click` gives none: write `on_click=lambda: set_open(...)`", 4);
    // A callback prop declared to take two values cannot take a setter.
    let two = "from typing import Callable\n\n@component\ndef P(on_pair: Callable[[str, str], None]):\n    return p(\"x\")\n\n@component\ndef C():\n    v, set_v = state(\"\")\n    return P(on_pair=set_v)\n";
    rejects(two, "on_pair", 10);
}

#[test]
fn svg_elements_are_made_in_the_svg_namespace() {
    let source = r#"
@component
def Check():
    return svg(view_box="0 0 24 24", stroke_width="2", className="size-4", children=[path(d="M5 12h14")])
"#;
    let js = compile(source).expect("compiles");
    assert!(js.contains(r#"document.createElementNS("http://www.w3.org/2000/svg", "svg")"#), "{js}");
    assert!(js.contains(r#"document.createElementNS("http://www.w3.org/2000/svg", "path")"#), "{js}");
    // `className` is read-only on an SVG element.
    assert!(js.contains(r#".setAttribute("class", "size-4")"#), "{js}");
    assert!(!js.contains(".className = \"size-4\""), "{js}");
    // `view_box` is SVG's one camel-case attribute; the rest use dashes.
    assert!(js.contains("\"viewBox\""), "{js}");
    assert!(js.contains("\"stroke-width\""), "{js}");
}

#[test]
fn a_modal_dialog_is_shown_with_show_modal() {
    let source = r#"
@component
def D():
    open, set_open = state(True)
    return dialog(modal=True, on_close=lambda: set_open(False), children=[input(autofocus=True)]) if open else None
"#;
    let js = compile(source).expect("compiles");
    assert!(js.contains("__rt.modal("), "{js}");
    assert!(!js.contains("\"modal\""), "`modal` is not written as an attribute:\n{js}");
    assert!(js.contains("__rt.focusSoon("), "an element that appears later is focused:\n{js}");

    let body = |call: &str| format!("@component\ndef D():\n    return {call}\n");
    rejects(&body("div(modal=True)"), "`modal=True` only works on `dialog(...)`", 3);
    rejects(&body("dialog(modal=False)"), "and only as the literal `True`", 3);
}

#[test]
fn a_literal_javascript_address_is_refused() {
    let body = |call: &str| format!("@component\ndef L():\n    return {call}\n");
    for address in ["javascript:alert(1)", "JavaScript:void(0)", "  javascript:x", "java\\tscript:x"] {
        rejects(&body(&format!("a(\"x\", href=\"{address}\")")), "a `javascript:` address runs code", 3);
    }
    rejects(&body("img(src=\"javascript:x\")"), "use `on_click=`", 3);
    // An address that only mentions javascript is an ordinary one.
    compile(&body("a(\"x\", href=\"/docs/javascript:intro\")")).expect("compiles");
    compile(&body("a(\"x\", href=\"https://example.com/javascript\")")).expect("compiles");
    // One worked out while the app runs goes through the runtime, which leaves it off.
    let source = "@component\ndef L():\n    to, set_to = state(\"\")\n    return a(\"x\", href=to)\n";
    assert!(compile(source).expect("compiles").contains("__rt.appUrl(to.get())"));
}

#[test]
fn keydown_on_a_custom_widget_keeps_the_page_still() {
    let source = r#"
@component
def W():
    k, set_k = state("")
    return div(
        div(tabindex="0", on_keydown=lambda key: set_k(key)),
        input(on_keydown=lambda key: set_k(key)),
    )
"#;
    let js = compile(source).expect("compiles");
    // Only the div's handler stops arrow keys scrolling; the input keeps its
    // own keys (moving the caret).
    assert_eq!(js.matches("__rt.widgetKeys(__e)").count(), 1, "{js}");
}

#[test]
fn sorted_takes_a_key_and_reverse() {
    let source = r#"
@component
def T():
    rows, set_rows = state([{"n": "b"}, {"n": "a"}])
    desc, set_desc = state(False)
    shown = sorted(rows, key=lambda row: row["n"], reverse=desc)
    return p(str(len(shown)))
"#;
    let js = compile(source).expect("compiles");
    assert!(js.contains("__rt.sorted("), "{js}");
    assert!(js.contains("((row) => "), "the key is a JavaScript function:\n{js}");

    let body = |expr: &str| {
        format!("@component\ndef T():\n    rows, set_rows = state([])\n    return p(str(len({expr})))\n")
    };
    rejects(&body("sorted(rows, key=5)"), "`sorted()` takes a list, and optionally `key=lambda x: ...` and `reverse=`: this one has a `key=` that is not a lambda, a builtin such as `len`", 4);
    rejects(&body("sorted(rows, key=lambda a, b: a)"), "this one has a `key=` lambda that does not take one argument", 4);
    rejects(&body("sorted(rows, cmp=1)"), "this one has an argument other than `key=` and `reverse=`", 4);
}

#[test]
fn an_optional_callback_can_be_tested() {
    let source = r#"
from typing import Callable, Optional

@component
def Retry(on_retry: Optional[Callable[[], None]] = None):
    return div(button("Retry", on_click=on_retry) if on_retry else None)
"#;
    let js = compile(source).expect("compiles");
    assert!(js.contains("__rt.truthy(on_retry)"), "{js}");
    // Anywhere else it is still not a value.
    let shown = "from typing import Callable\n\n@component\ndef R(on_retry: Callable[[], None]):\n    return p(on_retry)\n";
    rejects(shown, "`on_retry` is a callback", 5);
}

#[test]
fn an_optional_callback_can_be_tested_in_a_handler() {
    let card = |test: &str| {
        format!(
            "from typing import Callable, Optional\n\n@component\ndef Card(on_open: Optional[Callable[[], None]] = None):\n    seen, set_seen = state(0)\n    def open_it():\n        set_seen(seen + 1)\n        if {test}:\n            on_open()\n    return button(f\"Open {{seen}}\", on_click=open_it)\n"
        )
    };
    let js = compile(&card("on_open")).expect("if on_open");
    assert!(js.contains("if (__rt.truthy(on_open))"), "{js}");
    let js = compile(&card("on_open is not None")).expect("is not None");
    assert!(js.contains("if (__rt.truthy(on_open))"), "{js}");
    let js = compile(&card("not on_open")).expect("not");
    assert!(js.contains("if ((!__rt.truthy(on_open)))"), "{js}");
    let js = compile(&card("on_open is None")).expect("is None");
    assert!(js.contains("if ((!__rt.truthy(on_open)))"), "{js}");
    let js = compile(&card("on_open and seen > 0")).expect("and");
    assert!(js.contains("__rt.truthy(on_open)"), "{js}");
    // `is None` in the view, as `if on_open` already was.
    let view = "from typing import Callable, Optional\n\n@component\ndef R(on_retry: Optional[Callable[[], None]] = None):\n    return div(None if on_retry is None else button(\"Retry\", on_click=on_retry))\n";
    compile(view).expect("is None in the view");
    // A callback read as a value says it can be tested.
    rejects(&card("on_open == 1"), "or tested for being passed: `if on_open:`, `on_open is None`", 8);
}

#[test]
fn an_empty_list_branch_renders_nothing() {
    // `[]` is no children, as `None` is nothing: never the text "[]".
    let source = r#"
@component
def Todos():
    todos, set_todos = state([])
    on, set_on = state(False)
    return div(
        ul([li(t, key=t) for t in todos] if todos else []),
        ul([] if on else [li(t, key=t) for t in todos]),
        p("Saved") if on else [],
        p(f"{len(todos)} todos" if todos else []),
    )
"#;
    let js = compile(source).expect("should compile");
    assert!(!js.contains("str([])"), "{js}");
}

#[test]
fn a_ranges_value_is_written_after_its_bounds() {
    let source = r#"
from spidder import component, state, input, div

@component
def App():
    level, set_level = state(250)
    return div(
        input(type="range", value=level, min=100, max=500, step=50, on_input=set_level),
        input(value=level, className="plain"),
    )
"#;
    let js = compile(source).expect("should compile");
    let at = |text: &str| js.find(text).unwrap_or_else(|| panic!("{text} in {js}"));
    // Written first, `value` would be clamped to the default 0..100.
    let value = at(r#"__rt.attr(__el2, "value", level.get())"#);
    assert!(at(r#"__el2.setAttribute("step", "50")"#) < value, "{js}");
    // Nothing moves where there are no bounds.
    assert!(js.contains("__el3.className = \"plain\";\n  __rt.effect(() => __rt.attr(__el3, \"value\", level.get()));\n  __el1.appendChild(__el3);"), "{js}");
}

#[test]
fn a_state_changed_in_place_in_a_def_handler_says_to_call_its_setter() {
    let handler = |lines: &str| {
        format!(
            "@component\ndef C():\n    lines, set_lines = state([1, 2])\n    tags, set_tags = state(set())\n    def add():\n{lines}\n    return button(f\"{{len(lines)}}\", on_click=add)\n"
        )
    };
    // The words a lambda gets, with the setter to call.
    rejects(
        &handler("        lines.append(3)\n        set_lines(lines)"),
        "`lines.append(...)` changes the value in place, so the UI never hears about it. \
         Build a new value and pass it to the setter instead: `set_lines(lines + [item])`",
        6,
    );
    rejects(&handler("        tags.add(\"x\")"), "`set_tags(tags | {item})`", 6);
    // A copy of its own may change.
    compile(&handler("        mine = list(lines)\n        mine.append(3)\n        set_lines(mine)")).expect("a copy");
    // Shared state, whose setter is a name of its own.
    let shared = "cart, set_cart = state([])\n\n@component\ndef C():\n    def add():\n        cart.append(1)\n    return button(\"Add\", on_click=add)\n";
    rejects(shared, "Build a new value and pass it to the setter instead: `set_cart(cart + [item])`", 6);
    // A helper outside the component still says the value is the caller's.
    let helper = "def add(lines):\n    lines.append(3)\n    return lines\n\n@component\ndef C():\n    lines, set_lines = state([1])\n    return button(\"x\", on_click=lambda: set_lines(add(lines)))\n";
    rejects(helper, "`lines.append()` changes `lines`, which this function did not make", 2);
}

#[test]
fn a_state_changed_by_item_in_a_def_handler_says_to_call_its_setter() {
    let handler = |lines: &str| {
        format!(
            "import random\n\n\n@component\ndef C():\n    draft, set_draft = state({{\"name\": \"\"}})\n    rows, set_rows = state([1, 2])\n    def change(key: str, value):\n{lines}\n    return button(draft[\"name\"], on_click=lambda: change(\"name\", \"x\"))\n"
        )
    };
    let says = |what: &str, target: &str, hint: &str| {
        format!(
            "`{what}` changes `{target}` in place, so the UI never hears about it. \
             Build a new value and pass it to the setter instead: `{hint}`"
        )
    };
    rejects(&handler("        draft[key] = value\n        set_draft(draft)"), &says("draft[...] = ...", "draft", "set_draft({**draft, key: value})"), 9);
    rejects(&handler("        draft[key] += value"), &says("draft[...] += ...", "draft", "set_draft({**draft, key: draft[key] + value})"), 9);
    rejects(&handler("        del draft[key]"), &says("del draft[...]", "draft", "set_draft({k: v for k, v in draft.items() if k != key})"), 9);
    rejects(&handler("        rows[0] = 5"), &says("rows[...] = ...", "rows", "set_rows(rows[:i] + [value] + rows[i + 1:])"), 9);
    rejects(&handler("        rows[0] += 5"), &says("rows[...] += ...", "rows", "set_rows(rows[:i] + [rows[i] + value] + rows[i + 1:])"), 9);
    rejects(&handler("        del rows[0]"), &says("del rows[...]", "rows", "set_rows(rows[:i] + rows[i + 1:])"), 9);
    rejects(&handler("        random.shuffle(rows)"), &says("shuffle(rows)", "rows", "set_rows(random.sample(rows, len(rows)))"), 9);
    // What each says to write compiles.
    for fix in [
        "set_draft({**draft, key: value})",
        "set_draft({**draft, key: draft[key] + value})",
        "set_draft({k: v for k, v in draft.items() if k != key})",
        "set_rows(rows[:0] + [5] + rows[0 + 1:])",
        "set_rows(rows[:0] + [rows[0] + 5] + rows[0 + 1:])",
        "set_rows(rows[:0] + rows[0 + 1:])",
        "set_rows(random.sample(rows, len(rows)))",
    ] {
        compile(&handler(&format!("        {fix}"))).unwrap_or_else(|err| panic!("{fix}: {err:?}"));
    }
}

#[test]
fn theme_is_read_as_it_changes_and_set_theme_is_a_handler_call() {
    let js = compile(
        r#"
from spidder import component, div, p, button, theme, set_theme

@component
def App():
    def follow_device():
        set_theme("auto")

    return div(
        p(f"Showing {theme()}"),
        button("Dark", on_click=lambda: set_theme("dark")),
        button("Device", on_click=follow_device),
    )
"#,
    )
    .expect("should compile");
    // The text follows theme(), so it gets the one effect: the buttons' do not change.
    assert_eq!(js.matches("effect(() =>").count(), 1, "{js}");
    assert!(js.contains("__rt.str(__rt.theme())"), "{js}");
    assert!(js.contains(r#"__rt.setTheme("dark")"#), "{js}");
    assert!(js.contains(r#"__rt.setTheme("auto")"#), "{js}");
}

#[test]
fn a_helper_that_reads_theme_follows_it() {
    // #297: a helper at the top of the file that reads theme(), itself or
    // through another, is shown in an effect, as theme() itself is.
    let js = compile(
        r#"
from spidder import component, div, p, button, theme, set_theme

NAMES = {"light": "Day", "dark": "Night"}

def caption() -> str:
    return "mode " + shown()

def shown() -> str:
    return NAMES[theme()]

def other() -> str:
    return "light" if theme() == "dark" else "dark"

def plain(word: str) -> str:
    return word.upper()

@component
def App():
    return div(
        button("Flip", on_click=lambda: set_theme(other())),
        p(f"a={shown()}"),
        p(caption()),
        p(plain("still")),
    )
"#,
    )
    .expect("should compile");
    assert!(js.contains(r#"effect(() => { __txt"#) && js.contains(r#"("a=" + __rt.str(shown()))"#), "{js}");
    assert!(js.contains("__rt.effect(() => { __txt") && js.contains("__rt.str(caption())"), "{js}");
    // Two effects: a helper that does not read theme() is shown once.
    assert_eq!(js.matches("effect(() =>").count(), 2, "{js}");
    assert!(js.contains("__rt.setTheme(other())"), "{js}");

    // A helper that reads theme_choice() follows it too.
    let js = compile(
        r#"
from spidder import component, p, theme_choice

def picked() -> str:
    return "Device" if theme_choice() == "auto" else "Yours"

@component
def App():
    return p(picked())
"#,
    )
    .expect("should compile");
    assert!(js.contains("__rt.effect(() => { __txt") && js.contains("__rt.str(picked())"), "{js}");
}

#[test]
fn an_apps_own_theme_comes_before_spidders() {
    // As examples/gallery.py has had since before spidder had theme().
    let js = compile(
        r#"
from spidder import component, div, p, button, state

@component
def App():
    theme, set_theme = state("System")
    return div(p(theme), button("Dark", on_click=lambda: set_theme("Dark")))
"#,
    )
    .expect("should compile");
    assert!(!js.contains("__rt.setTheme") && !js.contains("__rt.theme("), "{js}");

    let js = compile(
        r#"
from spidder import component, div, p

def theme() -> str:
    return "mine"

@component
def App():
    return div(p(theme()))
"#,
    )
    .expect("should compile");
    assert!(!js.contains("__rt.theme("), "{js}");
}

#[test]
fn set_theme_is_given_a_theme() {
    let source = "from spidder import set_theme\n\n@component\ndef App():\n    return button(\"x\", on_click=lambda: set_theme(\"blue\"))\n";
    let err = compile(source).expect_err("should reject");
    assert!(
        err.to_string().contains(r#"`set_theme()` takes "light", "dark" or "auto" (follow the device), not "blue""#),
        "{err}"
    );
    let source = "from spidder import theme\n\n@component\ndef App():\n    return p(theme(\"dark\"))\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("`theme()` takes 0 argument(s), found 1"), "{err}");
}

#[test]
fn theme_choice_is_read_where_it_updates() {
    // #292: what the visitor chose, "auto" too, follows the choice as theme() does.
    let js = compile(
        r#"
from spidder import component, div, p, button, theme_choice, set_theme

@component
def App():
    return div(
        p(f"Chose {theme_choice()}"),
        button("Device", on_click=lambda: set_theme("auto")),
    )
"#,
    )
    .expect("should compile");
    assert_eq!(js.matches("effect(() =>").count(), 1, "{js}");
    assert!(js.contains("__rt.str(__rt.themeChoice())"), "{js}");
    let err = compile("from spidder import theme_choice\n\n@component\ndef App():\n    return p(theme_choice(1))\n")
        .expect_err("takes nothing");
    assert!(err.to_string().contains("`theme_choice()` takes 0 argument(s), found 1"), "{err}");
}

#[test]
fn theme_at_the_top_of_a_file_is_refused() {
    // Worked out once, as the page loads, it would never follow the theme.
    let top = |line: &str| {
        format!("from spidder import component, p, theme\n\n{line}\n\n@component\ndef App():\n    return p(\"x\")\n")
    };
    rejects(&top("DARK = theme() == \"dark\""), "`DARK` is worked out once, as the page loads", 3);
    rejects(&top("LABELS = [theme(), \"x\"]"), "Read `theme()` in the component", 3);
    let choice = |line: &str| {
        format!("from spidder import component, p, theme_choice\n\n{line}\n\n@component\ndef App():\n    return p(\"x\")\n")
    };
    rejects(
        &choice("PICKED = theme_choice()"),
        "`PICKED` is worked out once, as the page loads, so it would not follow `theme_choice()` when the visitor chooses. Read `theme_choice()` in the component: `picked = theme_choice()` in its body updates",
        3,
    );
    // In the component it updates, so it is fine there.
    compile(
        "from spidder import component, p, theme\n\n@component\ndef App():\n    dark = theme() == \"dark\"\n    return p(\"Night\" if dark else \"Day\")\n",
    )
    .expect("read in the component");
    // An app's own `theme` is its own.
    compile(
        "from spidder import component, p\n\ndef theme() -> str:\n    return \"mine\"\n\nMINE = theme()\n\n@component\ndef App():\n    return p(MINE)\n",
    )
    .expect("an app's own theme");
}

#[test]
fn a_package_in_a_component_says_it_runs_on_the_server() {
    let app = |import: &str, body: &str| {
        format!("{import}\nfrom spidder import button, component, div, p, state\n\n@component\ndef App():\n    {body}\n")
    };
    let pandas = "`pandas` can't run here, since this file is compiled for the browser: use it on your server, and get the data here with `fetch()`";
    rejects(&app("import pandas as pd", "return div(len(pd.read_csv(\"a.csv\")))"), pandas, 6);
    // The method of the last call isn't what is wrong.
    rejects(&app("import pandas as pd", "return div(pd.read_csv(\"a.csv\").head().upper())"), pandas, 6);
    // Methods that text and dates have too.
    rejects(&app("import os", "return div(os.path.join(\"a\", \"b\"))"), "`os` can't run here", 6);
    rejects(&app("import pandas as pd", "return div(pd.replace(\"a\"))"), pandas, 6);
    // Values, by attribute, by key and whole.
    rejects(&app("import numpy as np", "return div(f\"{np.pi}\")"), "`numpy` can't run here", 6);
    rejects(&app("import os", "return div(os.environ[\"KEY\"])"), "`os` can't run here", 6);
    rejects(&app("import numpy", "return div(len(numpy))"), "`numpy` can't run here", 6);
    // In state, on a line of its own, in a lambda and in a handler.
    rejects(&app("import pandas as pd", "rows, set_rows = state(pd.DataFrame())\n    return div(\"a\")"), pandas, 6);
    rejects(&app("import matplotlib.pyplot as plt", "plt.show()\n    return div(\"a\")"), "`matplotlib.pyplot` can't run here", 6);
    rejects(&app("import requests", "return button(\"Save\", on_click=lambda: requests.post(\"/a\"))"), "`requests` can't run here", 6);
    rejects(
        &app("import requests", "def save():\n        requests.post(\"/a\")\n    return button(\"Save\", on_click=save)"),
        "`requests` can't run here",
        7,
    );
    // Above the components, and in a helper.
    rejects(&app("import pandas as pd\n\nDATA = pd.read_csv(\"a.csv\")", "return div(\"a\")"), pandas, 3);
    rejects(&app("import numpy as np\n\ndef total():\n    return np.sum([1])", "return div(total())"), "`numpy` can't run here", 4);
    // By name: a package, or a file that isn't there.
    let from = "If it's a Python package, it can't run in the browser: use it on your server, and get the data here with `fetch()`";
    rejects(&app("from pandas import DataFrame", "return div(len(DataFrame([])))"), from, 6);
    rejects(&app("from pandas import DataFrame", "return div(DataFrame([]))"), from, 6);
    rejects(&app("from pandas import DataFrame", "return div(DataFrame.from_dict({}))"), from, 6);
    // One spidder compiles, beside one of the same package that it doesn't.
    let both = "import urllib.request\nimport urllib.parse";
    compile(&app(both, "return div(urllib.parse.quote(\"a b\"))")).expect("urllib.parse is compiled");
    rejects(&app(both, "return div(urllib.request.urlopen(\"/a\"))"), "`urllib.request` can't run here", 7);
}

#[test]
fn a_package_that_is_not_used_as_a_value_is_left_alone() {
    let app = |top: &str, body: &str| {
        format!("{top}\n\nfrom spidder import button, component, div, p, state\n\n@component\ndef App():\n    {body}\n")
    };
    for (top, body) in [
        ("import pandas as pd\nimport os", "return div(\"a\")"),
        ("import numpy as np\n\ndef size(x: np.ndarray) -> int:\n    return len(x)", "return div(size([1]))"),
        ("from pandas import DataFrame\n\ndef size(x: DataFrame) -> int:\n    return len(x)", "return div(size([1]))"),
        // A name the file gives to something of its own.
        ("import os\n\ndef loud(os):\n    return os.upper()", "return div(loud(\"mac\"))"),
        ("import os", "os = \"mac\"\n    return div(os.upper())"),
        ("import os", "os, set_os = state(\"mac\")\n    return button(os.upper(), on_click=lambda: set_os(\"linux\"))"),
        ("import os", "return div([p(os.upper()) for os in [\"mac\"]])"),
        ("import os", "return div([p(x) for x in sorted([\"mac\"], key=lambda os: os.upper())])"),
        ("import os", "n, set_n = state(\"\")\n    def go():\n        os = \"mac\"\n        set_n(os.upper())\n    return button(n, on_click=go)"),
    ] {
        compile(&app(top, body)).unwrap_or_else(|err| panic!("{top}: {body}: {err}"));
    }
}
