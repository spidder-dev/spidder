//! A component's body beyond `state()` and plain computed values: blocks
//! (`if`, loops, `try`, `match`, unpacking, changes in place), names set
//! again, and functions of its own (`def`, a lambda kept in a name).
//! tests/browser/body.html runs one in a browser.

use spidder_compiler::compile;

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn rejects(source: &str, expected: &str, line: usize) {
    let err = compile(source).expect_err("should reject");
    let report = err.report(source, "app.py");
    assert!(err.to_string().contains(expected), "expected `{expected}`, got:\n{report}");
    assert!(report.contains(&format!("app.py:{line}:")), "expected line {line}:\n{report}");
}

/// A component whose body is `lines` (indented four spaces) after
/// `n, set_n = state(1)` and `items, set_items = state([1, 2])`.
fn body(lines: &str, view: &str) -> String {
    let lines: String = lines.lines().map(|line| format!("    {line}\n")).collect();
    format!(
        "from spidder import component, p, button, state\n\n@component\ndef C():\n    n, set_n = state(1)\n    items, set_items = state([1, 2])\n{lines}    return {view}\n"
    )
}

/// Compact: no spaces, so a test reads the shape, not the indentation.
fn tight(js: &str) -> String {
    js.split_whitespace().collect()
}

#[test]
fn a_body_of_plain_values_compiles_as_before() {
    let js = compiles(&body("double = n * 2", "p(double)"));
    assert!(js.contains("const double = __rt.computed(() => __rt.pyMul(n.get(), 2));"), "{js}");
    assert!(!js.contains("function $block") && !js.contains('$'), "{js}");
}

#[test]
fn a_name_set_again_is_a_new_value_that_reads_the_old_one() {
    let js = tight(&compiles(&body("total = n\ntotal = total * 2\ntotal += 1", "p(total)")));
    assert!(js.contains("consttotal$2=__rt.computed(()=>__rt.pyMul(total.get(),2));"), "{js}");
    assert!(js.contains("consttotal$3=__rt.computed(()=>(total$2.get()+1));"), "{js}");
    assert!(js.contains("__rt.str(total$3.get())"), "{js}");
}

#[test]
fn a_block_is_a_function_its_names_are_worked_out_by() {
    let js = tight(&compiles(&body("shown = items\nif n > 1:\n    shown = []\n    label = \"many\"\nelse:\n    label = \"one\"", "p(f\"{label} {shown}\")")));
    // What comes in is a parameter, read where the block is called.
    assert!(js.contains("const$values1=__rt.computed(()=>$block1(shown.get()));"), "{js}");
    assert!(js.contains("function$block1(shown){letlabel;"), "{js}");
    assert!(js.contains("return[shown,label];"), "{js}");
    assert!(js.contains("constshown$2=__rt.computed(()=>$values1.get().at(0));"), "{js}");
    assert!(js.contains("constlabel=__rt.computed(()=>$values1.get().at(1));"), "{js}");
}

#[test]
fn a_block_starts_from_a_constant_it_changes() {
    let js = tight(&compiles(&body("groups = {}\nfor x in items:\n    groups.setdefault(x % 2, []).append(x)", "p(groups)")));
    // `groups = {}` is read again inside, so the dict is the block's own.
    assert!(js.contains("function$block1(){letgroups,x;groups=({});for(xof"), "{js}");
}

#[test]
fn a_while_loop_and_an_unpacking_are_blocks_too() {
    let js = tight(&compiles(&body("k = 0\nwhile k < n:\n    k += 2\nfirst, *rest = items", "p(f\"{k} {first} {rest}\")")));
    assert!(js.contains("constk$2=__rt.computed(()=>$block1());"), "{js}");
    assert!(js.contains("function$block1(){letk;k=0;while((k<n.get())){k=__rt.pyAdd(k,2);}returnk;}"), "{js}");
    assert!(js.contains("[first,rest]=__rt.pyDestructure(items.get(),[null,\"*\"]);"), "{js}");
}

#[test]
fn a_block_copies_a_value_it_changes() {
    let js = tight(&compiles(&body("rows = list(items)\nrows.append(n)", "p(rows)")));
    assert!(js.contains("constrows$2=__rt.computed(()=>$block1(__rt.list(rows.get())));"), "{js}");
    assert!(js.contains("function$block1(rows){rows.push(n.get());returnrows;}"), "{js}");
}

#[test]
fn functions_of_the_component_are_handlers_and_values() {
    let source = body(
        "label = lambda x: f\"#{x}\"\ndef add(amount=1):\n    if n > 9:\n        return\n    set_n(n + amount)\n    set_items(items + [n])\nreset = lambda: set_n(0)",
        "button(label(n), on_click=add, on_dblclick=reset)",
    );
    let js = tight(&compiles(&source));
    assert!(js.contains("functionlabel(x){return(\"#\"+__rt.str(x));}"), "{js}");
    assert!(js.contains("functionadd(amount=1){if((n.get()>9)){returnnull;}set_n(__rt.pyAdd(n.get(),amount));set_items([...items.get(),n.get()]);returnnull;}"), "{js}");
    assert!(js.contains("functionreset(){set_n(0);returnnull;}"), "{js}");
    // A value read through a function of the component's is live.
    assert!(js.contains("__rt.effect(()=>{"), "{js}");
}

