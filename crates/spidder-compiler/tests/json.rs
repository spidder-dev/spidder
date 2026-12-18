//! `import json`: `dumps` and `loads`, compiled to the runtime's copies of
//! CPython's encoder and decoder, with `json.JSONDecodeError` caught by
//! `except`. What they write and read is checked against CPython by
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
fn dumps_takes_its_options_by_name_with_pythons_defaults() {
    let js = compiles(
        r#"import json
from json import dumps
from spidder import component, state, p

@component
def App():
    data, set_data = state({"a": [1, 2]})
    return p(
        dumps(data),
        json.dumps(data, indent=2, sort_keys=True),
        json.dumps(data, ensure_ascii=False, separators=(",", ":")),
        json.dumps(data, allow_nan=False, skipkeys=True),
    )
"#,
    );
    // obj, skipkeys, ensure_ascii, allow_nan, indent, separators, sort_keys.
    assert!(js.contains("__rt.pyJsonDumps(data.get(), false, true, true, null, null, false)"), "{js}");
    assert!(js.contains("__rt.pyJsonDumps(data.get(), false, true, true, 2, null, true)"), "{js}");
    assert!(js.contains(r#"__rt.pyJsonDumps(data.get(), false, false, true, null, __rt.tuple([",", ":"]), false)"#), "{js}");
    assert!(js.contains("__rt.pyJsonDumps(data.get(), true, true, false, null, null, false)"), "{js}");
}

#[test]
fn json_decode_error_is_caught_by_either_name_or_as_a_value_error() {
    let js = compiles(
        r#"import json
from json import JSONDecodeError, loads
from spidder import component, p

def one(text):
    try:
        return json.loads(text)
    except json.JSONDecodeError as e:
        return str(e)

def two(text):
    try:
        return loads(text)
    except (JSONDecodeError, TypeError):
        return None

def three(text):
    try:
        return loads(text)
    except ValueError:
        return None

@component
def App():
    return p(str(one("[")), str(two("[")), str(three("[")))
"#,
    );
    assert_eq!(js.matches("__rt.pyJsonLoads(text)").count(), 3, "{js}");
    assert!(js.contains(r#"pyCatches(__e1, ["JSONDecodeError"])"#), "{js}");
    assert!(js.contains(r#"pyCatches(__e1, ["JSONDecodeError", "TypeError"])"#), "{js}");
    assert!(js.contains(r#"pyCatches(__e1, ["ValueError"])"#), "{js}");
}

#[test]
fn a_mistake_is_a_compile_error_in_python_terms() {
    let check = |body: &str, wanted: &str| {
        let source = format!("import json\nfrom spidder import component, p\n\n@component\ndef App():\n    return p({body})\n");
        let report = error(&source);
        assert!(report.contains(wanted), "{body}: {report}");
    };
    check("json.dumps({}, 2)", "`dumps()` takes 1 argument(s) by position, found 2: give the rest (`skipkeys=`");
    check("json.dumps({}, default=str)", "`dumps()` has no argument `default` that spidder compiles");
    check("json.load(1)", "`load` from `json` is not supported yet. From `json`, spidder compiles `dumps`, `loads`, `JSONDecodeError`");
    check("str(json.JSONDecodeError)", "`json.JSONDecodeError` is an error to catch: name it in an `except json.JSONDecodeError:`");
}

#[test]
fn an_app_that_does_not_use_json_keeps_none_of_it() {
    let bundle = |source: &str| compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    let plain = bundle("from spidder import component, p\n\n@component\ndef App():\n    return p(\"hi\")\n");
    assert!(!plain.contains("pyJson") && !plain.contains("jsonString"), "{plain}");
    let writer = bundle("import json\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(json.dumps([1]))\n");
    // The encoder, not the decoder.
    assert!(writer.contains("function pyJsonDumps(") && !writer.contains("pyJsonLoads"), "{writer}");
}
