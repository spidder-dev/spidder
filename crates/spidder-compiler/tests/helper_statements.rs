//! More statements in helpers: a loop's `else`, `assert`, `match`, `*args`
//! and `**kwargs`, positional-only parameters, generators, functions inside
//! functions with `nonlocal`, `global`, `with suppress(...)`, `try` with
//! `else`, and grouping values into a dict the function filled. What each
//! one compiles to, and the errors for what is still out of reach. What
//! they answer is checked against CPython by tests/helpers.mjs.

use spidder_compiler::compile;

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

/// Compile `source`, expecting an error whose message contains `expected`,
/// reported on `line`.
fn rejects(source: &str, expected: &str, line: usize) {
    let err = compile(source).expect_err("should reject");
    let report = err.report(source, "app.py");
    assert!(err.to_string().contains(expected), "expected `{expected}`, got:\n{report}");
    assert!(report.contains(&format!("app.py:{line}:")), "expected line {line}:\n{report}");
}

/// A helper `f(xs)` whose body is `body` (indented four spaces), above
/// `top`, called by a component.
fn helper(top: &str, body: &str) -> String {
    let body: String = body.lines().map(|line| format!("    {line}\n")).collect();
    format!("from spidder import component, p\n{top}\ndef f(xs):\n{body}\n@component\ndef E():\n    return p(str(f([1])))\n")
}

/// Compact: no spaces, so a test reads the shape, not the indentation.
fn tight(js: &str) -> String {
    js.split_whitespace().collect()
}

#[test]
fn a_loops_else_runs_when_no_break_left_it() {
    // A `break` skips the `else`: the loop and its `else` share a block it leaves.
    let js = compiles(&helper("", "for x in xs:\n    if x:\n        break\nelse:\n    return 0\nreturn 1"));
    assert!(tight(&js).contains("__loop1:{for(xof__rt.iterate(xs)){if(__rt.truthy(x)){break__loop1;}}return0;}"), "{js}");
    // With no `break`, the `else` simply follows the loop.
    let js = compiles(&helper("", "n = 0\nwhile n < 3:\n    n += 1\nelse:\n    n = 9\nreturn n"));
    assert!(!js.contains("__loop"), "{js}");
    assert!(tight(&js).contains("}n=9;returnn;"), "{js}");
    // A `break` in an inner loop leaves only that loop.
    let js = compiles(&helper("", "for x in xs:\n    for y in xs:\n        break\nelse:\n    return 0\nreturn 1"));
    assert!(!js.contains("break __loop"), "{js}");
}

