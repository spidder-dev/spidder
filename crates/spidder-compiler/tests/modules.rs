//! time, uuid, zoneinfo, collections.deque, named tuples, statistics.NormalDist
//! and functools.partial: what each compiles to, what spidder refuses and why,
//! and what a release ships for them. What they answer is checked against
//! CPython by tests/stdlib.mjs (tests/fixtures/parts/clocks.py, queues.py
//! and stats.py).

use spidder_compiler::{compile, compile_release};

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn release(source: &str) -> String {
    compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn fails(source: &str) -> String {
    match compile(source) {
        Ok(js) => panic!("expected an error, got:\n{js}"),
        Err(err) => err.to_string(),
    }
}

/// `imports`, then `top` at the top of the file, then a component that
/// shows `f()`.
fn app(imports: &str, top: &str) -> String {
    format!("{imports}\nfrom spidder import component, p, button, div, state\n\n{top}\n\n@component\ndef App():\n    return p(str(f()))\n")
}

/// Compact: no spaces, so a test reads the shape, not the indentation.
fn tight(js: &str) -> String {
    js.split_whitespace().collect()
}

#[test]
fn a_partial_is_the_lambda_it_stands_for() {
    let source = "from functools import partial\nfrom spidder import component, button, div, state\n\n\
                  @component\ndef App():\n    count, set_count = state(0)\n    \
                  return div(button(\"five\", on_click=partial(set_count, 5)), button(\"none\", on_click=partial(set_count, 0)))\n";
    let js = compiles(source);
    // A handler, as `lambda: set_count(5)` is.
    assert!(js.contains(r#"addEventListener("click", () => set_count(5))"#), "{js}");
    assert!(!js.contains("pyFtPartial"), "{js}");

    // In a helper, it goes where a lambda goes: a `key=`, or map()'s function.
    let js = compiles(&app(
        "import functools\nfrom functools import partial",
        "def power(base, exponent=2):\n    return base ** exponent\n\n\
         def apart(a, b):\n    return abs(a - b)\n\n\
         def f():\n    return [list(map(partial(power, exponent=3), [1, 2])), \
         list(map(functools.partial(power, 2), [1, 2])), sorted([1, 9], key=partial(apart, 4))]",
    ));
    let tight = tight(&js);
    assert!(tight.contains("power(__base,3)"), "{js}");
    assert!(tight.contains("power(2,__exponent)"), "{js}");
    assert!(tight.contains("apart(4,__b)"), "{js}");
}

#[test]
fn a_partial_needs_a_function_whose_parameters_are_known() {
    let top = |body: &str| app("from functools import partial", &format!("def two(a, b):\n    return a + b\n\ndef f():\n    {body}"));
    let err = fails(&top("return list(map(partial(len, 1), [1]))"));
    assert!(err.contains("spidder needs to know what `len` takes"), "{err}");
    let err = fails(&top("return list(map(partial(two, 1, 2, 3), [1]))"));
    assert!(err.contains("gives 3 arguments, and `two` takes 2"), "{err}");
    let err = fails(&top("return list(map(partial(two, c=1), [1]))"));
    assert!(err.contains("`two` has no parameter `c`"), "{err}");
    let err = fails(&top("return list(map(partial(two, 1, a=2), [1]))"));
    assert!(err.contains("gives `a` twice"), "{err}");
    // A parameter after one given by name is given by name, as in CPython.
    let err = fails(&top("return list(map(partial(two, a=1), [1]))"));
    assert!(err.contains("gives `a` by name, so `b` after it can only be given by name too"), "{err}");
    let err = fails(&top("return list(map(partial(two, *[1]), [1]))"));
    assert!(err.contains("not `*args`"), "{err}");
    // A helper keeps no function in a name, as it keeps no lambda.
    let err = fails(&top("add = partial(two, 1)\n    return add(2)"));
    assert!(err.contains("`partial()` here: it goes where a lambda goes"), "{err}");
}

#[test]
fn partial_is_only_functools_partial() {
    // A `partial` of this file's own is called as it is.
    let js = compiles(&app("", "def partial(a, b):\n    return a + b\n\ndef f():\n    return partial(1, 2)"));
    assert!(js.contains("partial(1, 2)"), "{js}");
}

#[test]
fn a_namedtuple_is_a_class_at_the_top_of_the_file() {
    let js = compiles(&app(
        "import collections\nfrom collections import namedtuple",
        "Card = namedtuple(\"Card\", \"rank suit\")\nPair = collections.namedtuple(\"Pair\", [\"left\", \"right\"], defaults=(0,))\n\n\
         def f():\n    return [Card(\"A\", \"spades\").rank, Pair(1)]",
    ));
    assert!(js.contains("__rt.pyNamedTuple(__rt.pyClass("), "{js}");
    assert!(!js.contains("pyNamedtuple("), "{js}");

    let top = |line: &str| app("from collections import namedtuple", &format!("{line}\n\ndef f():\n    return 1"));
    let err = fails(&top("P = namedtuple('Q', 'x y')"));
    assert!(err.contains("first argument is the name it is given here, `\"P\"`"), "{err}");
    let err = fails(&top("P = namedtuple('P', 'x class')"));
    assert!(err.contains("field `class` is not a name Python allows"), "{err}");
    let err = fails(&top("P = namedtuple('P', 'x _y')"));
    assert!(err.contains("field `_y` starts with `_`"), "{err}");
    let err = fails(&top("P = namedtuple('P', 'x x')"));
    assert!(err.contains("names the field `x` twice"), "{err}");
    let err = fails(&top("P = namedtuple('P', 'x', rename=True)"));
    assert!(err.contains("takes `defaults=` only"), "{err}");
    let err = fails(&app("from collections import namedtuple", "def f():\n    P = namedtuple('P', 'x')\n    return P(1)"));
    assert!(err.contains("makes a class, so it is called at the top of the file"), "{err}");
}

#[test]
fn a_named_tuple_class_is_frozen_ordered_and_a_tuple() {
    let js = compiles(&app(
        "from typing import NamedTuple",
        "class Point(NamedTuple):\n    x: int\n    y: int = 0\n\n    def size(self):\n        return self.x + self.y\n\n\
         def f():\n    p = Point(1)\n    a, b = p\n    return [p._replace(x=2), p._asdict(), Point._fields, Point._make([1, 2]), a + b, p.size()]",
    ));
    assert!(js.contains("__rt.pyNamedTuple(__rt.pyClass("), "{js}");

    let class = |body: &str| app("from typing import NamedTuple\nfrom dataclasses import dataclass", &format!("{body}\n\ndef f():\n    return 1"));
    let err = fails(&class("class A(NamedTuple):\n    x: int\n\nclass B(A):\n    y: int"));
    assert!(err.contains("cannot inherit from a NamedTuple"), "{err}");
    let err = fails(&class("@dataclass\nclass A(NamedTuple):\n    x: int"));
    assert!(err.contains("is not a `@dataclass` too"), "{err}");
    let err = fails(&class("class A(NamedTuple):\n    x: int\n\n    def __init__(self):\n        pass"));
    assert!(err.contains("makes its own `__init__` from its fields"), "{err}");
}

#[test]
fn a_helper_changes_only_a_deque_it_made() {
    let js = compiles(&app(
        "from collections import deque",
        "def f():\n    q = deque([1], 3)\n    q.appendleft(0)\n    q.rotate(1)\n    first = q.popleft()\n    q.append(first)\n    return q",
    ));
    let tight = tight(&js);
    assert!(tight.contains(r#"__rt.pyMethod(q,"appendleft",[0]);"#), "{js}");
    assert!(tight.contains(r#"first=__rt.pyMethod(q,"popleft",[]);"#), "{js}");

    let err = fails(&app("from collections import deque", "def f(q=deque()):\n    q.appendleft(1)\n    return q"));
    assert!(err.contains("which this function did not make"), "{err}");
    assert!(err.contains("mine = deque(q)"), "{err}");
}

#[test]
fn the_modules_compile_to_their_runtime_functions() {
    let js = compiles(&app(
        "import time\nimport uuid\nfrom statistics import NormalDist\nfrom zoneinfo import ZoneInfo\nfrom datetime import datetime",
        "def f():\n    return [time.time(), time.perf_counter(), uuid.uuid5(uuid.NAMESPACE_DNS, \"a\"), uuid.uuid4(), \
         NormalDist(1, 2).cdf(0.5), NormalDist.from_samples([1, 2]), datetime.now(ZoneInfo(\"Europe/Paris\"))]",
    ));
    for name in ["pyTimeTime()", "pyTimeMonotonic()", "pyUuid5(__rt.pyUuidNamespaceDns()", "pyUuid4()", "pyStatNormalDist(1, 2)", "pyStatNormalDistFromSamples(", r#"pyZoneInfo("Europe/Paris")"#] {
        assert!(js.contains(name), "{name}: {js}");
    }
}

#[test]
fn time_sleep_says_why_it_is_not_compiled() {
    let err = fails(&app("import time", "def f():\n    return time.sleep(1)"));
    assert!(err.contains("`sleep()` would freeze the page"), "{err}");
    assert!(err.contains("after(seconds, fn)"), "{err}");
}

#[test]
fn a_release_ships_a_module_only_for_an_app_that_uses_it() {
    // Dates in fixed zones: no zoneinfo, no deque, no NormalDist, no uuid.
    let plain = release(&app(
        "from datetime import datetime, timezone",
        "def f():\n    return datetime(2024, 1, 1, tzinfo=timezone.utc).isoformat()",
    ));
    for name in ["ZONE_NAMES", "Intl.DateTimeFormat", "PyDeque", "ddTwoSum", "sha1", "ZoneInfoNotFoundError"] {
        assert!(!plain.contains(name), "{name} shipped:\n{plain}");
    }
    let zoned = release(&app(
        "from datetime import datetime\nfrom zoneinfo import ZoneInfo",
        "def f():\n    return datetime(2024, 1, 1, tzinfo=ZoneInfo(\"Asia/Kolkata\")).tzname()",
    ));
    assert!(zoned.contains("Intl.DateTimeFormat"), "{zoned}");
    assert!(!zoned.contains("PyDeque"), "{zoned}");
}

#[test]
fn a_release_keeps_a_value_s_hooks_however_little_the_app_uses_of_it() {
    // A class's hooks are set by statements after it, which ship with it:
    // an app that calls none of its methods still prints and compares it.
    let cases = [
        ("from collections import deque", "deque([1], 3)", "PyDeque.prototype[COLLECTION]="),
        ("from statistics import NormalDist", "NormalDist(1, 2)", "PyNormalDist.prototype[RECORD]="),
        ("from zoneinfo import ZoneInfo", "ZoneInfo(\"UTC\")", "DtZoneInfo.prototype[RECORD]="),
        ("import uuid", "uuid.uuid4()", "PyUuid.prototype[RECORD]="),
    ];
    for (imports, value, hooks) in cases {
        let js = release(&app(imports, &format!("def f():\n    return {value}")));
        assert!(js.contains(hooks), "{value}: no {hooks}\n{js}");
    }
}

#[test]
fn a_module_spidder_does_not_compile_is_named_where_it_is_used() {
    let compiled = "From Python's library, spidder compiles `collections`, `contextlib`, `dataclasses`, `datetime`";
    // A function, a value, one under a dotted name, and one by an alias.
    for (imports, used, shown) in [
        ("import locale", "locale.currency(12.5)", "locale.currency()"),
        ("import os", "os.sep", "os.sep"),
        ("import os", "os.path.join(\"a\", \"b\")", "os.path.join()"),
        ("import os as o", "o.getcwd()", "o.getcwd()"),
        ("import textwrap", "textwrap.shorten(\"abc\", 2)", "textwrap.shorten()"),
    ] {
        let module = imports.split_whitespace().nth(1).expect("a module");
        let message = fails(&app(imports, &format!("def f():\n    return {used}")));
        assert!(message.contains(&format!("`{module}` is not a module spidder compiles, so `{shown}` can't run in the browser")), "{message}");
        assert!(message.contains(compiled), "{message}");
    }
    let money = fails(&app("import locale", "def f():\n    return locale.currency(1)"));
    assert!(money.contains("an f-string does it: `f\"${amount:,.2f}\"`"), "{money}");
    // Imported for its type hints, it is no error.
    compiles("import typing\n\nfrom spidder import component, p\n\n@component\ndef App(x: typing.Optional[str] = None):\n    return p(x or \"-\")\n");
    // A compiled module keeps its name beside one that is not.
    compiles(&app("import urllib.parse\nimport urllib.request", "def f():\n    return urllib.parse.quote(\"a b\")"));
    compiles(&app("import collections\nimport collections.abc", "def f():\n    return collections.Counter(\"ab\")"));
    // A name of the app's shadows the module.
    compiles(&app("import os", "def f():\n    os = {\"sep\": \"/\"}\n    return os[\"sep\"]"));
}
