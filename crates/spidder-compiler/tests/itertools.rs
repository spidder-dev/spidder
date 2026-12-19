//! `import itertools` and `functools.reduce`: lists where CPython gives
//! iterators, compiled to the runtime's, with a function argument given as
//! a lambda of one or two arguments, a builtin or a helper. What each gives
//! is checked against CPython by tests/stdlib.mjs.

use spidder_compiler::{compile, compile_release};

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

#[test]
fn functions_take_lambdas_builtins_and_helpers() {
    let js = compiles(
        r#"import itertools
from functools import reduce
from itertools import accumulate, groupby
from spidder import component, p

def add(a, b):
    return a + b

@component
def App():
    xs = [3, 1, 4]
    return p(
        str(list(accumulate(xs, max))), str(list(accumulate(xs, lambda a, b: a * b, initial=1))),
        str([(k, list(g)) for k, g in groupby(xs, key=lambda x: x % 2)]), str(reduce(add, xs)),
        str(reduce(lambda total, x: total + x, xs, 0)), str(list(itertools.takewhile(lambda x: x < 4, xs))),
        str(list(groupby(xs, len))),
    )
"#,
    );
    assert!(js.contains("__rt.pyItAccumulate(xs.get(), ((__arg"), "{js}");
    assert!(js.contains("__rt.pyMax(__arg"), "{js}");
    assert!(js.contains("__rt.pyItAccumulate(xs.get(), ((a, b) => __rt.pyMul(a, b)), 1)"), "{js}");
    assert!(js.contains("__rt.pyItGroupby(xs.get(), ((x) => __rt.pyMod(x, 2)))"), "{js}");
    // Left out, reduce's `initial` is not None: the runtime tells the two apart.
    assert!(js.contains("add(__arg0_0, __arg0_1)), xs.get(), undefined)"), "{js}");
    assert!(js.contains("__rt.pyFtReduce(((total, x) => __rt.pyAdd(total, x)), xs.get(), 0)"), "{js}");
    assert!(js.contains("__rt.len(__arg"), "{js}");
}

#[test]
fn variadic_functions_take_their_keyword_only_arguments_first() {
    let js = compiles(
        r#"import itertools
from spidder import component, p

@component
def App():
    return p(
        str(list(itertools.chain("ab", [1]))), str(list(itertools.chain.from_iterable([[1], [2]]))),
        str(list(itertools.product("ab", repeat=2))), str(list(itertools.product("ab", "cd"))),
        str(list(itertools.zip_longest("ab", "x", fillvalue="-"))), str(list(itertools.islice("abc", 2))),
    )
"#,
    );
    assert!(js.contains(r#"__rt.pyItChain("ab", [1])"#), "{js}");
    assert!(js.contains("__rt.pyItChainFromIterable([[1], [2]])"), "{js}");
    assert!(js.contains(r#"__rt.pyItProduct(2, "ab")"#), "{js}");
    assert!(js.contains(r#"__rt.pyItProduct(1, "ab", "cd")"#), "{js}");
    assert!(js.contains(r#"__rt.pyItZipLongest("-", "ab", "x")"#), "{js}");
    assert!(js.contains(r#"__rt.pyItIslice("abc", 2, undefined, null)"#), "{js}");
}

#[test]
fn a_mistake_is_a_compile_error_in_python_terms() {
    let check = |body: &str, wanted: &str| {
        let source =
            format!("import itertools\nfrom functools import reduce\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str({body}))\n");
        let report = error(&source);
        assert!(report.contains(wanted), "{body}: {report}");
    };
    check("itertools.count()", "`count()` never ends, and spidder gives itertools' results as lists");
    check("itertools.cycle([1])", "`cycle()` never ends");
    check("reduce(lambda a: a, [1])", "`reduce()` takes a lambda of two arguments, `max`, `min`, or a function of this app that takes two here");
    check("itertools.takewhile(None, [1])", "`takewhile()` takes a lambda of one argument");
    check("itertools.chain([1], x=2)", "`chain()` takes its arguments by position only, not `x=`");
    check("itertools.product([1], times=2)", "`product()` has no argument `times` that spidder compiles");
    check("itertools.repeat(1)", "`repeat()` needs `times`");
}

#[test]
fn a_helper_given_two_values_must_take_two() {
    let report = error(
        "from functools import reduce\nfrom spidder import component, p\n\ndef one(a):\n    return a\n\n@component\ndef App():\n    return p(str(reduce(one, [1, 2])))\n",
    );
    assert!(report.contains("`one()` is given two values here, so it must take two arguments"), "{report}");
}

#[test]
fn an_app_that_does_not_use_itertools_keeps_none_of_it() {
    let bundle = |source: &str| compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    let plain = bundle("from spidder import component, p\n\n@component\ndef App():\n    return p(str(list(map(str, [1]))))\n");
    assert!(!plain.contains("pyIt") && !plain.contains("pyFt"), "{plain}");
    let some = bundle("from itertools import pairwise\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(list(pairwise([1, 2]))))\n");
    assert!(some.contains("function pyItPairwise(") && !some.contains("pyItProduct"), "{some}");
}