#[test]
fn assert_raises_assertion_error() {
    let js = compiles(&helper("", "assert xs, \"need some\"\nassert len(xs) < 9\nreturn 1"));
    assert!(js.contains(r#"throw __rt.pyRaise("AssertionError", __rt.str("need some"));"#), "{js}");
    assert!(js.contains(r#"throw __rt.pyRaise("AssertionError", "");"#), "{js}");
}

#[test]
fn match_is_a_chain_of_tests_on_the_subject() {
    let js = compiles(&helper(
        "",
        "match xs:\n    case [a, *rest] if a > 0:\n        return rest\n    case {\"type\": kind, **others}:\n        return kind\n    case int(n) | float(n):\n        return n\n    case None:\n        return 0\n    case _:\n        return 1",
    ));
    let js = tight(&js);
    // The subject once, in a local of its own.
    assert!(js.contains("__subject1=xs;"), "{js}");
    assert!(js.contains("__rt.pyMatchSequence(__subject1,1,true)&&((a=__rt.pyAt(__subject1,0)),true)&&((rest=__rt.pyMatchRest(__subject1,1,0)),true)&&(a>0)"), "{js}");
    assert!(js.contains(r#"__rt.pyMatchMapping(__subject1,["type"])"#), "{js}");
    assert!(js.contains(r#"((others=__rt.pyMatchMappingRest(__subject1,["type"])),true)"#), "{js}");
    assert!(js.contains(r#"(__rt.pyIsinstance(__subject1,["int"])&&((n=__subject1),true))||(__rt.pyIsinstance(__subject1,["float"])"#), "{js}");
    // `case _:` last is the plain `else`.
    assert!(js.contains("}else{return1;}"), "{js}");
}

#[test]
fn match_a_dataclass_by_field() {
    let source = "from dataclasses import dataclass\nfrom spidder import component, p\n\n@dataclass\nclass Point:\n    x: int\n    y: int\n\ndef where(pt):\n    match pt:\n        case Point(0, y):\n            return y\n        case Point(x=x):\n            return x\n    return -1\n\n@component\ndef E():\n    return p(where(Point(1, 2)))\n";
    let js = tight(&compiles(source));
    // Positional sub-patterns are the fields, in order.
    assert!(js.contains(r#"__rt.pyIsinstance(__subject1,[Point])&&__rt.eq(__rt.pyAttr(__subject1,"x"),0)&&((y=__rt.pyAttr(__subject1,"y")),true)"#), "{js}");
    assert!(js.contains(r#"__rt.pyMatchHas(__subject1,"x")&&((x=__rt.pyAttr(__subject1,"x")),true)"#), "{js}");
    // More than it has fields: Python's `TypeError` when one arrives, found as it compiles.
    let source = source.replace("case Point(0, y):", "case Point(0, y, z):");
    rejects(&source, "more positional sub-patterns than the `@dataclass` has fields", 11);
}

#[test]
fn match_errors() {
    rejects(&helper("", "match xs:\n    case [a] | []:\n        return 1\nreturn 2"), "alternatives in a pattern that bind different names", 5);
    rejects(&helper("", "match xs:\n    case _ | []:\n        return 1\nreturn 2"), "an alternative that matches anything before another", 5);
    rejects(&helper("", "match xs:\n    case other:\n        return 1\n    case []:\n        return 2"), "a `case` that matches anything before other cases", 5);
    rejects(&helper("", "match xs:\n    case {1: a}:\n        return a\nreturn 2"), "a mapping pattern with a key that is not a string", 5);
    rejects(&helper("", "match xs:\n    case [*a, *b]:\n        return a\nreturn 2"), "a sequence pattern with more than one `*`", 5);
    rejects(&helper("", "match xs:\n    case Thing(a):\n        return a\nreturn 2"), "this class pattern", 5);
}

#[test]
fn args_and_kwargs_collect_the_rest() {
    let source = "from spidder import component, state, p\n\ndef total(first, *rest, scale=1, **extra):\n    return first\n\n@component\ndef E():\n    xs, set_xs = state([1])\n    more, set_more = state({\"a\": 1})\n    return p(total(1, 2, *xs, b=2, **more))\n";
    let js = compiles(source);
    assert!(js.contains("export function total(first, rest = __rt.tuple([]), scale = 1, extra = ({})) {"), "{js}");
    assert!(tight(&js).contains(r#"total(1,__rt.tuple([2,...xs.get()]),undefined,({"b":2,...more.get()}))"#), "{js}");
    // Without `*args` or `**kwargs`, an extra argument is still an error.
    rejects(
        "from spidder import component, p\n\ndef one(a):\n    return a\n\n@component\ndef E():\n    return p(one(1, b=2))\n",
        "has no parameter `b`",
        8,
    );
}

#[test]
fn positional_only_parameters() {
    let source = "from spidder import component, p\n\ndef clamp(value, /, low=0, **named):\n    return value\n\n@component\ndef E():\n    return p(clamp(5, value=2))\n";
    // `value=` goes to `**named`, as in Python.
    let js = compiles(source);
    assert!(js.contains(r#"clamp(5, undefined, ({"value": 2}))"#), "{js}");
    rejects(
        "from spidder import component, p\n\ndef clamp(value, /):\n    return value\n\n@component\ndef E():\n    return p(clamp(value=2))\n",
        "`clamp()` takes `value` by position only: pass it without `value=`",
        8,
    );
}

#[test]
fn generators_yield() {
    let js = compiles(&helper("", "yield 1\nyield from xs"));
    assert!(js.contains("export function* f(xs) {"), "{js}");
    assert!(js.contains("  yield 1;\n  yield* __rt.iterate(xs);"), "{js}");
    // Marked, so what it makes is never read as a dict.
    assert!(js.contains("}\n__rt.generating(f);\n"), "{js}");
    // `iter()` and `next()` reach the runtime; a `for` over a generator takes it lazily.
    let js = compiles(&helper("def nums():\n    yield 1\n", "it = iter(xs)\nfor n in nums():\n    return next(it, n)\nreturn 0"));
    assert!(js.contains("for (n of __rt.iterate(nums())) {"), "{js}");
    assert!(js.contains("return __rt.pyNext(it, n);"), "{js}");
    // A function inside a generator is not one itself.
    let js = compiles(&helper("", "def g():\n    return 1\nyield g()"));
    assert!(js.contains("g = function () {"), "{js}");
    let js = compiles(&helper("", "def g():\n    yield 1\nreturn list(g())"));
    assert!(js.contains("  g = __rt.generating(function* () {\n    yield 1;\n    return null;\n  });"), "{js}");
    assert!(js.contains("export function f(xs) {"), "{js}");
}

#[test]
fn functions_inside_functions() {
    let js = compiles(&helper(
        "",
        "count = 0\ndef bump(by=1):\n    nonlocal count\n    count += by\ndef fact(n):\n    return 1 if n <= 1 else n * fact(n - 1)\nbump()\nbump(by=2)\nreturn [count, fact(4), list(map(fact, xs))]",
    ));
    assert!(js.contains("  let count, bump, fact;\n"), "{js}");
    assert!(js.contains("  bump = function (by = 1) {\n    count = __rt.pyAdd(count, by);\n    return null;\n  };"), "{js}");
    assert!(js.contains("bump(undefined);") || js.contains("bump();"), "{js}");
    assert!(js.contains("bump(2);"), "{js}");
    rejects(&helper("", "def g():\n    nonlocal missing\n    return 1\nreturn g()"), "a `nonlocal` name no function around it has", 5);
    rejects(&helper("", "async def g():\n    return 1\nreturn 1"), "an `async def` inside a function", 4);
    rejects(&helper("", "@staticmethod\ndef g():\n    return 1\nreturn 1"), "a decorator on a function inside a function", 4);
}

#[test]
fn global_sets_a_constant_of_the_file() {
    let js = compiles(&helper("CALLS = 0\n", "global CALLS\nCALLS += 1\nreturn CALLS"));
    assert!(js.contains("export let CALLS = 0;"), "{js}");
    assert!(js.contains("CALLS = __rt.pyAdd(CALLS, 1);"), "{js}");
    // A constant no `global` sets stays a `const`.
    let js = compiles(&helper("LIMIT = 3\n", "return LIMIT"));
    assert!(js.contains("export const LIMIT = 3;"), "{js}");
    rejects(&helper("", "global MISSING\nreturn 1"), "set `NAME = ...` there first", 4);
}

#[test]
fn with_suppress_and_try_else() {
    let js = compiles(&helper("from contextlib import suppress\n", "n = 0\nwith suppress(KeyError, IndexError):\n    n = xs[n]\nreturn n"));
    assert!(js.contains(r#"if (__rt.pyCatches(__e1, ["KeyError", "IndexError"])) {"#), "{js}");
    rejects(&helper("", "with open(xs) as fh:\n    pass\nreturn 1"), "spidder knows `with suppress(...)`", 4);

    // `else` runs when the `try` raised nothing; an error it raises is not caught here.
    let js = compiles(&helper("", "try:\n    n = int(xs)\nexcept ValueError:\n    return -1\nelse:\n    n += 1\nfinally:\n    xs = 0\nreturn n"));
    let js = tight(&js);
    assert!(js.contains("try{__else1:{try{n=__rt.pyInt(xs);}catch(__e1){if(__rt.pyCatches(__e1,[\"ValueError\"])){return-1;}else{throw__e1;}break__else1;}n=__rt.pyAdd(n,1);}}finally{xs=0;}"), "{js}");
}

#[test]
fn a_dict_filled_with_new_values_may_change_them() {
    let js = compiles(&helper(
        "from collections import defaultdict\n",
        "groups = {}\nby_len = defaultdict(list)\nfor x in xs:\n    groups.setdefault(x, []).append(x)\n    by_len[len(x)].append(x)\nreturn groups",
    ));
    assert!(js.contains("__rt.pySetdefault(groups, x, []).push(x);"), "{js}");
    assert!(js.contains("__rt.pyAt(by_len, __rt.len(x)).push(x);"), "{js}");
    // A dict holding a value the caller passed in is not the function's to change.
    rejects(
        &helper("", "groups = {\"all\": xs}\ngroups[\"all\"].append(1)\nreturn groups"),
        "or a value in a dict it filled with new values only",
        5,
    );
    rejects(&helper("", "groups = {}\ngroups[\"a\"] = xs\ngroups[\"a\"].append(1)\nreturn groups"), "a value in a dict it filled", 6);
}
