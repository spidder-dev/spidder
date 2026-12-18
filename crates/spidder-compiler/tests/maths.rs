//! `import math`: Python's math module, compiled to the runtime's copies of
//! its functions, reached as `math.sqrt(x)`, `from math import sqrt` or an
//! alias, with its values (`pi`, `inf`) and its arguments bound as Python
//! binds them. What each function answers is checked against CPython by
//! tests/stdlib.mjs.

use spidder_compiler::compile;

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

#[test]
fn the_module_a_name_from_it_and_aliases_all_reach_the_same_functions() {
    let js = compiles(
        r#"import math
import math as m
from math import sqrt, floor as down, pi
from spidder import component, state, p

AREA = math.pi * 2 ** 2

@component
def App():
    r, set_r = state(2.5)
    return p(str(math.sqrt(r)), str(m.sqrt(r)), str(sqrt(r)), str(down(r)), str(pi), str(AREA))
"#,
    );
    assert_eq!(js.matches("__rt.pyMathSqrt(r.get())").count(), 3, "{js}");
    assert!(js.contains("__rt.pyMathFloor(r.get())"), "{js}");
    // Python's own spelling of pi, to the last digit.
    assert!(js.contains("3.141592653589793"), "{js}");
    // Nothing is imported from a file called math.
    assert!(!js.contains("math.js"), "{js}");
}

#[test]
fn inf_and_nan_are_made_as_python_makes_them() {
    let js = compiles(
        r#"import math
from math import inf
from spidder import component, p

@component
def App():
    return p(str(inf), str(math.nan))
"#,
    );
    assert!(js.contains(r#"__rt.pyFloat("inf")"#), "{js}");
    assert!(js.contains(r#"__rt.pyFloat("nan")"#), "{js}");
}

#[test]
fn defaults_keyword_only_arguments_and_any_number_of_arguments() {
    let js = compiles(
        r#"import math
from spidder import component, p

@component
def App():
    return p(
        str(math.log(8)), str(math.log(8, 2)), str(math.perm(5)),
        str(math.isclose(1, 1.1, rel_tol=0.2)), str(math.isclose(1, 2, abs_tol=1)),
        str(math.gcd(12, 18, 24)), str(math.gcd()), str(math.hypot(3, 4)), str(math.prod([2, 3], start=2)),
    )
"#,
    );
    // Left out, `base` and `k` are None, which the runtime takes as "not given".
    assert!(js.contains("__rt.pyMathLog(8, null)"), "{js}");
    assert!(js.contains("__rt.pyMathLog(8, 2)"), "{js}");
    assert!(js.contains("__rt.pyMathPerm(5, null)"), "{js}");
    // Python's defaults for the tolerances.
    assert!(js.contains("__rt.pyMathIsclose(1, 1.1, 0.2, 0.0)"), "{js}");
    assert!(js.contains("__rt.pyMathIsclose(1, 2, 1e-09, 1)"), "{js}");
    assert!(js.contains("__rt.pyMathGcd(12, 18, 24)"), "{js}");
    assert!(js.contains("__rt.pyMathGcd()"), "{js}");
    assert!(js.contains("__rt.pyMathHypot(3, 4)"), "{js}");
    assert!(js.contains("__rt.pyMathProd([2, 3], 2)"), "{js}");
}

#[test]
fn a_name_math_has_but_spidder_does_not_compile_is_named_with_those_it_does() {
    for source in [
        "import math\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(math.sqrtt(2)))\n",
        "from math import sqrtt\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(\"\")\n",
        "import math\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(math.tauu))\n",
    ] {
        let report = error(source);
        assert!(report.contains("`sqrtt` from `math` is not supported yet") || report.contains("`tauu` from `math`"), "{report}");
        assert!(report.contains("spidder compiles `ceil`, `floor`"), "{report}");
        assert!(report.contains("`pi`, `e`, `tau`, `inf`, `nan`"), "{report}");
        assert!(report.contains("did you mean `sqrt`?") || report.contains("did you mean `tau`?"), "{report}");
    }
}

#[test]
fn a_mistake_in_a_call_is_a_compile_error_in_python_terms() {
    let call = |body: &str| {
        error(&format!(
            "import math\nfrom math import sqrt\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str({body}))\n"
        ))
    };
    let check = |body: &str, wanted: &str| {
        let report = call(body);
        assert!(report.contains(wanted), "{body}: {report}");
    };
    check("math.sqrt()", "`sqrt()` needs `x`");
    check("math.sqrt(1, 2)", "`sqrt()` takes 1 argument");
    check("math.isclose(1, 2, 0.1)", "`isclose()` takes 2 argument(s) by position, found 3: give `rel_tol=` and `abs_tol=` by name");
    check("math.prod([1], 2)", "give `start=` by name");
    check("math.gcd(a=1)", "`gcd()` takes its arguments by position only");
    check("math.hypot(*[3, 4])", "not unpacked with `*`");
    check("math.pi()", "`math.pi()` is a number, not a function: leave out the `()`");
    check("math.sqrt", "`math.sqrt()` can only be called here. To pass it on, wrap it in a lambda: `lambda x: math.sqrt(x)`");
    check("sqrt", "`sqrt()` can only be called here");
}

#[test]
fn a_name_of_your_own_hides_the_module_as_it_would_in_python() {
    // A parameter named `math` is a number here, not the module.
    let js = compiles(
        r#"import math
from spidder import component, p

def shift(math):
    return math + 1

@component
def App(math: int = 1):
    return p(str(shift(math)))
"#,
    );
    assert!(!js.contains("pyMath"), "{js}");
}

#[test]
fn an_app_that_does_not_use_math_keeps_none_of_it() {
    let source = "from spidder import component, state, p\n\n@component\ndef App():\n    n, set_n = state(2)\n    return p(str(n * 2.5))\n";
    let bundle = spidder_compiler::compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    assert!(!bundle.contains("pyMath") && !bundle.contains("mathReal"), "{bundle}");
    let source = "import math\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(math.sqrt(2)))\n";
    let bundle = spidder_compiler::compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    // Only what sqrt needs.
    assert!(bundle.contains("function pyMathSqrt(") && bundle.contains("function mathReal("), "{bundle}");
    assert!(!bundle.contains("pyMathLog") && !bundle.contains("mathRanged"), "{bundle}");
}
