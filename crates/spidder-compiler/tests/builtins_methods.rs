//! More of Python's builtins and str, list and dict methods: what each
//! compiles to, the keyword arguments they take, the names an app may
//! already use for its own functions, and the errors for what is still
//! out of reach. What each one answers is checked against CPython by
//! tests/python-semantics.mjs and tests/helpers.mjs.

use spidder_compiler::compile;

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

fn app(view: &str) -> String {
    format!(
        r#"from spidder import component, state, div, p

@component
def App():
    text, set_text = state("a,b")
    n, set_n = state(255)
    words, set_words = state(["pear", "fig"])
    return {view}
"#
    )
}

#[test]
fn str_methods_reach_the_runtime() {
    let js = compiles(&app(
        r#"div(p(text.rfind(",")), p(text.partition(",")), p(text.center(9, "*")), p(text.count("a")),
        p(text.removeprefix("a")), p(text.splitlines()), p(text.isalpha()), p(text.casefold()),
        p(text.find(",", 1)), p(text.rsplit(",", 1)), p(text.index("b")))"#,
    ));
    for call in [
        r#"__rt.pyRfind(text.get(),",")"#,
        r#"__rt.pyPartition(text.get(),",")"#,
        r#"__rt.pyCenter(text.get(),9,"*")"#,
        r#"__rt.pyCount(text.get(),"a")"#,
        r#"__rt.pyRemoveprefix(text.get(),"a")"#,
        "__rt.pySplitlines(text.get())",
        "__rt.pyIsalpha(text.get())",
        "__rt.pyCasefold(text.get())",
        r#"__rt.pyFind(text.get(),",",1)"#,
        r#"__rt.pyRsplit(text.get(),",",1)"#,
        r#"__rt.pyIndex(text.get(),"b")"#,
    ] {
        assert!(js.replace(' ', "").contains(call), "{call} missing in {js}");
    }
}

