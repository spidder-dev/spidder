//! Reading a picked file (`read_text`), and requests that retry (`retries=`)
//! or show their result before the answer (`optimistic=`): what each compiles
//! to, what is refused, and what a release ships for them. What they do in a
//! browser is checked by tests/browser/resilient.html.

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

/// A component whose body starts with `body`, showing `shown`.
fn app(body: &str, shown: &str) -> String {
    format!(
        "from spidder import component, state, fetch, post, put, read_text, div, p, button, input\n\n\
         @component\ndef App():\n    files, set_files = state([])\n    {body}\n    return div({shown})\n"
    )
}

#[test]
fn read_text_reads_the_picked_file_again_when_it_changes() {
    let js = compiles(&app("text, reading, error = read_text(files[0] if files else None)", "p(text or \"-\"), p(str(reading)), p(error or \"\")"));
    assert!(js.contains("__rt.readText(() => (__rt.truthy(files.get()) ? __rt.pyPosition(files.get(), 0) : null), text, reading, error, \"utf-8\");"), "{js}");
    // Three values, set by the runtime alone: no setters.
    assert!(js.contains("const text = __rt.signal(null);") && js.contains("const reading = __rt.signal(false);"), "{js}");
    let js = compiles(&app("text, reading, error = read_text(files[0], encoding=\"utf-8-sig\")", "p(text)"));
    assert!(js.contains("text, reading, error, \"utf-8-sig\")"), "{js}");
}

#[test]
fn read_text_is_written_one_way() {
    let err = fails(&app("text = read_text(files[0])", "p(text)"));
    assert!(err.contains("`text, reading, error = read_text(file)`"), "{err}");
    let err = fails(&app("text, reading, error, again = read_text(files[0])", "p(text)"));
    assert!(err.contains("gives three values"), "{err}");
    let err = fails(&app("text, reading, error = read_text()", "p(text)"));
    assert!(err.contains("takes one picked file"), "{err}");
    let err = fails(&app("text, reading, error = read_text(files[0], encoding=name)", "p(text)"));
    assert!(err.contains("`encoding=` as a string"), "{err}");
}

#[test]
fn an_app_may_name_its_own_read_text() {
    let source = "from spidder import component, p\n\ndef read_text(name):\n    return name.upper()\n\n\
                  @component\ndef App():\n    shout = read_text(\"hi\")\n    return p(shout)\n";
    let js = compiles(source);
    assert!(!js.contains("__rt.readText"), "{js}");
}

#[test]
fn retries_go_with_the_function_that_retries() {
    let js = compiles(&app(
        "users, loading, error = fetch(\"/api/users\", retries=3)\n    save, saving, save_error = post(\"/api/users\", retries=2, headers={\"X\": \"1\"})",
        "p(str(users))",
    ));
    assert!(js.contains("{ retries: () => 3, retrying: __rt.retrying }"), "{js}");
    assert!(js.contains("retries: () => 2, retrying: __rt.retrying }"), "{js}");
    let err = fails(&app("users, loading, error = fetch(\"/api/users\", retries=-1)", "p(str(users))"));
    assert!(err.contains("a whole number from 0 to 10"), "{err}");
    let err = fails(&app("users, loading, error = fetch(\"/api/users\", retries=50)", "p(str(users))"));
    assert!(err.contains("a whole number from 0 to 10"), "{err}");
    let err = fails(&app("users, loading, error = fetch(\"/api/users\", retry=3)", "p(str(users))"));
    assert!(err.contains("`headers=`, `credentials=`, `retries=` and `stream=`"), "{err}");
}

#[test]
fn a_streamed_answer_starts_empty_and_is_read_as_it_arrives() {
    let js = compiles(&app(
        "log, running, error = fetch(\"/api/log\", stream=\"text\")\n    ask, asking, ask_error, answer = post(\"/api/chat\", retries=1, stream=\"text\")",
        "p(log.upper()), p(answer)",
    ));
    assert!(js.contains("log, running, error, { reading: __rt.streamText, empty: \"\" })"), "{js}");
    assert!(js.contains("retrying: __rt.retrying, reading: __rt.streamText, empty: \"\" }"), "{js}");
    // A string from the start, never None; for records, a list.
    let lines = compiles(&app("steps, running, error = fetch(\"/api/import\", stream=\"jsonl\")", "p(str(len(steps))), [p(str(s[\"done\"])) for s in steps]"));
    assert!(lines.contains("{ reading: __rt.streamJsonl, empty: [] }"), "{lines}");
    assert!(lines.contains("const steps = __rt.signal([]);"), "{lines}");
    assert!(js.contains("const log = __rt.signal(\"\");") && js.contains("const answer = __rt.signal(\"\");"), "{js}");
    for name in ["put", "patch"] {
        compiles(&app(&format!("ask, asking, error = {name}(\"/api/x\", stream=\"text\")"), "p(\"\")").replace("fetch, post, put", "fetch, post, put, patch"));
    }
}

