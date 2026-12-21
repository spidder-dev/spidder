//! Dict keys that are not strs: ints, floats, bools, None, tuples and
//! frozen objects, kept as Python keeps them, `1`, `1.0` and `True` one key
//! and `1` and `"1"` two. What each form compiles to, and what a release
//! ships for it. What they answer is checked against CPython by
//! tests/helpers.mjs.

use spidder_compiler::{compile, compile_release};

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn release(source: &str) -> String {
    compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

/// A helper `f(xs)` whose body is `body` (indented four spaces), called by a
/// component.
fn helper(body: &str) -> String {
    let body: String = body.lines().map(|line| format!("    {line}\n")).collect();
    format!("from spidder import component, p\n\ndef f(xs):\n{body}\n@component\ndef E():\n    return p(str(f([1])))\n")
}

/// Compact: no spaces, so a test reads the shape, not the indentation.
fn tight(js: &str) -> String {
    js.split_whitespace().collect()
}

#[test]
fn a_literal_with_str_keys_is_still_an_object_literal() {
    let js = compiles(&helper("return {\"a\": 1, **xs}"));
    assert!(js.contains(r#"return ({"a": 1, ...xs});"#), "{js}");
}

#[test]
fn a_literal_with_any_other_key_is_built_at_run_time() {
    // Its parts in order: `[key, value]` pairs, and `[dict]`s to spread.
    let js = compiles(&helper("return {1: \"a\", (0, 0): \"x\", None: 0, **xs, xs[0]: True}"));
    assert!(
        tight(&js).contains(r#"return__rt.pyDictOf([1,"a"],[__rt.tuple([0,0]),"x"],[null,0],[xs],[__rt.pyItem(xs,0),true]);"#),
        "{js}"
    );
}

#[test]
fn a_literal_int_index_is_a_key_on_a_dict_and_a_position_on_a_list() {
    let js = compiles(&helper("d = {1: \"a\"}\nitems = [1, 2]\nreturn [d[1], items[0], (1, 2)[-1], xs[0]]"));
    // A local made a dict reads its key; one made a list, its position.
    assert!(tight(&js).contains("return[__rt.pyAt(d,1),__rt.pyPosition(items,0),__rt.pyPosition(__rt.tuple([1,2]),-1),__rt.pyItem(xs,0)];"), "{js}");
}

#[test]
fn a_split_is_indexed_as_a_list_unless_the_name_is_hidden_or_reset() {
    let js = compiles(&helper("parts = xs.split(\".\")\nreturn [parts[-1], [parts[0] for parts in xs]]"));
    // The comprehension's `parts` hides the helper's, and may be anything.
    assert!(tight(&js).contains("__rt.pyPosition(parts,-1),"), "{js}");
    assert!(tight(&js).contains("__rt.pyItem(parts,0)"), "{js}");
    // Set by `:=`, or by a function inside with `nonlocal`: anything.
    let js = compiles(&helper("rows = xs.split()\nif (rows := {0: 1}):\n    pass\nreturn rows[0]"));
    assert!(tight(&js).contains("__rt.pyItem(rows,0)"), "{js}");
    let js = compiles(&helper("rows = xs.split()\ndef reset():\n    nonlocal rows\n    rows = {0: 1}\nreset()\nreturn rows[0]"));
    assert!(tight(&js).contains("__rt.pyItem(rows,0)"), "{js}");
}

#[test]
fn the_files_a_handler_is_given_are_a_list() {
    let source = "from spidder import component, div, input, state\n\n@component\ndef E():\n    \
        name, set_name = state(\"\")\n    return div(\n        input(type=\"file\", on_change=lambda files: set_name(files[0][\"name\"])),\n        \
        on_drop=lambda dropped: set_name(dropped[0][\"name\"]),\n    )\n";
    let js = compiles(source);
    assert!(tight(&js).contains("__rt.pyKey(__rt.pyPosition(files,0),\"name\")"), "{js}");
    assert!(tight(&js).contains("__rt.pyKey(__rt.pyPosition(dropped,0),\"name\")"), "{js}");
}

#[test]
fn dict_fromkeys_and_comprehensions_take_any_key() {
    let js = compiles(&helper("return [dict.fromkeys(xs, 0), dict.fromkeys(xs), {x: x * x for x in xs}]"));
    let tight = tight(&js);
    assert!(tight.contains("__rt.pyDictFromkeys(xs,0)") && tight.contains("__rt.pyDictFromkeys(xs)"), "{js}");
    assert!(tight.contains("__rt.pyDictFrom("), "{js}");
    let err = compile(&helper("return dict.fromkeys(xs, value=0)")).expect_err("a keyword");
    assert!(err.to_string().contains("`dict.fromkeys()` with other than keys and a value"), "{err}");
}

#[test]
fn a_mapping_pattern_takes_any_literal_key() {
    let js = compiles(&helper("match xs:\n    case {1: one, None: n, **rest}:\n        return [one, n, rest]\nreturn None"));
    let tight = tight(&js);
    assert!(tight.contains("__rt.pyMatchMapping(__subject1,[1,null])"), "{js}");
    assert!(tight.contains("(one=__rt.pyAt(__subject1,1))") && tight.contains("__rt.pyMatchMappingRest(__subject1,[1,null])"), "{js}");
}

#[test]
fn a_release_reads_key_tables_only_when_it_can_make_one() {
    // No `d[k] = v`, Counter or literal with such a key: no dict can have a
    // key that is not a str, so `str()` and iteration are as they were.
    let plain = release("from spidder import component, state, p\n\n@component\ndef App():\n    d, set_d = state({\"a\": 1})\n    return p(str(d), str(list(d)), str(\"a\" in d))\n");
    assert!(!plain.contains("Symbol(\"keys\")") && !plain.contains("dictKeys") && !plain.contains("putItem"), "{plain}");
    // A dict literal with an int key can.
    let keyed = release("from spidder import component, p\n\n@component\ndef App():\n    return p(str({1: \"a\"}), str(list({2: \"b\"})))\n");
    assert!(keyed.contains("Symbol(\"keys\")") && keyed.contains("function putItem(") && keyed.contains("dictKeys(value)"), "{keyed}");
}
