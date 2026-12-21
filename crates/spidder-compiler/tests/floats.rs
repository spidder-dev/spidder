//! A whole float shown as Python shows it, `2.0`, not `2`. JavaScript has one
//! kind of number, so the compiler marks where a value is surely a float and
//! shows it through `floatStr` there. A value it cannot be sure of is shown
//! as before. What `floatStr` answers is checked against CPython by
//! tests/python-semantics.mjs, and whole helpers by tests/helpers.mjs.

use spidder_compiler::compile;

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

/// A helper `f(n)` whose body is `body`, called by a component.
fn helper(body: &str) -> String {
    let body: String = body.lines().map(|line| format!("    {line}\n")).collect();
    format!(
        "import math\nfrom spidder import component, p\n\nRATE = 0.5\nCOUNT = 3\n\ndef f(n):\n{body}\n\
         @component\ndef E():\n    return p(str(f(1)))\n"
    )
}

/// A component whose view is `p(expr)`, with a state `price` of 4.0 and
/// `count` of 2.
fn shown(expr: &str) -> String {
    compiles(&format!(
        "from spidder import component, state, p\n\n@component\ndef App():\n    \
         price, set_price = state(4.0)\n    count, set_count = state(2)\n    return p({expr})\n"
    ))
}

#[test]
fn a_float_literal_keeps_its_point() {
    let js = compiles(&helper("return str(2.0)"));
    assert!(js.contains("return __rt.floatStr(2.0);"), "{js}");
    let js = compiles(&helper("return [1e16, 1e300, 1e-7]"));
    assert!(js.contains("[1e16, 1e300, 1e-7]"), "{js}");
}

#[test]
fn what_surely_makes_a_float_is_shown_as_one() {
    for (expr, js_part) in [
        ("str(n / 2)", "__rt.floatStr(__rt.pyDiv(n, 2))"),
        ("str(float(n))", "__rt.floatStr(__rt.pyFloat(n))"),
        ("str(math.sqrt(n))", "__rt.floatStr(__rt.pyMathSqrt(n))"),
        ("str(n * 1.0)", "__rt.floatStr(__rt.pyMul(n, 1.0))"),
        ("str(round(n / 3, 2))", "__rt.floatStr(__rt.pyRound(__rt.pyDiv(n, 3), 2))"),
        ("str(abs(-2.0))", "__rt.floatStr(__rt.pyAbs("),
        ("str(RATE)", "__rt.floatStr(RATE)"),
        ("repr(n / 2)", r#"__rt.pyFormat(__rt.pyDiv(n, 2), "", true, true)"#),
    ] {
        let js = compiles(&helper(&format!("return {expr}")));
        assert!(js.contains(js_part), "{expr}: {js}");
    }
}

#[test]
fn what_may_be_an_int_is_shown_as_before() {
    for (expr, js_part) in [
        ("str(n)", "__rt.str(n)"),
        ("str(n // 2)", "__rt.str(__rt.pyFloordiv(n, 2))"),
        ("str(round(n / 2))", "__rt.str(__rt.pyRound(__rt.pyDiv(n, 2)))"),
        ("str(COUNT * 2)", "__rt.str(__rt.pyMul(COUNT, 2))"),
        ("str(n / 2 if n else 0)", "__rt.str((__rt.truthy(n)"),
    ] {
        let js = compiles(&helper(&format!("return {expr}")));
        assert!(js.contains(js_part), "{expr}: {js}");
    }
}

#[test]
fn a_type_hint_does_not_make_a_float() {
    // Python takes an int for `x: float`, and shows it as one.
    let js = compiles(
        "from spidder import component, p\n\ndef f(x: float) -> float:\n    return x\n\n\
         @component\ndef E():\n    return p(str(f(2)))\n",
    );
    assert!(js.contains("__rt.str(f(2))"), "{js}");
}

#[test]
fn a_local_set_only_to_floats_is_one() {
    let js = compiles(&helper("total = 0.0\nfor i in range(n):\n    total += i\nreturn str(total)"));
    assert!(js.contains("return __rt.floatStr(total);"), "{js}");
    let js = compiles(&helper("mean = n / 2\nhalf = mean\nreturn str(half)"));
    assert!(js.contains("return __rt.floatStr(half);"), "{js}");
    // Set to an int anywhere, or by a loop, it may be an int.
    let js = compiles(&helper("total = 0.0\nif n:\n    total = 1\nreturn str(total)"));
    assert!(js.contains("return __rt.str(total);"), "{js}");
    let js = compiles(&helper("x = 0.0\nfor x in range(n):\n    pass\nreturn str(x)"));
    assert!(js.contains("return __rt.str(x);"), "{js}");
}

#[test]
fn a_helper_that_returns_only_floats_gives_one() {
    let source = "from spidder import component, p\n\ndef mean(xs):\n    if not xs:\n        return\n    \
                  return sum(xs) / len(xs)\n\ndef mixed(n):\n    if n:\n        return n / 2\n    return 0\n\n\
                  @component\ndef E():\n    return p(str(mean([1])) + str(mixed(1)))\n";
    let js = compiles(source);
    assert!(js.contains("__rt.floatStr(mean([1]))"), "{js}");
    assert!(js.contains("__rt.str(mixed(1))"), "{js}");
}

#[test]
fn a_parameter_that_shadows_a_float_constant_is_not_one() {
    let js = compiles(&helper("def g(RATE):\n    return str(RATE)\nreturn g(n)"));
    assert!(js.contains("return __rt.str(RATE);"), "{js}");
}

#[test]
fn a_view_shows_a_float_state_and_what_it_makes() {
    let js = shown("price");
    assert!(js.contains("__rt.floatStr(price.get())"), "{js}");
    let js = shown("count");
    assert!(js.contains("__rt.str(count.get())"), "{js}");
    let js = shown("price * count");
    assert!(js.contains("__rt.floatStr(__rt.pyMul(price.get(), count.get()))"), "{js}");
}

#[test]
fn an_f_string_shows_a_float_with_or_without_a_spec() {
    let js = shown("f\"{price} {price:>6} {price:,} {price:.2f} {count:>4}\"");
    assert!(js.contains("__rt.floatStr(price.get())"), "{js}");
    assert!(js.contains(r#"__rt.pyFormat(price.get(), ">6", false, true)"#), "{js}");
    assert!(js.contains(r#"__rt.pyFormat(price.get(), ",", false, true)"#), "{js}");
    assert!(js.contains(r#"__rt.pyFormat(price.get(), ".2f", false, true)"#), "{js}");
    assert!(js.contains(r#"__rt.pyFormat(count.get(), ">4", false)"#), "{js}");
}

#[test]
fn print_shows_a_float_as_python_does() {
    let js = compiles(&helper("print(n / 2, n)\nreturn n"));
    assert!(js.contains("__rt.pyPrint([__rt.floatStr(__rt.pyDiv(n, 2)), n])"), "{js}");
}
