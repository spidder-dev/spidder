//! Test files: `def test_...()` functions compiled for `spidder test`.
//!
//! What a test does in a browser is checked by tests/browser/testing.html,
//! which runs tests/fixtures/testing in Chrome, Firefox and WebKit. These
//! check what is compiled, and the errors.

use std::path::{Path, PathBuf};
use std::process::Command;

use spidder_compiler::ir::{Definition, ModuleIR};
use spidder_compiler::{analyse, codegen, sourcemap};

/// Analyse `source` as a test file: its IR, or its first error's message.
fn tests(source: &str) -> Result<ModuleIR, String> {
    match analyse::analyse_test_module_partly(source, &[]) {
        Ok((analysis, errors)) if errors.is_empty() => Ok(analysis.ir),
        Ok((_, errors)) => Err(errors[0].kind.to_string()),
        Err(error) => Err(error.kind.to_string()),
    }
}

/// The JavaScript of a test file.
fn js(source: &str) -> String {
    sourcemap::strip(&codegen::emit(&tests(source).expect("should compile")))
}

/// The first error of a test file.
fn error(source: &str) -> String {
    tests(source).expect_err("should not compile")
}

const COUNTER: &str = r#"
from spidder import component, state, div, span, button
from spidder.testing import render, click

@component
def Counter(start: int = 0):
    count, set_count = state(start)
    return div(span(f"{count}", role="status"), button("+", on_click=lambda: set_count(count + 1)))
"#;

fn with_counter(test: &str) -> String {
    format!("{COUNTER}\n{test}")
}

#[test]
fn a_test_is_an_async_function_that_awaits_the_page() {
    let code = js(&with_counter(
        r#"
def test_counts_up():
    screen = render(Counter(start=1))
    click(screen.find(text="+"))
    assert screen.find(role="status").text == "2"
"#,
    ));
    assert!(code.contains("import * as __t from \"./testing.js\";"), "{code}");
    assert!(code.contains("export async function test_counts_up() {"), "{code}");
    assert!(code.contains("screen = (await __t.render(() => {"), "{code}");
    // Props are checked and passed as an app passes them.
    assert!(code.contains("Counter({ start: () => 1 })"), "{code}");
    assert!(code.contains("(await __t.click((await __t.find(screen, {\"text\": \"+\"}))));"), "{code}");
    // A read does not wait.
    assert!(code.contains("__t.read((await __t.find(screen, {\"role\": \"status\"})), \"text\")"), "{code}");
    // Each statement says where it is, for a failure's line.
    assert_eq!(code.matches("__t.at(").count(), 3, "{code}");
}

#[test]
fn assert_works_out_each_side_once_and_shows_both() {
    let code = js(&with_counter(
        r#"
def test_sides():
    screen = render(Counter())
    assert screen.find(role="status").text == "0", "starts at zero"
    assert screen.has(text="+")
"#,
    ));
    assert!(code.contains("const $left = __t.read("), "{code}");
    assert!(code.contains("const $right = \"0\";"), "{code}");
    assert!(code.contains("throw __t.failed(\"==\", $left, $right, __rt.str(\"starts at zero\"));"), "{code}");
    assert!(code.contains("if (!__rt.truthy($left)) throw __t.failed(null, $left, null, null);"), "{code}");
}

#[test]
fn and_or_wait_for_a_later_operand_only_if_reached() {
    let code = js(&with_counter(
        r#"
def test_either():
    screen = render(Counter())
    found = screen.find_all(text="+") or screen.find_all(text="-")
"#,
    ));
    // The second `find_all` runs only if the first found nothing.
    assert!(code.contains("(await __rt.or((await __t.findAll(screen, {\"text\": \"+\"})), async () => (await __t.findAll(screen, {\"text\": \"-\"}))))"), "{code}");
}

