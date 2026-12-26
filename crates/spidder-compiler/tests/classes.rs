//! Classes: plain classes with `__init__`, methods, properties, static and
//! class methods, class attributes and one base class; `@dataclass` records
//! with methods; `Enum`; `TypedDict`; error classes; and `with` on an object
//! with `__enter__` and `__exit__`. What each one compiles to, and the
//! errors for what a class may not do. What they answer is checked against
//! CPython by tests/helpers.mjs.

use spidder_compiler::{compile, compile_release};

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

/// Compact: no spaces, so a test reads the shape, not the indentation.
fn tight(js: &str) -> String {
    js.split_whitespace().collect()
}

/// Classes the tests share, and a component; what a test adds starts on
/// line 35.
const CLASSES: &str = r#"from abc import ABC, abstractmethod
from dataclasses import dataclass
from enum import Enum, auto
from typing import TypedDict
from spidder import component, div


class Stack:
    LIMIT = 3

    def __init__(self, items=None):
        self.items = list(items) if items else []

    def push(self, x):
        self.items.append(x)

    def top(self):
        return self.items[-1]

    def get(self, i):
        return self.items[i]


class Shape(ABC):
    @abstractmethod
    def area(self): ...


@dataclass(frozen=True)
class Point:
    x: int
    y: int


"#;

/// The shared classes, then `extra`, then a component.
fn with_classes(extra: &str) -> String {
    format!("{CLASSES}{extra}\n\n@component\ndef App():\n    return div(\"x\")\n")
}

