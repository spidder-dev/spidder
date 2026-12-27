//! Python's expressions beyond the basics: generator expressions, dict
//! comprehensions, comprehensions of several `for` clauses, loop targets
//! taken apart (`for i, (a, b) in ...`), `*` in targets and literals, `:=`,
//! and children joined with `+`. What they compute is checked against
//! CPython in tests/helpers.mjs and tests/browser/python.html; these check
//! what is compiled, and what is refused.

use spidder_compiler::compile;

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

/// A component that shows what `helper` gives, after the helper's lines.
fn helper(body: &str) -> String {
    format!(
        "from spidder import component, p\n\n{body}\n\n@component\ndef App():\n    return p(str(f([1, 2], [3])))\n"
    )
}

#[test]
fn a_generator_expression_is_its_list() {
    let js = compiles(&helper("def f(xs, ys):\n    return sum(x * 2 for x in xs if x > 1)"));
    assert!(js.contains("__rt.pySum(__rt.list(xs).filter((x) => (x > 1)).map((x) => __rt.pyMul(x, 2)))"), "{js}");
    let js = compiles(&helper("def f(xs, ys):\n    return \", \".join(str(x) for x in xs)"));
    assert!(js.contains(".map((x) => __rt.str(x))"), "{js}");
}

#[test]
fn a_generator_kept_in_a_name_is_refused() {
    let err = error(&helper("def f(xs, ys):\n    g = (x for x in xs)\n    return list(g)"));
    assert!(err.contains("a generator expression kept in a name"), "{err}");
    assert!(err.contains("write a list comprehension"), "{err}");
    // A component's computed value too.
    let err = error(
        "from spidder import component, state, p\n\n@component\ndef App():\n    xs, set_xs = state([1])\n    doubled = (x * 2 for x in xs)\n    return p(str(sum(doubled)))\n",
    );
    assert!(err.contains("a generator expression kept in a name"), "{err}");
    // Read at once, it is its list.
    compiles(
        "from spidder import component, state, p\n\n@component\ndef App():\n    xs, set_xs = state([1])\n    total = sum(x * 2 for x in xs)\n    return p(str(total))\n",
    );
}

#[test]
fn a_dict_comprehension_makes_a_dict_it_may_change() {
    let js = compiles(&helper(
        "def f(xs, ys):\n    counts = {str(x): 0 for x in xs}\n    counts[\"1\"] += 1\n    return counts",
    ));
    assert!(js.contains("__rt.pyDictFrom(__rt.list(xs).map((x) => [__rt.str(x), 0]))"), "{js}");
}

#[test]
fn later_for_clauses_run_inside_earlier_ones() {
    let js = compiles(&helper("def f(xs, ys):\n    return [x * y for x in xs if x for y in ys if y > x]"));
    assert!(js.contains(".flatMap((x) => __rt.list(ys).filter((y) =>"), "{js}");
    // Three clauses: each but the last joins its lists.
    let js = compiles(&helper("def f(xs, ys):\n    return [[a, b, c] for a in xs for b in ys for c in range(b)]"));
    assert_eq!(js.matches(".flatMap(").count(), 2, "{js}");
}

#[test]
fn a_list_row_of_several_for_clauses_is_keyed_by_its_names() {
    let js = compiles(
        "from spidder import component, state, ul, li\n\n@component\ndef App():\n    rows, set_rows = state([[1, 2], [3]])\n    return ul([li(f\"{r}{x}\", key=f\"{r}{x}\") for r in range(2) for x in rows[r]])\n",
    );
    assert!(js.contains(".flatMap((r) =>"), "{js}");
    assert!(js.contains("([r, x]) =>"), "{js}");
}

#[test]
fn a_list_row_may_not_bind_a_name_twice() {
    let err = error(
        "from spidder import component, ul, li\n\n@component\ndef App():\n    return ul([li(str(x)) for x in [[1]] for x in x])\n",
    );
    assert!(err.contains("a name two `for` clauses bind"), "{err}");
}

#[test]
fn loop_targets_are_taken_apart_as_python_does() {
    let js = compiles(&helper("def f(xs, ys):\n    return [a + b for i, (a, b) in enumerate(zip(xs, ys))]"));
    assert!(js.contains("__rt.pyDestructureAll(__rt.pyEnumerate(__rt.pyZip(xs, ys)), [null, [null, null]])"), "{js}");
    assert!(js.contains("([i, a, b]) =>"), "{js}");
    let js = compiles(&helper(
        "def f(xs, ys):\n    out = []\n    for i, (a, b) in enumerate(zip(xs, ys)):\n        out.append(a)\n    return out",
    ));
    assert!(js.contains("for ([i, a, b] of __rt.pyDestructureAll("), "{js}");
}