#[test]
fn a_comprehension_that_waits_runs_one_item_at_a_time() {
    let code = js(&with_counter(
        r#"
def test_items():
    screen = render(Counter())
    hrefs = [item.find(css="a").attr("href") for item in screen.find_all(role="listitem") if item.has(text="x")]
"#,
    ));
    assert!(code.contains("(await __t.comprehension("), "{code}");
    assert!(code.contains("async (item) => (await __t.has(item, {\"text\": \"x\"}))"), "{code}");
}

#[test]
fn a_test_can_be_plain_python() {
    let code = js(r#"
def money(cents):
    return f"${cents / 100:.2f}"

def test_money():
    assert money(150) == "$1.50"
"#);
    assert!(code.contains("export async function test_money() {"), "{code}");
    assert!(code.contains("export function money(cents) {"), "{code}");
}

#[test]
fn str_find_is_still_str_find() {
    let code = js(r#"
def test_find():
    assert "abc".find("b") == 1
"#);
    assert!(code.contains("__rt.pyFind(\"abc\", \"b\")"), "{code}");
}

#[test]
fn a_helper_named_test_in_an_app_stays_a_helper() {
    let (analysis, errors) = analyse::analyse_module_partly("def test_connection(url):\n    return url\n", &[]).unwrap();
    assert!(errors.is_empty());
    assert!(matches!(analysis.ir.definitions[0], Definition::Function { .. }));
    assert!(analysis.ir.tests().is_empty());
}

#[test]
fn test_files_are_named_as_pytest_names_them() {
    assert!(analyse::is_test_file("test_counter.py"));
    assert!(analyse::is_test_file("counter_test.py"));
    assert!(!analyse::is_test_file("counter.py"));
    assert!(!analyse::is_test_file("testing.py"));
    assert!(!analyse::is_test_file("test_counter.js"));
}

#[test]
fn spidder_server_is_for_the_server() {
    for (import, column) in [
        ("from spidder.server import table_page", 5),
        ("from spidder.server import table_page as page_of", 5),
        ("import os\nimport spidder.server", 17),
        ("import spidder.server as server", 7),
        ("from spidder import component, server", 31),
    ] {
        let source = format!("{import}\n\ndef helper():\n    return 1\n");
        for analysed in [analyse::analyse_module(&source, &[]), analyse::analyse_test_module_partly(&source, &[]).map(|(analysis, _)| analysis)] {
            let error = analysed.err().expect("should not compile");
            assert!(error.kind.to_string().contains("`spidder.server` runs on your server"), "{import}: {error}");
            assert!(error.kind.to_string().contains("get the data here with `fetch()`"), "{error}");
            assert_eq!(u32::from(error.offset), column, "{import}");
        }
    }
    // The project's own `server.py`, and the name anywhere else.
    for source in ["from server import size\n", "from .server import size\n", "from spidder import component\nserver = 1\n"] {
        assert!(!matches!(analyse::analyse_module(source, &[]), Err(error) if error.kind.to_string().contains("runs on your server")));
    }
}

#[test]
fn spidder_testing_is_for_test_files() {
    let source = "from spidder.testing import render\n\ndef helper():\n    return 1\n";
    let error = analyse::analyse_module(source, &[]).err().expect("should not compile");
    assert!(error.kind.to_string().contains("`spidder.testing` is for test files: name this file `test_*.py`"), "{error}");
}

#[test]
fn errors_say_what_a_test_can_do() {
    let cases = [
        ("from spidder.testing import screenshot\n\ndef test_x():\n    pass\n", "`spidder.testing` has no `screenshot`. It has: `render`, `click`"),
        (
            "from spidder.testing import click\n\nCLICKED = click(1)\n\ndef test_x():\n    pass\n",
            "`click` waits for the page, so it works in a test (`def test_...():`) or a function in a test file",
        ),
        ("def test_x(screen):\n    pass\n", "a test takes no parameters"),
        ("async def test_x():\n    pass\n", "a test is a plain `def`"),
        ("def test_x():\n    await wait(1)\n", "`await`: a test waits by itself, so call it without"),
        ("from spidder.testing import click\n\ndef test_x():\n    click()\n", "`click()` takes 1 argument, found 0"),
        ("from spidder.testing import check\n\ndef test_x():\n    check(1, True, False)\n", "`check()` takes 1 or 2 arguments, found 3"),
        ("from spidder.testing import click\n\ndef test_x():\n    click(el=1)\n", "`click()` takes no keyword arguments"),
    ];
    for (source, expected) in cases {
        let message = error(source);
        assert!(message.contains(expected), "{source}\n  gave: {message}\n  expected: {expected}");
    }
}

#[test]
fn find_says_what_it_looks_for() {
    let find = |call: &str| error(&with_counter(&format!("def test_x():\n    screen = render(Counter())\n    {call}\n")));
    assert!(find("screen.find(colour=\"red\")").contains("`.find()` has no `colour=`. It looks for `text=`, `role=` (with `name=`), `label=` or `css=`"));
    assert!(find("screen.find()").contains("`.find()` needs something to look for"));
    assert!(find("screen.find(name=\"Add\")").contains("`.find()` needs something to look for"));
    assert!(find("screen.find(text=\"Add\", name=\"Add\")").contains("takes `name=` with `role=`"));
    assert!(find("screen.find_all(\"Add\")").contains("`.find_all()` takes what to look for by name"));
    assert!(find("screen.find(text=\"x\").attr()").contains("`.attr()` takes the attribute's name"));
}

#[test]
fn a_lambda_cannot_wait() {
    let message = error(&with_counter(
        "def test_x():\n    screen = render(Counter())\n    items = sorted(screen.find_all(css=\"li\"), key=lambda i: i.find(css=\"b\").text)\n",
    ));
    assert!(message.contains("`find` waits for the page, which it cannot do inside a lambda"), "{message}");
}

#[test]
fn a_helper_that_waits_is_async_and_awaited() {
    let code = js(&with_counter(
        r#"
def plus(screen):
    return screen.find(text="+")

def press_plus(screen):
    click(plus(screen))

def double(x):
    return x * 2

def expect_two(value):
    assert value == 2

def test_x():
    screen = render(Counter())
    press_plus(screen)
    expect_two(double(1))
"#,
    ));
    assert!(code.contains("export async function plus(screen) {"), "{code}");
    // Waiting through another helper waits too.
    assert!(code.contains("export async function press_plus(screen) {"), "{code}");
    assert!(code.contains("(await __t.click((await plus(screen))));"), "{code}");
    assert!(code.contains("(await press_plus(screen));"), "{code}");
    // One that does not wait stays a plain function, called as one.
    assert!(code.contains("export function double(x) {"), "{code}");
    assert!(code.contains("export function expect_two(value) {"), "{code}");
    assert!(code.contains("expect_two(double(1));"), "{code}");
}

#[test]
fn a_helper_that_waits_is_called_where_it_can_wait() {
    let helper = "def plus(screen):\n    return screen.find(text=\"+\")\n\n";
    let cases = [
        ("PLUS = plus(1)\n", "`plus()` waits for the page, so it works in a test"),
        (
            "def test_x():\n    screen = render(Counter())\n    found = list(map(plus, [screen]))\n",
            "`plus()` waits for the page, which it cannot do inside a function given as a value",
        ),
        (
            "def test_x():\n    screen = render(Counter())\n    found = sorted([screen], key=lambda s: plus(s).text)\n",
            "`plus()` waits for the page, which it cannot do inside a lambda",
        ),
    ];
    for (source, expected) in cases {
        let message = error(&with_counter(&format!("{helper}{source}")));
        assert!(message.contains(expected), "{source}\n  gave: {message}\n  expected: {expected}");
    }
}

#[test]
fn mock_fetch_is_set_up_at_once_and_render_takes_a_path() {
    let code = js(&with_counter(
        r#"
from spidder.testing import mock_fetch, pick

def test_loads():
    todos = mock_fetch("/api/todos", json=[{"title": "Milk"}], status=201, method="POST")
    screen = render(Counter(), url="/users/42?tab=posts")
    pick(screen.find(label="Photos"), "a.png", "b.png", type="image/png")
    assert len(todos.requests) == 0
"#,
    ));
    // Nothing on the page moves when a mock is set up: it is not awaited.
    assert!(code.contains("todos = __t.mockFetch(\"/api/todos\", {\"json\": "), "{code}");
    assert!(code.contains("\"status\": 201, \"method\": \"POST\"});"), "{code}");
    assert!(code.contains("}, {\"url\": \"/users/42?tab=posts\"}));"), "{code}");
    assert!(code.contains("await __t.pick("), "{code}");
    assert!(code.contains("{\"type\": \"image/png\"}"), "{code}");
}

#[test]
fn mock_fetch_render_and_pick_say_what_they_take() {
    let cases = [
        ("from spidder.testing import mock_fetch\n\ndef test_x():\n    mock_fetch()\n", "`mock_fetch()` takes 1 argument, found 0"),
        (
            "from spidder.testing import mock_fetch\n\ndef test_x():\n    mock_fetch(\"/a\", body=1)\n",
            "`mock_fetch()` has no `body=`. It takes `json=`, `text=`, `status=`, `method=`, `delay=`, `pieces=`, `every=`, `cut_off=`",
        ),
        ("from spidder.testing import render\n\ndef test_x():\n    render(1, path=\"/\")\n", "`render()` has no `path=`. It takes `url=`"),
        ("from spidder.testing import pick\n\ndef test_x():\n    pick(1)\n", "`pick()` takes at least 2 arguments, found 1"),
    ];
    for (source, expected) in cases {
        let message = error(source);
        assert!(message.contains(expected), "{source}\n  gave: {message}\n  expected: {expected}");
    }
}

#[test]
fn fire_says_what_media_did_and_waits_for_the_page() {
    let code = js(r#"
from spidder import component, video
from spidder.testing import render, fire

@component
def Player():
    return video(src="/talk.mp4")

def test_plays():
    screen = render(Player())
    talk = screen.find(css="video")
    fire(talk, "loadedmetadata", duration=95)
    fire(talk, "ended")
    assert talk.paused and talk.current_time == 95
"#);
    assert!(code.contains("await __t.fire(talk, \"loadedmetadata\", {\"duration\": 95})"), "{code}");
    assert!(code.contains("await __t.fire(talk, \"ended\")"), "{code}");
    assert!(code.contains("__t.read(talk, \"paused\")"), "{code}");
    assert!(code.contains("__t.read(talk, \"current_time\")"), "{code}");

    let cases = [
        ("from spidder.testing import fire\n\ndef test_x():\n    fire(1)\n", "`fire()` takes 2 arguments, found 1"),
        (
            "from spidder.testing import fire\n\ndef test_x():\n    fire(1, \"load\", size=3)\n",
            "`fire()` has no `size=`. It takes `current_time=`, `duration=`, `volume=`, `muted=`, `playback_rate=`, `width=`, `height=`",
        ),
    ];
    for (source, expected) in cases {
        let message = error(source);
        assert!(message.contains(expected), "{source}\n  gave: {message}\n  expected: {expected}");
    }
}

const NAME_FORM: &str = r#"
from typing import Callable
from spidder import component, state, form, input, button
from spidder.testing import render, calls, wait

@component
def NameForm(on_save: Callable[[str], None], on_cancel: Callable[[], None]):
    name, set_name = state("")
    return form(input(value=name, on_input=set_name), button("Cancel", on_click=on_cancel), on_submit=lambda: on_save(name))
"#;

#[test]
fn calls_is_a_callback_a_test_gives_and_wait_moves_the_clock() {
    let code = js(&format!(
        "{NAME_FORM}\n{}",
        r#"
def test_saves():
    saved = calls()
    screen = render(NameForm(on_save=saved, on_cancel=saved))
    wait(3)
    assert saved.calls == [["Ada"]]
"#
    ));
    // A recorder is made at once; the clock moving is awaited, as the page
    // updates.
    assert!(code.contains("saved = __t.calls();"), "{code}");
    // Given as it is, whatever the prop's arity: it keeps any arguments.
    assert!(code.contains("NameForm({ on_save: saved, on_cancel: saved })"), "{code}");
    assert!(code.contains("(await __t.wait(3));"), "{code}");
    assert!(code.contains("__t.read(saved, \"calls\")"), "{code}");
}

#[test]
fn only_a_name_set_to_calls_is_a_callback() {
    let cases = [
        // Set to something else too: not only a recorder.
        "def test_x():\n    saved = calls()\n    saved = 1\n    render(NameForm(on_save=saved, on_cancel=saved))\n",
        "def test_x():\n    saved = 1\n    render(NameForm(on_save=saved, on_cancel=saved))\n",
    ];
    for test in cases {
        let message = error(&format!("{NAME_FORM}\n{test}"));
        assert!(message.contains("`saved = calls()`, then `on_save=saved`"), "{test}\n  gave: {message}");
    }
    let cases = [
        ("def test_x():\n    calls(1)\n", "`calls()` takes 0 arguments, found 1"),
        ("def test_x():\n    wait()\n", "`wait()` takes 1 argument, found 0"),
        ("def test_x():\n    wait(1, 2)\n", "`wait()` takes 1 argument, found 2"),
    ];
    for (test, expected) in cases {
        let message = error(&format!("{NAME_FORM}\n{test}"));
        assert!(message.contains(expected), "{test}\n  gave: {message}\n  expected: {expected}");
    }
}

#[test]
fn a_change_in_place_in_a_test_says_what_a_test_does_instead() {
    // A test has no setter to suggest: a callback's calls are what it wants.
    let message = error(&format!(
        "{NAME_FORM}\n{}",
        "def test_x():\n    saved = []\n    render(NameForm(on_save=lambda name: saved.append(name), on_cancel=lambda: None))\n"
    ));
    assert!(message.contains("not in a lambda or an expression"), "{message}");
    assert!(message.contains("`saved = calls()`, then read `saved.calls`"), "{message}");
    assert!(!message.contains("set_saved"), "{message}");
    // As a line of its own, a list the test made can change.
    js("def test_x():\n    names = []\n    names.append(\"a\")\n    assert names == [\"a\"]\n");
}

#[test]
fn render_checks_props_as_an_app_does() {
    let message = error(&with_counter("def test_x():\n    render(Counter(begin=1))\n"));
    assert!(message.contains("begin"), "{message}");
}

// --- The command ---------------------------------------------------------------

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-testing-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn spidder(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_spidder")).args(args).current_dir(dir).output().expect("run spidder")
}

#[test]
fn a_test_file_builds_with_the_test_runtime_and_an_app_without_it() {
    let dir = folder("build");
    std::fs::write(dir.join("counter.py"), COUNTER.replace("from spidder.testing import render, click\n", "")).unwrap();
    std::fs::write(
        dir.join("test_counter.py"),
        "from spidder.testing import render\nfrom counter import Counter\n\ndef test_renders():\n    assert render(Counter()).text == \"0+\"\n",
    )
    .unwrap();

    let built = spidder(&dir, &["test_counter.py", "--out-dir", "tests-out"]);
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    assert!(dir.join("tests-out/testing.js").is_file());
    assert!(dir.join("tests-out/test_counter.js").is_file());

    let app = spidder(&dir, &["counter.py", "--out-dir", "app-out"]);
    assert!(app.status.success(), "{}", String::from_utf8_lossy(&app.stderr));
    assert!(!dir.join("app-out/testing.js").exists(), "an app never gets the test runtime");

    let release = spidder(&dir, &["test_counter.py", "--out-dir", "release-out", "--release"]);
    assert!(!release.status.success());
    assert!(String::from_utf8_lossy(&release.stderr).contains("holds tests, which run with `spidder test`"));
}