#[test]
fn a_function_given_a_value_event_gets_the_value() {
    let source = "from spidder import component, input, state\n\n@component\ndef C():\n    text, set_text = state(\"\")\n    def typed(value):\n        set_text(value.strip())\n    return input(value=text, on_input=typed)\n";
    let js = compiles(source);
    assert!(js.contains("typed(__rt.value(__e))"), "{js}");
}

#[test]
fn a_function_is_passed_to_a_child_as_its_callback() {
    let source = "from typing import Callable\nfrom spidder import component, button, state\n\n@component\ndef Child(on_pick: Callable[[int], None]):\n    return button(\"x\", on_click=lambda: on_pick(1))\n\n@component\ndef C():\n    n, set_n = state(0)\n    def pick(value):\n        set_n(n + value)\n    return Child(on_pick=pick)\n";
    let js = compiles(source);
    assert!(js.contains("on_pick: pick"), "{js}");
    let wrong = source.replace("def pick(value):", "def pick(a, b):");
    rejects(&wrong, "callback `on_pick` takes 1 argument(s), found 2", 13);
}

#[test]
fn what_a_body_may_not_do() {
    // A block works out values: it never changes state, nor returns the view.
    rejects(&body("if n:\n    set_n(0)\n    x = 1", "p(x)"), "does not change state", 8);
    rejects(&body("if n:\n    return p(\"no\")", "p(n)"), "a component returns its view once", 8);
    rejects(&body("if n:\n    pass", "p(n)"), "this block sets nothing", 7);
    // State changes only through its setter, and a state list is not the body's to change.
    rejects(&body("n += 1", "p(n)"), "`n` is state", 7);
    rejects(&body("for x in [3]:\n    items.append(x)", "p(n)"), "Change a copy: `mine = list(items)`", 8);
    // A name set on some paths only does not exist on the others.
    rejects(&body("if n:\n    label = \"yes\"", "p(label)"), "`label` is set on some paths", 9);
    // A function that changes state runs from a handler, not in a value.
    rejects(&body("def bump():\n    set_n(n + 1)\ntwice = bump()", "p(twice)"), "`bump` changes state", 9);
    rejects(&body("def f(*args):\n    pass", "p(n)"), "`*args`, `**kwargs`", 7);
    rejects(&body("if n:\n    def inner():\n        pass\n    x = 1", "p(x)"), "a function defined inside a block", 8);
}

#[test]
fn an_action_on_a_body_line_says_to_run_it_from_a_handler_or_on_mount() {
    // Line 7 is the first of `lines`.
    for (line, call) in [
        ("focus(heading)", "focus(heading)"),
        ("navigate(\"/login\")", "navigate(\"/login\")"),
        ("set_theme(\"dark\")", "set_theme(\"dark\")"),
        ("navigate(f\"/{n}\", replace=True)", "navigate(..., replace=True)"),
    ] {
        let name = &line[..line.find('(').expect("a call")];
        let source = body(&format!("heading = unique_id(\"h\")\n{line}"), "p(\"x\", id=heading)");
        rejects(
            &source,
            &format!("`{name}()` runs when something happens, so it goes in a handler: `on_click=lambda: {call}`. To run it once the component is on the page, `on_mount(lambda: {call})`"),
            8,
        );
    }
    // What it suggests compiles.
    compiles(&body("heading = unique_id(\"h\")\non_mount(lambda: focus(heading))", "p(\"x\", id=heading)"));
    // An app's own `focus` is its own.
    let own = "from spidder import component, p, state\n\ndef focus(x):\n    return x\n\n@component\ndef C():\n    n, set_n = state(1)\n    focus(n)\n    return p(\"x\")\n";
    let err = compile(own).expect_err("still a dropped value");
    assert!(!err.to_string().contains("runs when something happens"), "{err}");
}

#[test]
fn title_on_a_body_line_points_at_page_title() {
    rejects(&body("title(\"Inbox\")", "p(\"x\")"), "`title()` is SVG's `<title>` element, which goes in an `svg(...)`. To name the browser's tab, write `page_title(\"Inbox\")`", 7);
    rejects(&body("title(f\"{n} unread\")", "p(\"x\")"), "write `page_title(...)`", 7);
    compiles(&body("page_title(\"Inbox\")", "p(\"x\")"));
}

/// How many times the JavaScript declares `name` at the top of a component.
fn declared(js: &str, name: &str) -> usize {
    let starts = [format!("  const {name} ="), format!("  function {name}(")];
    js.lines().filter(|line| starts.iter().any(|start| line.starts_with(start))).count()
}