#[test]
fn a_name_given_twice_in_a_target_binds_the_last() {
    let js = compiles(&helper("def f(xs, ys):\n    return [b for _, (_, b) in enumerate(zip(xs, ys))]"));
    assert!(js.contains("([, _, b]) =>"), "{js}");
}

#[test]
fn starred_targets_take_the_rest_as_a_list() {
    let js = compiles(&helper("def f(xs, ys):\n    first, *rest = xs\n    return rest"));
    assert!(js.contains("[first, rest] = __rt.pyDestructure(xs, [null, \"*\"]);"), "{js}");
    let js = compiles(&helper("def f(xs, ys):\n    (a, *b), c = xs\n    return b"));
    assert!(js.contains("__rt.pyDestructure(xs, [[null, \"*\"], null])"), "{js}");
    let err = error(&helper("def f(xs, ys):\n    *a, *b = xs\n    return a"));
    assert!(err.contains("first, *rest = ..."), "{err}");
}

#[test]
fn a_starred_item_spreads_into_a_list_tuple_or_set() {
    let js = compiles(&helper("def f(xs, ys):\n    return [*xs, 0, *[1, 2]]"));
    // A list written out is spread where it stands.
    assert!(js.contains("[...__rt.list(xs), 0, 1, 2]"), "{js}");
    let js = compiles(&helper("def f(xs, ys):\n    return (*xs, 0)"));
    assert!(js.contains("__rt.tuple([...__rt.list(xs), 0])"), "{js}");
    let js = compiles(&helper("def f(xs, ys):\n    return {*xs, *ys}"));
    assert!(js.contains("__rt.set([...__rt.list(xs), ...__rt.list(ys)])"), "{js}");
}

#[test]
fn walrus_sets_a_helper_local() {
    let js = compiles(&helper("def f(xs, ys):\n    if (n := len(xs)) > 1:\n        return n\n    return 0"));
    assert!(js.contains("(n = __rt.len(xs)) > 1"), "{js}");
    assert!(js.contains("let n"), "{js}");
    // A parameter is the helper's own too.
    let js = compiles(&helper("def f(xs, ys):\n    return [(xs := ys), xs]"));
    assert!(js.contains("(xs = ys)"), "{js}");
}

#[test]
fn walrus_outside_a_helper_is_refused() {
    let err = error(
        "from spidder import component, state, p\n\n@component\ndef App():\n    n, set_n = state(1)\n    return p(str((m := n + 1)))\n",
    );
    assert!(err.contains("`:=` here: it sets a name only in a helper function's body"), "{err}");
    // A comprehension's own name is not the helper's.
    let err = error(&helper("def f(xs, ys):\n    return [(x := 1) for x in xs]"));
    assert!(err.contains("`:=` here"), "{err}");
}

