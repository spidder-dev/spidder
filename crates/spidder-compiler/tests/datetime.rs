//! `import datetime`: dates, times, timedeltas and timezones, compiled to the
//! runtime's records of them, with their class methods (`date.today()`),
//! their methods (`day.strftime(...)`), `timezone.utc`, and Python's
//! operators on them. What each gives is checked against CPython by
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
fn the_classes_their_class_methods_and_values_by_either_import() {
    let js = compiles(
        r#"import datetime
from datetime import date, datetime as moment, timedelta, timezone
from spidder import component, p

@component
def App():
    return p(
        str(date(2024, 1, 31)), str(moment(2024, 1, 31, 10, 30, tzinfo=timezone.utc)), str(timedelta(hours=36)),
        str(date.today()), str(moment.now(timezone.utc)), str(moment.strptime("31/01/2024", "%d/%m/%Y")),
        str(datetime.date.fromisoformat("2024-01-31")), str(datetime.datetime.now()), str(datetime.UTC),
    )
"#,
    );
    assert!(js.contains("__rt.pyDtDate(2024, 1, 31)"), "{js}");
    assert!(js.contains("__rt.pyDtDatetime(2024, 1, 31, 10, 30, 0, 0, __rt.pyDtUtc(), 0)"), "{js}");
    assert!(js.contains("__rt.pyDtTimedelta(0, 0, 0, 0, 0, 36, 0)"), "{js}");
    assert!(js.contains("__rt.pyDtToday()"), "{js}");
    assert!(js.contains("__rt.pyDtNow(__rt.pyDtUtc())"), "{js}");
    assert!(js.contains(r#"__rt.pyDtStrptime("31/01/2024", "%d/%m/%Y")"#), "{js}");
    assert!(js.contains(r#"__rt.pyDtDateFromisoformat("2024-01-31")"#), "{js}");
    assert!(js.contains("__rt.pyDtNow(null)"), "{js}");
    assert_eq!(js.matches("__rt.pyDtUtc()").count(), 3, "{js}");
}

#[test]
fn a_records_methods_attributes_and_format_spec_reach_it_at_run_time() {
    let js = compiles(
        r#"from datetime import date, timedelta
from spidder import component, state, button, div, p

@component
def App():
    day, set_day = state(date(2024, 1, 31))
    return div(
        p(day.strftime("%d %b"), day.isoformat(), str(day.replace(day=1)), str(day.replace(2025)), f"{day:%A}"),
        p(str(day.year), str((day - date(2024, 1, 1)).days), str(timedelta(days=2).total_seconds())),
        button("Next", on_click=lambda: set_day(day + timedelta(days=1))),
    )
"#,
    );
    assert!(js.contains(r#"__rt.pyMethod(day.get(), "strftime", ["%d %b"], ({}))"#), "{js}");
    assert!(js.contains(r#"__rt.pyMethod(day.get(), "isoformat", [], ({}))"#), "{js}");
    assert!(js.contains(r#"__rt.pyMethod(day.get(), "replace", [], ({"day": 1}))"#), "{js}");
    // One positional argument is not a str's replace: the date's own takes it.
    assert!(js.contains(r#"__rt.pyMethod(day.get(), "replace", [2025], ({}))"#), "{js}");
    assert!(js.contains(r#"__rt.pyFormat(day.get(), "%A", false)"#), "{js}");
    assert!(js.contains(r#"__rt.pyAttr(day.get(), "year")"#), "{js}");
    // Python's `-` and `+`, not JavaScript's, so a date takes part.
    assert!(js.contains("__rt.pySub(day.get(), __rt.pyDtDate(2024, 1, 1))"), "{js}");
    assert!(js.contains("set_day(__rt.pyAdd(day.get(), __rt.pyDtTimedelta(1, 0, 0, 0, 0, 0, 0)))"), "{js}");
}

#[test]
fn comparing_and_testing_a_date_is_pythons_not_javascripts() {
    let js = compiles(
        r#"from datetime import date, timedelta
from spidder import component, p

def soon(day, other):
    return day - other < timedelta(days=7) and bool(day - other) and day - other == other - day

@component
def App():
    return p(str(soon(date(2024, 1, 1), date(2024, 1, 2))))
"#,
    );
    // `day - other` is a timedelta, not a number: no JavaScript `<`, `==` or truthiness on it.
    assert!(js.contains("__rt.pyLt(__rt.pySub(day, other), __rt.pyDtTimedelta(7, 0, 0, 0, 0, 0, 0))"), "{js}");
    assert!(js.contains("__rt.eq(__rt.pySub(day, other), __rt.pySub(other, day))"), "{js}");
    // Nor on a date plus a timedelta, `abs()` of a timedelta, or `sum()` from one.
    let js = compiles(
        r#"from datetime import date, timedelta
from spidder import component, p

def checks(day, spans):
    return [day + timedelta(days=1) > day, abs(day - day) < timedelta(1), sum(spans, timedelta()) >= timedelta(0)]

@component
def App():
    return p(str(checks(date(2024, 1, 1), [timedelta(1)])))
"#,
    );
    assert!(js.contains("__rt.pyGt(__rt.pyAdd(day, __rt.pyDtTimedelta(1, 0, 0, 0, 0, 0, 0)), day)"), "{js}");
    assert!(js.contains("__rt.pyLt(__rt.pyAbs(__rt.pySub(day, day)), "), "{js}");
    assert!(js.contains("__rt.pyGe(__rt.pySum(spans, "), "{js}");
}

#[test]
fn a_mistake_is_a_compile_error_in_python_terms() {
    let check = |body: &str, wanted: &str| {
        let source = format!(
            "from datetime import date, timezone\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str({body}))\n"
        );
        let report = error(&source);
        assert!(report.contains(wanted), "{body}: {report}");
    };
    check("date.yesterday()", "`date.yesterday` from `datetime` is not supported yet");
    check("timezone.utc()", "`timezone.utc()` is a value, not a function: leave out the `()`");
    check("date.today", "`date.today` can only be called here. To pass it on, wrap it in a lambda: `lambda: date.today()`");
    check("date(2024, 1)", "`date()` needs `day`");
}

#[test]
fn an_app_that_does_not_use_datetime_keeps_none_of_it() {
    let bundle = |source: &str| compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    let plain = bundle("from spidder import component, state, p\n\n@component\ndef App():\n    n, set_n = state(1)\n    return p(str(n + 1), str([n] * 2))\n");
    assert!(!plain.contains("pyDt") && !plain.contains("dtStrftime") && !plain.contains("DtDate"), "{plain}");
    // Nor the checks in `+`, `str()` and the rest that hand a date to its hooks.
    assert!(!plain.contains("operate(") && !plain.contains("[RECORD].text"), "{plain}");
    let dated = bundle("from datetime import date\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(date(2024, 1, 31)))\n");
    assert!(dated.contains("function pyDtDate(") && !dated.contains("dtStrptime"), "{dated}");
    assert!(dated.contains("[RECORD].text(value,true)"), "{dated}");
}

#[test]
fn a_release_ships_only_the_methods_and_types_an_app_uses() {
    let bundle = |source: &str| compile_release(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    let app = |body: &str| format!("from datetime import date, timedelta\nfrom spidder import component, p\n\n@component\ndef App():\n    {body}\n");
    // Dates only: no datetime, time or timezone, and of the methods only isoformat.
    let dated = bundle(&app("return p(date.today().isoformat())"));
    assert!(dated.contains("\nisoformat:"), "{dated}");
    for left_out in ["strftime:", "weekday:", "replace:", "function dtStrftime", "const DtDatetime=", "const DtTime=", "const DtTimezone=", "\nformat:"] {
        assert!(!dated.contains(left_out), "{left_out} in {dated}");
    }
    // A format spec keeps the format hooks and strftime's code, not the method.
    let spec = bundle(&app("return p(f\"{date.today():%d %b}\")"));
    assert!(spec.contains("\nformat:") && spec.contains("function dtStrftime") && !spec.contains("strftime:"), "{spec}");
    // Calling strftime keeps it.
    let called = bundle(&app("return p(date.today().strftime(\"%d\"))"));
    assert!(called.contains("strftime:") && called.contains("function dtStrftime"), "{called}");
    // A method of several lines goes whole: a match's group().
    let matched = bundle(
        "import re\nfrom spidder import component, p\n\n@component\ndef App():\n    m = re.search(r\"(a)\", \"cat\")\n    return p(m.group(1) if m else \"\")\n",
    );
    assert!(matched.contains("group:") && !matched.contains("groupdict"), "{matched}");
    // A pattern's split, called as a str's, reaches the pattern's method by name.
    let split = bundle(
        "import re\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(str(re.compile(\",\").split(\"a,b\")))\n",
    );
    assert!(split.contains("split:(p,"), "{split}");
}