#[test]
fn a_name_nothing_reads_may_be_given_again() {
    // Each is Python people write, and gave a page that stayed blank.
    for lines in [
        "a, _, _ = fetch(\"/a\")",
        "a, _, e = fetch(\"/a\")\nb, _, f = fetch(\"/b\")",
        "_, _, _, reload = fetch(\"/a\")",
        "send, _, _, _ = post(\"/a\")",
        "save, _, _ = download(\"/a\")",
        "text, _, _ = read_text(None)",
        "a, _ = state(1)\nb, _ = saved_state(\"b\", 2)",
        "_, set_a = state(1)\n_, set_b = state(2)",
        "_, query = location()\na, _ = state(1)",
        "a, _ = state(1)\nb, _ = (3, 4)",
        "b, _ = (3, 4)\na, _ = state(1)",
        "a, _ = state(1)\nt = 0\nfor _ in range(3):\n    t += 1",
        "a, _ = state(1)\ndef go():\n    for _ in range(3):\n        set_n(n + 1)",
        // Any name, not only `_`.
        "a, busy, error = fetch(\"/a\")\nb, busy, error = fetch(\"/b\")",
        "a, __, __ = fetch(\"/a\")",
        // A lambda's `_` and a comprehension's are their own.
        "a, _, _ = fetch(\"/a\")\nb = sorted(items, key=lambda _: _)\nc = [_ for _ in items]",
    ] {
        let source = body(lines, "p(n)").replace("import component", "import download, fetch, location, post, read_text, saved_state, component");
        let js = compiles(&source);
        for name in ["_", "__", "busy", "error"] {
            assert!(declared(&js, name) <= 1, "`{name}` is declared twice for:\n{lines}\n{js}");
        }
    }
}

#[test]
fn a_name_given_once_keeps_it() {
    let source = body("a, _, e = fetch(\"/a\")", "p(f\"{a} {_}\")").replace("import component", "import fetch, component");
    let js = compiles(&source);
    assert!(js.contains("const _ = __rt.signal(true);") && !js.contains("$unread"), "{js}");
    // What a handler or a comprehension calls `_` is another name.
    let js = compiles(&body("a, _ = state(1)\ndef go():\n    for _ in range(3):\n        set_n(n + 1)\nb = [1 for _ in items]", "p(a)"));
    assert!(!js.contains("$unread"), "{js}");
}

#[test]
fn a_name_that_is_read_is_given_to_one_thing() {
    let source = |lines: &str, view: &str| body(lines, view).replace("import component", "import fetch, post, unique_id, component");
    let requests = "a, loading, error = fetch(\"/a\")\nb, loading, error = fetch(\"/b\")";
    rejects(&source(requests, "p(loading)"), "`loading` already names something else in this component", 8);
    rejects(&source(requests, "p(loading)"), "such as `b_loading`", 8);
    // Only `error` is read, so only it is refused.
    rejects(&source(requests, "p(error)"), "such as `b_error`", 8);
    rejects(&source("size, set_n = state(2)", "button(\"x\", on_click=lambda: set_n(1))"), "such as `set_size`", 7);
    for (lines, view, line) in [
        ("a, _, _ = fetch(\"/a\")", "p(_)", 7),
        ("n, set_m = state(2)", "p(n)", 7),
        ("double = n * 2\ndouble, set_double = state(1)", "p(double)", 8),
        ("double = n\ndouble += 1\ndouble, set_double = state(1)", "p(double)", 9),
        ("def go():\n    return 1\ngo, set_go = state(1)", "p(go)", 9),
        ("busy, set_busy = state(1)\nbusy = lambda: 1", "p(busy())", 7),
        ("send, a, b = post(\"/a\")\nsend, c, d = post(\"/b\")", "button(\"x\", on_click=lambda: send({}))", 8),
        ("field = unique_id()\nfield, set_field = state(1)", "p(field)", 8),
        // Nothing reads it, but one of the two is the component's own.
        ("def go():\n    return 1\ngo, set_go = state(1)", "p(n)", 9),
        // Read in a handler.
        ("a, left = state(1)\nb, left = state(2)\ndef go():\n    left(3)", "button(\"x\", on_click=go)", 8),
    ] {
        rejects(&source(lines, view), "already names something else in this component", line);
    }
    // A mistake with a message of its own, read or not.
    rejects(&source("set_n = 2", "p(n)"), "`set_n` is already defined in this component", 7);
}

#[test]
fn a_name_from_a_loop_or_the_file_can_still_be_a_states() {
    // These worked before names were checked.
    for lines in ["t = 0\nfor i in range(3):\n    t += i\ni, set_i = state(5)", "sqrt, set_sqrt = state(1)", "helper, set_helper = state(1)"] {
        let source = body(lines, "p(n)").replace("\n@component", "from math import sqrt\n\ndef helper():\n    return 1\n\n@component");
        compiles(&source);
    }
}
