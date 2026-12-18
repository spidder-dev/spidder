//! `from collections import Counter, defaultdict`: dicts with Python's
//! answer for a missing key, compiled to the runtime's. A helper may count
//! into one it made. What each gives is checked against CPython by
//! tests/stdlib.mjs.

use spidder_compiler::{compile, compile_release};

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

#[test]
fn counters_and_defaultdicts_by_either_import() {
    let js = compiles(
        r#"import collections
from collections import Counter, defaultdict
from spidder import component, state, p

@component
def App():
    text, set_text = state("a b a")
    counts = Counter(text.split())
    return p(
        str(counts["a"]), str(counts.most_common(1)), str(counts.total()), str(counts.elements()),
        str(defaultdict(list)), str(collections.defaultdict(int, {"a": 1})), str(Counter()),
        str(counts + Counter("ab")), str(len(counts)), str("a" in counts),
    )
"#,
    );
    assert!(js.contains("__rt.pyColCounter(__rt.pySplit(text.get()))"), "{js}");
    assert!(js.contains(r#"__rt.pyMethod(counts.get(), "most_common", [1], ({}))"#), "{js}");
    assert!(js.contains(r#"__rt.pyMethod(counts.get(), "total", [], ({}))"#), "{js}");
    // The factory is a type, which the runtime takes by its name.
    assert!(js.contains(r#"__rt.pyColDefaultdict("list", null)"#), "{js}");
    assert!(js.contains(r#"__rt.pyColDefaultdict("int", ({"a": 1}))"#), "{js}");
    assert!(js.contains("__rt.pyColCounter(null)"), "{js}");
    assert!(js.contains(r#"__rt.pyAdd(counts.get(), __rt.pyColCounter("ab"))"#), "{js}");
}

#[test]
fn a_helper_counts_into_a_counter_it_made() {
    let js = compiles(
        r#"from collections import Counter, defaultdict
from spidder import component, p

def tally(words):
    counts = Counter()
    for word in words:
        counts[word] += 1
    counts.update(["extra"])
    counts.subtract({"extra": 1})
    seen = defaultdict(int)
    seen["x"] += 1
    return counts.most_common(2)

@component
def App():
    return p(str(tally(["a", "b", "a"])))
"#,
    );
    assert!(js.contains("__rt.pySetAt(counts, word, __rt.pyAdd(__rt.pyAt(counts, word), 1))"), "{js}");
    assert!(js.contains(r#"__rt.pyUpdate(counts, ["extra"]);"#), "{js}");
    assert!(js.contains(r#"__rt.pyMethod(counts, "subtract", [({"extra": 1})], {});"#), "{js}");
}

#[test]
fn changing_one_it_was_given_or_a_live_one_is_an_error() {
    let report = error(
        "from collections import Counter\nfrom spidder import component, p\n\ndef add(counts):\n    counts.update([\"x\"])\n    return counts\n\n@component\ndef App():\n    return p(str(add(Counter())))\n",
    );
    assert!(report.contains("`counts.update()` changes `counts`, which this function did not make"), "{report}");
    let report = error(
        "from collections import Counter\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(Counter(\"ab\").subtract(\"a\")))\n",
    );
    assert!(report.contains("changes the value in place"), "{report}");
    let report = error(
        "from collections import defaultdict\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(defaultdict(lambda: 0)))\n",
    );
    assert!(report.contains("`defaultdict()` takes a type as its factory here"), "{report}");
}

#[test]
fn an_app_that_does_not_use_collections_keeps_none_of_it() {
    let bundle = |source: &str| compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    let plain = bundle("from spidder import component, state, p\n\n@component\ndef App():\n    d, set_d = state({\"a\": 1})\n    return p(str(d), str(d.get(\"a\")))\n");
    assert!(!plain.contains("pyCol") && !plain.contains("COLLECTION") && !plain.contains("Proxy"), "{plain}");
    let counted = bundle("from collections import Counter\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(Counter(\"aab\")))\n");
    assert!(counted.contains("function pyColCounter(") && !counted.contains("pyColDefaultdict"), "{counted}");
    assert!(counted.contains("value[COLLECTION].text(value)"), "{counted}");
}