#[test]
fn stream_names_a_format_and_goes_where_an_answer_can_be_long() {
    let names = "`stream=\"text\"` for plain text, or `stream=\"jsonl\"` for one JSON value on each line";
    for value in ["True", "\"json\"", "\"\"", "kind"] {
        let err = fails(&app(&format!("log, running, error = fetch(\"/api/log\", stream={value})"), "p(log)"));
        assert!(err.contains(names), "{value}: {err}");
    }
    let err = fails(&app("ask, asking, error, answer, progress = post(\"/api/chat\", stream=\"text\")", "p(answer)"));
    assert!(err.contains("`stream=` can't go with a fifth name"), "{err}");
    let gone = "from spidder import component, delete, download, p\n\n@component\ndef App():\n    go, going, error = NAME(\"/x\", stream=\"text\")\n    return p(\"\")\n";
    for name in ["delete", "download"] {
        let err = fails(&gone.replace("NAME", name));
        assert!(err.contains(&format!("`{name}()` does not take `stream=`")), "{err}");
    }
}

#[test]
fn an_optimistic_update_is_recorded_so_it_can_be_put_back() {
    let js = compiles(&app(
        "items, set_items = state([])\n    add, adding, error = post(\"/api/items\", optimistic=lambda item: set_items(items + [item]))",
        "button(\"add\", on_click=lambda: add(\"x\"))",
    ));
    assert!(js.contains("optimistic: (item) =>"), "{js}");
    assert!(js.contains("recording: __rt.recordSets }"), "{js}");
    // A setter or a function of the body's own works too.
    let js = compiles(&app(
        "liked, set_liked = state(False)\n    like, liking, error = put(\"/api/like\", optimistic=set_liked)",
        "button(\"like\", on_click=lambda: like(True))",
    ));
    assert!(js.contains("optimistic: set_liked, recording: __rt.recordSets"), "{js}");
    let err = fails(&app("users, loading, error = fetch(\"/api/users\", optimistic=set_files)", "p(str(users))"));
    assert!(err.contains("`fetch()` does not take `optimistic=`"), "{err}");
    let err = fails(&app("add, adding, error = post(\"/api/items\", optimistic=3)", "p(\"\")"));
    assert!(err.contains("`optimistic=` takes a function"), "{err}");
}

#[test]
fn a_release_ships_each_only_when_asked_for() {
    let plain = release(&app("users, loading, error = fetch(\"/api/users\")\n    add, adding, add_error = post(\"/api/users\")", "p(str(users))"));
    for name in ["function retrying(", "function recordSets(", "function readText(", "function streamText(", "function streamJsonl(", "function readPieces(", "RETRY_STATUSES", "TEXT_ENCODINGS"] {
        assert!(!plain.contains(name), "a plain app ships {name}");
    }
    let asked = release(&app(
        "text, reading, read_error = read_text(files[0] if files else None)\n    \
         users, loading, error = fetch(\"/api/users\", retries=1)\n    \
         add, adding, add_error = post(\"/api/users\", optimistic=lambda: set_files([]), stream=\"text\")",
        "p(str(users)), p(text or \"\")",
    ));
    for name in ["function retrying(", "function recordSets(", "function readText(", "function streamText(", "RETRY_STATUSES=", "TEXT_ENCODINGS="] {
        assert!(asked.contains(name), "an app that asks ships {name}");
    }
    // Each format ships on its own.
    assert!(!asked.contains("function streamJsonl("), "an app that streams text ships the reader of JSON Lines");
    let lines = release(&app("steps, running, error = fetch(\"/api/import\", stream=\"jsonl\")", "p(str(len(steps)))"));
    assert!(lines.contains("function streamJsonl(") && !lines.contains("function streamText("));
}