#[test]
fn a_self_documenting_f_string_shows_its_code() {
    for (written, js) in [
        // Alone, the value is its `repr()`. With a conversion or a format spec, it is what that says.
        (r#"f"{n=}""#, r#"("n=" + __rt.pyFormat(n.get(), "", true))"#),
        (r#"f"{n=} {n = :>4}""#, r#"("n=" + __rt.pyFormat(n.get(), "", true) + " n = " + __rt.pyFormat(n.get(), ">4", false))"#),
        (r#"f"{said=!s}""#, r#"("said=" + __rt.str(said.get()))"#),
        (r#"f"{said=:}""#, r#"("said=" + __rt.str(said.get()))"#),
        (r#"f"{said=!r:>9}""#, r#"("said=" + __rt.pyFormat(said.get(), ">9", true))"#),
        // The code as it is written: its spaces, brackets, quotes and escapes.
        (r#"f"{ (n) = }""#, r#"(" (n) = " + __rt.pyFormat(n.get(), "", true))"#),
        (r#"f"{'#1\n'=}""#, r##"("'#1\\n'=" + __rt.pyFormat("#1\n", "", true))"##),
        // CPython leaves out a comment, and only that: not a `#` in a string.
        ("f\"\"\"{'#1' # it's one\n=}\"\"\"", r##"("'#1' \n=" + __rt.pyFormat("#1", "", true))"##),
        // Neither of these is one.
        (r#"f"{{n=}} {n==1}""#, r#"("{n=} " + __rt.str((n.get() === 1)))"#),
    ] {
        let out = compiles(&format!(
            "from spidder import component, p, state\n\n@component\ndef App():\n    n, set_n = state(1)\n    said, set_said = state(\"\")\n    return p({written})\n"
        ));
        assert!(out.contains(js), "{written}:\n{out}");
    }
    // In a helper, and of a float, whose `repr()` keeps its `.0`.
    let out = compiles(&helper("def f(xs, ys):\n    return f\"{len(xs) / 2=}\""));
    assert!(out.contains(r#"return ("len(xs) / 2=" + __rt.pyFormat(__rt.pyDiv(__rt.len(xs), 2), "", true, true))"#), "{out}");
}

#[test]
fn children_joined_with_plus_are_children() {
    let joined = compiles(
        "from spidder import component, state, ul, li, h2\n\n@component\ndef App():\n    todos, set_todos = state([\"a\"])\n    return ul([h2(\"Todo\")] + [li(t, key=t) for t in todos] + [li(\"end\")])\n",
    );
    let listed = compiles(
        "from spidder import component, state, ul, li, h2\n\n@component\ndef App():\n    todos, set_todos = state([\"a\"])\n    return ul(children=[h2(\"Todo\"), [li(t, key=t) for t in todos], li(\"end\")])\n",
    );
    assert!(joined.contains("\"Todo\""), "{joined}");
    assert!(joined.contains("\"end\""), "{joined}");
    assert_eq!(joined.matches("__rt.each(").count(), listed.matches("__rt.each(").count(), "{joined}");
    // A name is not known to hold children, so `+` with one is still refused.
    let err = error(
        "from spidder import component, ul, li\n\n@component\ndef App(extra: list = None):\n    return ul(children=[li(\"a\")] + extra)\n",
    );
    assert!(err.contains("non-list children"), "{err}");
}

#[test]
fn a_generator_of_children_is_a_list_row() {
    let bare = compiles(
        "from spidder import component, state, ul, li\n\n@component\ndef App():\n    todos, set_todos = state([\"a\"])\n    return ul(li(t, key=t) for t in todos)\n",
    );
    let bracketed = compiles(
        "from spidder import component, state, ul, li\n\n@component\ndef App():\n    todos, set_todos = state([\"a\"])\n    return ul([li(t, key=t) for t in todos])\n",
    );
    assert!(bare.contains("__rt.each("), "{bare}");
    assert_eq!(bare.matches("__rt.each(").count(), bracketed.matches("__rt.each(").count());
}

/// `line`, if any, in a component with a number, `n`, and some text, `said`, in state.
fn joined(line: &str, view: &str) -> String {
    compiles(&format!(
        "from spidder import button, component, div, p, state\n\n@component\ndef App():\n    n, set_n = state(1)\n    said, set_said = state(\"\")\n    {line}\n    return {view}\n"
    ))
}

#[test]
fn a_plain_string_beside_an_f_string_is_kept() {
    // Before, between and after, in the order they are written.
    for (written, js) in [
        (r#""a " f"{n}""#, r#"("a " + __rt.str(n.get()))"#),
        (r#"f"{n}" " b " f"{said}""#, r#"(__rt.str(n.get()) + " b " + __rt.str(said.get()))"#),
        (r#"f"{n} " "c""#, r#"(__rt.str(n.get()) + " c")"#),
        (r#""a " f"{n}" " b " f"{said}" " c""#, r#"("a " + __rt.str(n.get()) + " b " + __rt.str(said.get()) + " c")"#),
        // Braces are text in a plain string, and an empty one adds nothing.
        (r#""{n} " f"{n}" """#, r#"("{n} " + __rt.str(n.get()))"#),
        (r#""" f"{n}""#, "__rt.str(n.get())"),
    ] {
        for (place, line, view) in [
            ("text", "", format!("p({written})")),
            ("className", "", format!("div(className={written})")),
            ("classes in brackets", "", format!("div[{written}](p(\"x\"))")),
            ("a value of the component", &*format!("note = {written}"), "p(note)".to_string()),
            ("a handler", "", format!("button(\"go\", on_click=lambda: set_said({written}))")),
        ] {
            let out = joined(line, &view);
            assert!(out.contains(js), "{written} in {place}:\n{out}");
        }
    }
    // A helper's `return`, and a constant at the top of the file.
    let out = compiles(&helper("MOST = \"at most \" f\"{3}\" \" kg\"\n\ndef f(xs, ys):\n    return \"<\" f\"{len(xs)}\" \">\""));
    assert!(out.contains(r#"MOST = ("at most " + __rt.str(3) + " kg")"#), "{out}");
    assert!(out.contains(r#"+ ">")"#) && out.contains(r#"return ("\u003c" + "#), "{out}");
}

#[test]
fn a_class_split_between_two_strings_is_whole_in_the_app() {
    // Tailwind reads the compiled app, and finds a class only where it is
    // written whole: not in `"flex gr" + "id "`.
    let js = joined("", r#"div(className="flex gr" f"id {said}" " gap" "-2")"#);
    assert!(js.contains(r#"("flex grid " + __rt.str(said.get()) + " gap-2")"#), "{js}");
}
