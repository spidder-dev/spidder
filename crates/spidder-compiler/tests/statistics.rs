//! `import statistics` and `import string`, and `math.fsum`: compiled to
//! the runtime's copies, which work in exact fractions as CPython's do.
//! What each gives is checked against CPython by tests/stdlib.mjs.

use spidder_compiler::{compile, compile_release};

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

#[test]
fn functions_constants_and_their_error_by_either_import() {
    let js = compiles(
        r#"import math
import statistics
import string
from statistics import StatisticsError, mean
from string import digits
from spidder import component, p

def safe_mean(xs):
    try:
        return mean(xs)
    except StatisticsError:
        return None

@component
def App():
    xs = [3, 1, 4, 1, 5]
    return p(
        str(safe_mean(xs)), str(statistics.stdev(xs)), str(statistics.quantiles(xs, n=10)),
        str(statistics.correlation(xs, xs, method="ranked")), str(statistics.linear_regression(xs, xs, proportional=True)),
        digits, string.punctuation, string.capwords("a b"), str(math.fsum([0.1, 0.2])),
    )
"#,
    );
    assert!(js.contains("__rt.pyStatMean(xs)"), "{js}");
    assert!(js.contains(r#"pyCatches(__e1, ["StatisticsError"])"#), "{js}");
    assert!(js.contains("__rt.pyStatStdev(xs.get(), null)"), "{js}");
    assert!(js.contains(r#"__rt.pyStatQuantiles(xs.get(), 10, "exclusive")"#), "{js}");
    assert!(js.contains(r#"__rt.pyStatCorrelation(xs.get(), xs.get(), "ranked")"#), "{js}");
    assert!(js.contains("__rt.pyStatLinearRegression(xs.get(), xs.get(), true)"), "{js}");
    assert!(js.contains(r#""0123456789""#), "{js}");
    // `<` is written `\u003c`, as everywhere in generated code.
    assert!(js.contains(r##""!\"#$%&'()*+,-./:;\u003c=>?@[\\]^_`{|}~""##), "{js}");
    assert!(js.contains(r#"__rt.pyStringCapwords("a b", null)"#), "{js}");
    assert!(js.contains("__rt.pyMathFsum([0.1, 0.2])"), "{js}");
}

#[test]
fn a_mistake_is_a_compile_error_in_python_terms() {
    let check = |body: &str, wanted: &str| {
        let source = format!("import statistics\nimport string\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str({body}))\n");
        let report = error(&source);
        assert!(report.contains(wanted), "{body}: {report}");
    };
    check("statistics.quantiles([1, 2], 4)", "`quantiles()` takes 1 argument(s) by position, found 2: give `n=` and `method=` by name");
    check("statistics.NormalDist(0, 1)", "`NormalDist` from `statistics` is not supported yet");
    check("statistics.StatisticsError", "`statistics.StatisticsError` is an error to catch");
    check("string.Template('$x')", "`Template` from `string` is not supported yet");
}

#[test]
fn errors_kept_as_kinds_of_value_error_only_where_their_module_is_used() {
    let bundle = |source: &str| compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    let plain = bundle("from spidder import component, p\n\ndef safe(x):\n    try:\n        return int(x)\n    except ValueError:\n        return 0\n\n@component\ndef App():\n    return p(str(safe(\"1\")))\n");
    assert!(plain.contains("PARENT_ERRORS") && !plain.contains("StatisticsError") && !plain.contains("JSONDecodeError"), "{plain}");
    let stats = bundle("import statistics\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(statistics.median([1, 2])))\n");
    assert!(stats.contains("function pyStatMedian(") && !stats.contains("pyStatStdev"), "{stats}");
}