#[test]
fn str_format_takes_positions_and_names() {
    let js = compiles(&app(r#"p("{} has {n:>4}".format(text, n=n))"#));
    assert!(js.replace(' ', "").contains(r#"__rt.pyStrFormat("{}has{n:>4}",[text.get()],({"n":n.get()}))"#), "{js}");
}

#[test]
fn builtins_reach_the_runtime() {
    let js = compiles(&app(
        r#"div(p(hex(n)), p(oct(n)), p(bin(n)), p(divmod(n, 16)), p(chr(n)), p(ord(text)), p(pow(n, 2, 7)),
        p(repr(text)), p(format(n, "05d")))"#,
    ));
    for call in [
        "__rt.pyHex(n.get())",
        "__rt.pyOct(n.get())",
        "__rt.pyBin(n.get())",
        "__rt.pyDivmod(n.get(),16)",
        "__rt.pyChr(n.get())",
        "__rt.pyOrd(text.get())",
        "__rt.pyPowMod(n.get(),2,7)",
        "__rt.pyRepr(text.get())",
        r#"__rt.pyFormatBuiltin(n.get(),"05d")"#,
    ] {
        assert!(js.replace(' ', "").contains(call), "{call} missing in {js}");
    }
}

#[test]
fn keyword_arguments_take_their_places() {
    let js = compiles(&app(
        r#"div(p(round(number=n, ndigits=1)), p(sum(words, start="")), p(text.split(maxsplit=1)),
        p(text.splitlines(keepends=True)))"#,
    ));
    let js = js.replace(' ', "");
    assert!(js.contains("__rt.pyRound(n.get(),1)"), "{js}");
    assert!(js.contains(r#"__rt.pySum(words.get(),"")"#), "{js}");
    // `sep` left out is None.
    assert!(js.contains("__rt.pySplit(text.get(),null,1)"), "{js}");
    assert!(js.contains("__rt.pySplitlines(text.get(),true)"), "{js}");
}

#[test]
fn a_wrong_keyword_says_which_ones_there_are() {
    let report = error(&app("p(round(n, digits=1))"));
    assert!(report.contains("`round()` takes no keyword argument `digits` (it takes: number, ndigits)"), "{report}");
    assert!(report.contains("ndigits"), "{report}");
    let report = error(&app("p(round(n, 1, ndigits=1))"));
    assert!(report.contains("ndigits"), "{report}");
}

#[test]
fn min_max_and_sorted_take_key_functions() {
    let js = compiles(&app(
        r#"div(p(max(words, key=len)), p(min(words, key=len, default="")), p(sorted(words, key=len)[0]),
        p(max(words, key=lambda w: w[-1])))"#,
    ));
    let js = js.replace(' ', "");
    assert!(js.contains("__rt.pyMaxBy("), "{js}");
    assert!(js.contains("__rt.pyMinBy("), "{js}");
    assert!(js.contains(r#"true,"")"#), "the default is passed: {js}");
    let report = error(&app("p(sorted(words, key=5))"));
    assert!(report.contains("key"), "{report}");
}

#[test]
fn dict_and_print() {
    let js = compiles(
        r#"from spidder import component, state, p

def shown(n):
    print("n is", n, sep=": ")
    return dict(a=1, b=n)["b"]

@component
def App():
    n, set_n = state(1)
    return p(shown(n))
"#,
    );
    let js = js.replace(' ', "");
    // Keywords only: a dict literal, no call.
    assert!(!js.contains("pyDict("), "{js}");
    assert!(js.contains(r#"__rt.pyPrint(["nis",n],":")"#), "{js}");
    let js = compiles(&app(r#"p(dict([("a", 1)], b=2)["b"])"#));
    assert!(js.replace(' ', "").contains("__rt.pyDict("), "{js}");
}

#[test]
fn an_apps_own_function_wins_over_a_new_builtin() {
    // `hex` and `print` were free names before spidder compiled
    // them: an app that defines its own keeps calling it.
    let js = compiles(
        r##"from spidder import component, state, div, p

def hex(color):
    return "#" + color

def print(value):
    return value

@component
def App():
    return div(p(hex("fff")), p(print("hi")), p(", ".join(map(hex, ["a"]))))
"##,
    );
    assert!(!js.contains("pyHex"), "{js}");
    assert!(!js.contains("pyPrint"), "{js}");
    assert!(js.contains(r#"hex("fff")"#), "{js}");
}

#[test]
fn a_helper_changes_its_own_list_and_dict_and_uses_what_they_give() {
    let js = compiles(
        r#"from spidder import component, p

def take(words):
    out = list(words)
    first = out.pop(0)
    out.sort(key=len, reverse=True)
    back = out.copy()
    back.reverse()
    d = {"a": 1}
    gone = d.pop("a")
    d.pop("z", None)
    d.setdefault("b", 2)
    return [first, back, gone, d.popitem()]

@component
def App():
    return p(str(take(["a", "bb"])))
"#,
    );
    let js = js.replace(' ', "");
    assert!(js.contains("__rt.pyPop(out,0)"), "{js}");
    assert!(js.contains("__rt.pySortInPlace(out,len,true)") || js.contains("__rt.pySortInPlace(out,"), "{js}");
    assert!(js.contains("__rt.pyReverseInPlace(back)"), "{js}");
    assert!(js.contains(r#"__rt.pyDictPop(d,"a")"#), "{js}");
    assert!(js.contains(r#"__rt.pyDictPop(d,"z",null)"#), "{js}");
    assert!(js.contains(r#"__rt.pySetdefault(d,"b",2)"#), "{js}");
    assert!(js.contains("__rt.pyPopitem(d)"), "{js}");
}

#[test]
fn a_change_that_gives_none_is_not_a_value() {
    let report = error(
        r#"from spidder import component, p

def add(item):
    out = []
    copy = out.append(item)
    return copy

@component
def App():
    return p(str(add(1)))
"#,
    );
    assert!(report.contains("out.append"), "{report}");
    assert!(report.contains("None"), "{report}");
}

#[test]
fn a_helper_still_may_not_change_what_it_was_given() {
    let report = error(
        r#"from spidder import component, p

def first(items):
    return items.pop(0)

@component
def App():
    return p(str(first([1])))
"#,
    );
    assert!(report.contains("which this function did not make"), "{report}");
    assert!(report.contains("list(items)"), "{report}");
}

#[test]
fn builtins_still_out_of_reach_say_so() {
    let report = error(&app("p(callable(text))"));
    assert!(report.contains("callable"), "{report}");
}

#[test]
fn an_unknown_name_in_a_helper_says_function() {
    let report = error(
        r#"from spidder import component, p

def total(items):
    return len(itmes)

@component
def App():
    return p(str(total([1])))
"#,
    );
    assert!(report.contains("`itmes` is not defined in this function"), "{report}");
    assert!(report.contains("items"), "a suggestion: {report}");
}

#[test]
fn a_builtin_called_wrongly_says_what_it_takes() {
    for (view, says) in [
        ("div(str(len(words, 2)))", "`len()` takes 1 argument(s), found 2"),
        ("div(str(len()))", "`len()` takes 1 argument(s), found 0"),
        ("div(str(len(x=words)))", "`len()` takes no keyword argument `x`"),
        ("div(str(reversed(words, 1)))", "`reversed()` takes 1 argument(s), found 2"),
        ("div(str(list(words, 1)))", "`list()` takes 0 to 1 arguments, found 2"),
        ("div(str(sorted(words, 1, 2)))", "`sorted()` takes a list, and optionally `key=lambda x: ...` and `reverse=`"),
        ("div(str(sorted()))", "`sorted()` takes a list, and optionally `key=lambda x: ...` and `reverse=`"),
    ] {
        let report = error(&app(view));
        assert!(report.contains(says), "{view}: {report}");
        assert!(!report.contains("is not supported"), "{view}: {report}");
    }
}

#[test]
fn list_of_nothing_is_an_empty_list() {
    let js = compiles(&app(r#"div(str(len(list())), on_click=lambda: set_words(list()))"#));
    assert!(js.replace(' ', "").contains("set_words([])"), "{js}");
}

/// `pop` takes an item by its place, not by its value. Each fix the error
/// gives compiles, with the names it leaves to the reader filled in.
#[test]
fn pop_on_state_says_how_to_leave_that_item_out() {
    // `handler` is a line of `change()`, `body` a line of the component's.
    let source = |handler: &str, body: &str| {
        format!(
            r#"from spidder import component, state, button

SIZES = [1, 2]
PRICES = {{"a": 1}}

@component
def App():
    words, set_words = state(["pear", "fig"])
    totals, set_totals = state({{"a": 1}})
    index, set_index = state(1)
    key, set_key = state("a")

    def change():
        {handler}
        set_index(0)

    {body}
    return button("Go", on_click=change)
"#
        )
    };
    for (line, fix) in [
        ("words.pop()", "set_words(words[:-1])"),
        ("words.pop(0)", "set_words(words[1:])"),
        ("words.pop(index)", "set_words([x for i, x in enumerate(words) if i != index])"),
        ("totals.pop(key)", "set_totals({k: v for k, v in totals.items() if k != key})"),
    ] {
        let report = error(&source(line, ""));
        assert!(report.contains(&format!("`{fix}`")), "{line}: {report}");
        compiles(&source(fix, ""));
    }
    for (line, fix) in [
        ("SIZES.pop()", "sizes = SIZES[:-1]"),
        ("PRICES.pop(key)", "prices = {k: v for k, v in PRICES.items() if k != key}"),
    ] {
        let report = error(&source("set_index(1)", line));
        assert!(report.contains(&format!("`{fix}`")), "{line}: {report}");
        compiles(&source("set_index(1)", fix));
    }
}

/// A page with a list, a dict and a set in each place a value can be: state,
/// a constant and a function's parameter. `handler`, `body` and `helper` are
/// a line each.
fn kinds(handler: &str, body: &str, helper: &str) -> String {
    format!(
        r#"from spidder import component, state, button

LIST = [1, 2, 3]
DICT = {{"a": 1}}
SET = {{"x", "y"}}

def change_it(rows: list, prices: dict[str, int], tags: set, untyped, key):
    {helper}
    return 1

@component
def App():
    items, set_items = state([1, 2, 3])
    totals, set_totals = state({{"a": 1}})
    marks, set_marks = state({{"x", "y"}})
    index, set_index = state(1)

    def change():
        {handler}
        set_index(0)

    {body}
    return button("Go", on_click=change)
"#
    )
}

/// What the error says to write leaves what Python's own change leaves: a
/// dict stays a dict, a set stays a set, and a place counted from the end
/// is one `enumerate` gives. Each compiles, its blanks filled in.
#[test]
fn the_new_value_an_error_suggests_is_of_the_same_kind() {
    let filled = |fix: &str| fix.replace("item}", "\"x\"}").replace("more", "{\"z\"}").replace("value", "2").replace("!= key", "!= \"a\"");
    // The change, and the value to write, with `_` for the name.
    for (change, new) in [
        ("list.pop(-1)", "_[:-1]"),
        ("list.pop(-2)", "[x for i, x in enumerate(_) if i != len(_) - 2]"),
        ("list.clear()", "[]"),
        ("dict.pop(\"a\")", "{k: v for k, v in _.items() if k != key}"),
        ("dict.update(b=2)", "{**_, \"key\": value}"),
        ("dict.setdefault(\"b\", 2)", "{\"key\": value, **_}"),
        ("dict.clear()", "{}"),
        ("set.pop()", "_ - {item}"),
        ("set.remove(\"x\")", "_ - {item}"),
        ("set.discard(\"x\")", "_ - {item}"),
        ("set.update({\"z\"})", "_ | more"),
        ("set.clear()", "set()"),
    ] {
        let (kind, method) = change.split_once('.').expect("a kind and a method");
        let (state, constant, mine) = match kind {
            "list" => ("items", "LIST", "list"),
            "dict" => ("totals", "DICT", "dict"),
            _ => ("marks", "SET", "set"),
        };
        let fix = format!("set_{state}({})", new.replace('_', state));
        let report = error(&kinds(&format!("{state}.{method}"), "", "pass"));
        assert!(report.contains(&format!("`{fix}`")), "{state}.{method}: {report}");
        compiles(&kinds(&filled(&fix), "", "pass"));

        let fix = format!("{mine} = {}", new.replace('_', constant));
        let report = error(&kinds("set_index(1)", &format!("{constant}.{method}"), "pass"));
        assert!(report.contains(&format!("`{fix}`")), "{constant}.{method}: {report}");
        compiles(&kinds("set_index(1)", &filled(&fix.replacen(mine, "mine", 1)), "pass"));
    }
}

#[test]
fn the_copy_an_error_suggests_is_of_the_same_kind() {
    for (line, copy) in [
        // The type a parameter is given, or a constant's value.
        ("rows.pop()", "`mine = list(rows)`"),
        ("prices.pop(\"a\")", "`mine = {**prices}`"),
        ("prices.clear()", "`mine = {**prices}`"),
        ("gone = prices.pop(\"a\")", "`mine = {**prices}`"),
        ("prices[\"a\"] = 2", "`mine = {**prices}`"),
        ("tags.remove(\"x\")", "`mine = set(tags)`"),
        ("tags.update({\"z\"})", "`mine = set(tags)`"),
        ("DICT.setdefault(\"b\", 2)", "`mine = {**DICT}`"),
        ("SET.clear()", "`mine = set(SET)`"),
        // A function inside has parameters of its own.
        ("def inner(rows: dict):\n        rows.clear()\n    inner({})", "`mine = {**rows}`"),
        // Without a type, what the call says.
        ("untyped.pop()", "`mine = list(untyped)`"),
        ("untyped.pop(\"a\")", "`mine = {**untyped}`"),
        ("untyped.pop(key, None)", "`mine = {**untyped}`"),
        ("untyped.pop(key)", "`mine = list(untyped)` or `mine = {**untyped}`"),
    ] {
        let report = error(&kinds("set_index(1)", "", line));
        assert!(report.contains(copy), "{line}: {report}");
    }
}