#[test]
fn a_class_is_a_javascript_class_its_methods_methods() {
    let js = compiles(&with_classes(
        "class Big(Stack):\n    @property\n    def size(self):\n        return len(self.items)\n\n    @staticmethod\n    def make():\n        return Big()\n\n    @classmethod\n    def of(cls, *items):\n        return cls(items)\n\n    def push(self, x):\n        super().push(x * 2)",
    ));
    let tight = tight(&js);
    assert!(tight.contains("exportconstStack=__rt.pyClass(classStackextends__rt.PyObject{__init__(items=null){constself=this;self.items=(__rt.truthy(items)?__rt.list(items):[]);returnnull;}"), "{js}");
    assert!(tight.contains(r#"{kind:"class",attrs:{"LIMIT":3}}"#), "{js}");
    assert!(tight.contains("classBigextendsStack{getsize(){"), "{js}");
    assert!(tight.contains("staticmake(){returnnewBig();}"), "{js}");
    assert!(tight.contains("staticof(items=__rt.tuple([])){constcls=this;returnnewcls(items);}"), "{js}");
    assert!(tight.contains("super.push(__rt.pyMul(x,2));"), "{js}");
    assert!(tight.contains(r#"statics:["make","of"]"#), "{js}");
}

#[test]
fn a_method_call_on_a_known_class_is_direct() {
    // `s` is made here, so it is a `Stack`, and owned: `push` may change it.
    let js = compiles(&with_classes("def f():\n    s = Stack()\n    s.push(1)\n    s.label = \"x\"\n    return [s.top(), s.LIMIT]"));
    let tight = tight(&js);
    assert!(tight.contains("s=newStack();s.push(1);s.label=\"x\";return[s.top(),s[\"LIMIT\"]];"), "{js}");
}

#[test]
fn a_method_of_an_unknown_class_is_found_by_name() {
    // `get` is a dict's method too: which one is known only at run time.
    let js = compiles(&with_classes("def f(thing):\n    return [thing.top(), thing.get(0)]"));
    let tight = tight(&js);
    assert!(tight.contains(r#"return[thing.top(),(__rt.hasMethod(thing,"get")?thing.get(0):__rt.pyGet(thing,0))];"#), "{js}");
}

#[test]
fn dataclasses_enums_typed_dicts_and_errors() {
    let js = compiles(&with_classes(
        "@dataclass\nclass Item:\n    name: str\n\n\nclass Level(Enum):\n    LOW = auto()\n    HIGH = auto()\n\n\nclass Movie(TypedDict):\n    title: str\n\n\nclass NotFound(LookupError):\n    pass\n\n\ndef f():\n    if Level(1) == Level.LOW:\n        raise NotFound(\"x\")\n    return [Item(\"a\"), Point(1, 2), Movie(title=\"Up\"), Level[\"HIGH\"]]",
    ));
    let tight = tight(&js);
    // A dataclass with no methods is still a plain record; a frozen one has
    // a hash, so it is a class.
    assert!(tight.contains(r#"exportconstItem=__rt.record("Item",["name"],null);"#), "{js}");
    assert!(tight.contains(r#"{kind:"record",fields:["x","y"],frozen:true}"#), "{js}");
    assert!(tight.contains(r#"{kind:"enum",members:[["LOW",1],["HIGH",2]]}"#), "{js}");
    assert!(tight.contains(r#"exportconstNotFound=__rt.pyErrorClass("NotFound","LookupError");"#), "{js}");
    // A TypedDict is a dict: the class itself is not in the output.
    assert!(!js.contains("Movie ="), "{js}");
    assert!(tight.contains(r#"{"title":"Up"}"#), "{js}");
    assert!(tight.contains("__rt.pyEnumValue(Level,1)"), "{js}");
    assert!(tight.contains(r#"__rt.pyEnumName(Level,"HIGH")"#), "{js}");
}

#[test]
fn a_typed_dicts_optional_keys_may_be_left_out() {
    let movie = |class: &str, call: &str| format!("from typing import NotRequired, Required, TypedDict\n\n\n{class}\n\n\ndef f():\n    return {call}\n\n\n@component\ndef App():\n    return div(str(f()))\n");
    let missing = |key: &str| format!("is missing the key `{key}`");

    // `total=False`: every key of the class.
    let loose = "class Movie(TypedDict, total=False):\n    title: str\n    year: int";
    compiles(&movie(loose, "Movie()"));
    compiles(&movie(loose, "Movie(year=2009)"));
    rejects(&movie(loose, "Movie(yeer=2009)"), "`Movie` has no key `yeer`", 10);
    // But one marked `Required`.
    let mostly = "class Movie(TypedDict, total=False):\n    title: Required[str]\n    year: int";
    compiles(&movie(mostly, "Movie(title=\"Up\")"));
    rejects(&movie(mostly, "Movie(year=2009)"), &missing("title"), 10);

    // `NotRequired`, alone or inside a hint that says more.
    let marked = "class Movie(TypedDict):\n    title: str\n    year: NotRequired[int | None]";
    compiles(&movie(marked, "Movie(title=\"Up\")"));
    rejects(&movie(marked, "Movie(year=2009)"), &missing("title"), 10);
    compiles(&movie("class Movie(TypedDict):\n    title: str\n    year: Annotated[NotRequired[int], \"released\"]", "Movie(title=\"Up\")"));

    // `total` is a class's own: its base's keys keep theirs, both ways.
    let base = "class Named(TypedDict):\n    title: str\n\n\nclass Movie(Named, total=False):\n    year: int";
    compiles(&movie(base, "Movie(title=\"Up\")"));
    rejects(&movie(base, "Movie(year=2009)"), &missing("title"), 13);
    let base = "class Dated(TypedDict, total=False):\n    year: int\n\n\nclass Movie(Dated):\n    title: str";
    compiles(&movie(base, "Movie(title=\"Up\")"));
    rejects(&movie(base, "Movie(year=2009)"), &missing("title"), 13);

    // Only a TypedDict takes it.
    for class in ["class Movie(total=False):\n    title = \"Up\"", "class Movie(LookupError, total=False):\n    pass"] {
        rejects(&movie(class, "1"), "takes `total=False` only as a TypedDict", 4);
    }
}

#[test]
fn a_typed_dict_written_as_a_call_takes_any_key() {
    let order = |top: &str, body: &str| format!("from typing import NotRequired, Required, TypedDict\n\n{top}\n\n\ndef f(row: Order):\n    return {body}\n\n\n@component\ndef App():\n    return div(str(f({{}})))\n");
    let top = r#"Order = TypedDict("Order", {"id": int, "class": str, "unit-price": NotRequired[float]})"#;
    // A name a class can't have is a key like any other, and the TypedDict
    // itself is not in the output.
    let js = compiles(&order(top, "[row[\"class\"], row.get(\"unit-price\"), Order({\"id\": 1, \"unit-price\": 2.5})]"));
    let tight = tight(&js);
    assert!(tight.contains(r#"__rt.pyKey(row,"class")"#), "{js}");
    assert!(tight.contains(r#""unit-price":2.5"#), "{js}");
    assert!(!js.contains("Order ="), "{js}");

    // Its keys are checked as a class's are.
    let top = r#"Order = TypedDict("Order", {"id": int, "note": NotRequired[str]})"#;
    compiles(&order(top, "Order(id=1)"));
    rejects(&order(top, "Order(note=\"x\")"), "`Order(...)` is missing the key `id`", 7);
    rejects(&order(top, "Order(id=1, nope=2)"), "`Order` has no key `nope`: its keys are `id`, `note`", 7);
    let top = r#"Order = TypedDict("Order", {"id": Required[int], "note": str}, total=False)"#;
    compiles(&order(top, "Order(id=1)"));
    rejects(&order(top, "Order(note=\"x\")"), "`Order(...)` is missing the key `id`", 7);
    // A class may inherit from it.
    compiles(&order("Base = TypedDict(\"Base\", {\"unit-price\": float}, total=False)\n\n\nclass Order(Base):\n    id: int", "Order(id=1)"));

    // What it may not be.
    let line = |call: &str| order(&format!("Order = {call}"), "1");
    rejects(&line("TypedDict(\"Order\")"), "takes the class's name and a dict of its keys: `Order = TypedDict(\"Order\", {\"id\": int})`", 3);
    rejects(&line("TypedDict(\"Order\", id=int)"), "takes the class's name and a dict of its keys", 3);
    rejects(&line("TypedDict(\"Order\", [\"id\"])"), "takes the class's name and a dict of its keys", 3);
    rejects(&line("TypedDict(\"Odrer\", {\"id\": int})"), "first argument is the name it is given here, `\"Order\"`", 3);
    rejects(&line("TypedDict(\"Order\", {\"id\": int}, extra=1)"), "takes no keyword but `total=False`", 3);
    rejects(&line("TypedDict(\"Order\", {\"id\": int, \"id\": str})"), "names the key \"id\" twice", 3);
    rejects(&line("TypedDict(\"Order\", {\"id\": int, **more})"), "takes its keys as strs written out", 3);
    rejects(&line("TypedDict(\"Order\", {\"__proto__\": int})"), "cannot have a key named `__proto__`: JavaScript keeps that name", 3);
}

#[test]
fn with_calls_enter_then_exit_with_the_error() {
    let js = compiles(&with_classes(
        "class Timer:\n    def __enter__(self):\n        return self\n\n    def __exit__(self, exc_type, exc, tb):\n        return False\n\n\ndef f():\n    n = 0\n    with Timer() as t:\n        n += 1\n    return n",
    ));
    let tight = tight(&js);
    assert!(tight.contains("const__cm1=newTimer();t=__cm1.__enter__();let__failed1=false;try{n=__rt.pyAdd(n,1);}catch(__x1){__failed1=true;if(!__rt.truthy(__cm1.__exit__(__rt.pyErrorName(__x1),__rt.pyMessage(__x1),null)))throw__x1;}finally{if(!__failed1)__cm1.__exit__(null,null,null);}"), "{js}");
}

#[test]
fn a_function_changes_only_objects_it_made() {
    // Python would change the caller's object; spidder never changes a live
    // value in place.
    rejects(&with_classes("def f(s: Stack):\n    s.push(1)\n    return s"), "`s.push()` changes `s`, an object this function did not make", 36);
    // With no annotation, `push` is known to change by its name.
    rejects(&with_classes("def f(s):\n    s.push(1)\n    return s"), "(`x = Stack(...)`)", 36);
    rejects(&with_classes("def f(s):\n    s.x = 1\n    return s"), "`s.x = ...` changes `s`", 36);
    // A method may change `self.items` only if no caller holds that list.
    rejects(
        &with_classes("class Holder:\n    def __init__(self, items):\n        self.items = items\n\n    def add(self, x):\n        self.items.append(x)"),
        "a class gives `self.items` a value it may share with a caller",
        37,
    );
    rejects(
        &with_classes("@dataclass\nclass Bag:\n    items: list\n\n    def add(self, x):\n        self.items.append(x)"),
        "def __post_init__(self): self.items = list(self.items)",
        40,
    );
}

#[test]
fn a_subclass_is_judged_with_its_base() {
    // `items` is always a new list, given by the base's `__init__`, so the
    // subclass may change it in place.
    let sub = "class Loud(Stack):\n    def top(self):\n        self.items.append(0)\n        return self.items[-1]\n\n    def first(self):\n        return self.get(0)\n\n\n";
    compiles(&with_classes(&format!("{sub}def f():\n    s = Loud()\n    return s.top()")));
    // A `Stack` may be a `Loud`, whose `top` changes it.
    rejects(&with_classes(&format!("{sub}def f(s: Stack):\n    return s.top()")), "`s.top()` changes `s`", 45);
    // `caller` changes nothing itself, but calls the `top` a subclass
    // changes in.
    let indirect = "class Base:\n    def __init__(self):\n        self.items = []\n\n    def top(self):\n        return len(self.items)\n\n    def caller(self):\n        return self.top()\n\n\nclass Sub(Base):\n    def top(self):\n        self.items.append(1)\n        return len(self.items)\n\n\n";
    rejects(&with_classes(&format!("{indirect}def f(s: Sub):\n    return s.caller()")), "`s.caller()` changes `s`", 53);
    rejects(&with_classes(&format!("{indirect}def f(s):\n    return s.caller()")), "`s.caller()` changes `s`", 53);
    // A subclass that gives `items` a caller's list breaks the base's
    // `push`, which changes it in place.
    rejects(
        &with_classes("class Shared(Stack):\n    def __init__(self, items):\n        self.items = items"),
        "gives `self.items` a value it may share with a caller",
        37,
    );
}

#[test]
fn what_a_class_may_not_do() {
    rejects(&with_classes("def f():\n    return Shape()"), "`Shape` cannot be made: its abstract method `area`", 36);
    rejects(&with_classes("def f():\n    p = Point(1, 2)\n    p.x = 3\n    return p"), "`Point` is frozen", 37);
    rejects(&with_classes("def f():\n    return Stack().nope()"), "`Stack` has no method `nope`", 36);
    rejects(&with_classes("class Plain:\n    pass\n\n\ndef f():\n    raise Plain()"), "a class `Plain` is raised, but is not an error", 40);
    rejects(
        &with_classes("class B(Stack):\n    def push(self, x):\n        def inner():\n            super().push(x)\n\n        inner()"),
        "`super()` works in a method itself",
        38,
    );
    rejects(&with_classes("class Level(Enum):\n    LOW = 1\n\n\ndef f():\n    return Level.PINK"), "`Level` has no member `PINK`", 40);
    rejects(&with_classes("class Movie(TypedDict):\n    title: str\n    year: int\n\n\ndef f():\n    return Movie(title=\"x\")"), "is missing the key `year`", 41);
    rejects(
        &with_classes("class Movie(TypedDict):\n    title: str\n\n\ndef f():\n    return Movie(title=\"x\", extra=2)"),
        "`Movie` has no key `extra`",
        40,
    );
    rejects(
        &with_classes("@dataclass\nclass Bag:\n    items: list\n\n    def __init__(self):\n        self.items = []"),
        "makes its own `__init__`",
        36,
    );
    rejects(
        &with_classes("class Timer:\n    pass\n\n\ndef f():\n    with Timer():\n        return 1"),
        "needs `__enter__(self)` and `__exit__(self, exc_type, exc, tb)`",
        40,
    );
}

#[test]
fn raising_a_key_error_quotes_its_message() {
    // `str(KeyError("x"))` is `'x'`, quotes and all.
    let js = compiles(&with_classes("def f():\n    raise KeyError(\"x\")"));
    assert!(tight(&js).contains(r#"throw__rt.pyRaise("KeyError",__rt.pyRepr("x"));"#), "{js}");
}

#[test]
fn a_release_ships_the_class_runtime_only_for_classes() {
    let bundle = |source: &str| compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    // A date has hooks, but no class's: `len()` and `str()` stay as they were.
    let dated = bundle("from datetime import date\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(date(2024, 1, 31)), str(len([1])))\n");
    assert!(dated.contains("[RECORD].text(value,true)"), "{dated}");
    assert!(!dated.contains("PyObject") && !dated.contains("attrOf") && !dated.contains("__post_init__") && !dated.contains("<class"), "{dated}");
    let classy = bundle(&with_classes("def f():\n    return len(Stack([1]))").replace("div(\"x\")", "div(str(f()))"));
    assert!(classy.contains("class PyObject") && classy.contains("[RECORD].len(value)"), "{classy}");
    // A plain dataclass read as a value keeps `str()` of a class, and no more.
    let valued = bundle("from dataclasses import dataclass\nfrom spidder import component, p\n\n@dataclass\nclass Item:\n    name: str\n\n@component\ndef App():\n    return p(str(Item))\n");
    assert!(valued.contains("<class '") && !valued.contains("PyObject"), "{valued}");
}
