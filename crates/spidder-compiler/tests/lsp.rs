//! `spidder lsp`, driven as an editor drives it: open a file, type, ask
//! for a quick fix, close it.
#![cfg(unix)]

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

/// A throwaway app holding `files`, with a `pyproject.toml`.
fn app(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-lsp-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("pyproject.toml"), "[project]\nname = \"x\"\n\n[tool.spidder]\nentry = \"app.py\"\n").unwrap();
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::canonicalize(dir).unwrap()
}

fn uri(path: &Path) -> String {
    format!("file://{}", path.display())
}

/// An editor talking to `spidder lsp`.
struct Editor {
    child: Child,
    stdin: ChildStdin,
    messages: Receiver<Value>,
    /// Notifications read while waiting for something else.
    waiting: Vec<Value>,
    next_id: i64,
}

impl Editor {
    fn start(capabilities: Value) -> (Editor, Value) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_spidder"))
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("start spidder lsp");
        let stdin = child.stdin.take().unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let (sender, messages) = channel();
        std::thread::spawn(move || {
            loop {
                let mut length = 0;
                loop {
                    let mut line = String::new();
                    if stdout.read_line(&mut line).unwrap_or(0) == 0 {
                        return;
                    }
                    let line = line.trim();
                    if line.is_empty() {
                        break;
                    }
                    if let Some(value) = line.strip_prefix("Content-Length: ") {
                        length = value.parse().unwrap();
                    }
                }
                let mut body = vec![0; length];
                stdout.read_exact(&mut body).unwrap();
                if sender.send(serde_json::from_slice(&body).unwrap()).is_err() {
                    return;
                }
            }
        });
        let mut editor = Editor { child, stdin, messages, waiting: Vec::new(), next_id: 0 };
        let initialized = editor.request("initialize", json!({ "processId": null, "capabilities": capabilities }));
        editor.notify("initialized", json!({}));
        (editor, initialized)
    }

    fn send(&mut self, message: Value) {
        let body = message.to_string();
        write!(self.stdin, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        self.stdin.flush().unwrap();
    }

    fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    fn receive(&mut self) -> Value {
        self.messages.recv_timeout(Duration::from_secs(10)).expect("an answer from spidder lsp")
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let message = self.receive();
            if message["id"] == id && message.get("method").is_none() {
                return message;
            }
            // A request from the server (registering its file watchers) needs no answer here.
            if message.get("id").is_none() {
                self.waiting.push(message);
            }
        }
    }

    /// The next diagnostics shown for `file`.
    fn diagnostics(&mut self, file: &Path) -> Vec<Value> {
        let uri = uri(file);
        let shown = |message: &Value| {
            message["method"] == "textDocument/publishDiagnostics" && message["params"]["uri"] == uri.as_str()
        };
        if let Some(index) = self.waiting.iter().position(shown) {
            return self.waiting.remove(index)["params"]["diagnostics"].as_array().unwrap().clone();
        }
        loop {
            let message = self.receive();
            if shown(&message) {
                return message["params"]["diagnostics"].as_array().unwrap().clone();
            }
            self.waiting.push(message);
        }
    }

    fn open(&mut self, file: &Path, text: &str) {
        let document = json!({ "uri": uri(file), "languageId": "python", "version": 1, "text": text });
        self.notify("textDocument/didOpen", json!({ "textDocument": document }));
    }

    fn change(&mut self, file: &Path, text: &str) {
        let params = json!({ "textDocument": { "uri": uri(file), "version": 2 }, "contentChanges": [{ "text": text }] });
        self.notify("textDocument/didChange", params);
    }

    /// Shut down as an editor does, and what the server logged.
    fn stop(mut self) -> String {
        let answer = self.request("shutdown", Value::Null);
        assert_eq!(answer["result"], Value::Null, "{answer}");
        self.notify("exit", Value::Null);
        let status = self.child.wait().unwrap();
        assert!(status.success(), "{status}");
        let mut log = String::new();
        self.child.stderr.take().unwrap().read_to_string(&mut log).unwrap();
        log
    }
}

const APP: &str = r#"from spidder import component, state, div, button
from parts import Card

@component
def App():
    count, set_count = state(0)
    return div(Card(title="🕷"), button(f"{count}", on_click=lambda: set_count(count + 1)))
"#;

const PARTS: &str = r#"from spidder import component, div

@component
def Card(title: str):
    return div(title)
"#;

#[test]
fn an_unsaved_typo_is_shown_with_a_fix_and_cleared_when_fixed() {
    let dir = app("typo", &[("app.py", APP), ("parts.py", PARTS)]);
    let file = dir.join("app.py");
    let (mut editor, initialized) = Editor::start(json!({}));
    assert_eq!(initialized["result"]["capabilities"]["positionEncoding"], "utf-16");
    assert_eq!(initialized["result"]["serverInfo"]["name"], "spidder");

    // Opening a file with no problems shows none, so nothing is sent.
    editor.open(&file, APP);
    let typo = APP.replace("f\"{count}\"", "f\"{coutn}\"");
    editor.change(&file, &typo);
    let shown = editor.diagnostics(&file);
    assert_eq!(shown.len(), 1, "{shown:?}");
    let problem = &shown[0];
    assert_eq!(problem["code"], "unknown-name");
    assert_eq!(problem["source"], "spidder");
    assert_eq!(problem["severity"], 1);
    // Line 7, counted from 0, in UTF-16 units: the 🕷 before it is two.
    let line = typo.lines().nth(6).unwrap();
    let before = &line[..line.find("coutn").unwrap()];
    let character = before.encode_utf16().count();
    assert_eq!(problem["range"], json!({ "start": { "line": 6, "character": character }, "end": { "line": 6, "character": character + 5 } }));
    assert_eq!(problem["data"], json!({ "suggestion": "count", "word": "coutn" }));

    let actions = editor.request(
        "textDocument/codeAction",
        json!({ "textDocument": { "uri": uri(&file) }, "range": problem["range"], "context": { "diagnostics": [problem] } }),
    );
    let action = &actions["result"][0];
    assert_eq!(action["title"], "Change to `count`");
    assert_eq!(action["kind"], "quickfix");
    assert_eq!(action["edit"]["changes"][uri(&file)], json!([{ "range": problem["range"], "newText": "count" }]));

    // Once the text there has changed, the fix would replace the wrong text.
    editor.change(&file, &typo.replace("coutn", "cxutn"));
    let shown = editor.diagnostics(&file);
    let actions = editor.request(
        "textDocument/codeAction",
        json!({ "textDocument": { "uri": uri(&file) }, "range": problem["range"], "context": { "diagnostics": [problem] } }),
    );
    assert_eq!(actions["result"], json!([]), "{shown:?}");

    editor.change(&file, APP);
    assert_eq!(editor.diagnostics(&file), Vec::<Value>::new());
    // Nothing was saved.
    assert_eq!(std::fs::read_to_string(&file).unwrap(), APP);
    editor.stop();
}

#[test]
fn an_edit_to_one_file_shows_in_the_file_importing_it() {
    let dir = app("imported", &[("app.py", APP), ("parts.py", PARTS)]);
    let (mut editor, _) = Editor::start(json!({}));
    editor.open(&dir.join("parts.py"), PARTS);
    editor.change(&dir.join("parts.py"), &PARTS.replace("def Card", "def Panel"));
    let shown = editor.diagnostics(&dir.join("app.py"));
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!(shown[0]["code"], "no-such-component");

    // Closing it without saving: the saved file is fine again.
    editor.notify("textDocument/didClose", json!({ "textDocument": { "uri": uri(&dir.join("parts.py")) } }));
    assert_eq!(editor.diagnostics(&dir.join("app.py")), Vec::<Value>::new());
    editor.stop();
}

#[test]
fn an_edit_in_a_shared_folder_shows_in_the_apps_that_import_it() {
    let dir = app("shared", &[("app/app.py", APP), ("shared/parts.py", PARTS)]);
    // The app is app/, beside shared/, not the folder holding both.
    std::fs::rename(dir.join("pyproject.toml"), dir.join("app/pyproject.toml")).unwrap();
    std::fs::write(dir.join("app/pyproject.toml"), "[tool.spidder]\npaths = [\"../shared\"]\n").unwrap();
    let (app, parts) = (dir.join("app/app.py"), dir.join("shared/parts.py"));
    let (mut editor, _) = Editor::start(json!({}));
    // The app is checked once, with a typo to know when, and closed.
    let typo = APP.replace("f\"{count}\"", "f\"{coutn}\"");
    editor.open(&app, &typo);
    assert_eq!(editor.diagnostics(&app)[0]["code"], "unknown-name");
    editor.change(&app, APP);
    assert_eq!(editor.diagnostics(&app), Vec::<Value>::new());
    editor.notify("textDocument/didClose", json!({ "textDocument": { "uri": uri(&app) } }));

    // parts.py is in no app, but the app that read it is checked with it.
    editor.open(&parts, PARTS);
    editor.change(&parts, &PARTS.replace("def Card", "def Panel"));
    let shown = editor.diagnostics(&app);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!(shown[0]["code"], "no-such-component");
    editor.change(&parts, PARTS);
    assert_eq!(editor.diagnostics(&app), Vec::<Value>::new());
    editor.stop();
}

#[test]
fn characters_are_counted_as_spidder_counts_them_if_the_editor_agrees() {
    let dir = app("utf32", &[("app.py", APP), ("parts.py", PARTS)]);
    let file = dir.join("app.py");
    let (mut editor, initialized) = Editor::start(json!({ "general": { "positionEncodings": ["utf-32", "utf-16"] } }));
    assert_eq!(initialized["result"]["capabilities"]["positionEncoding"], "utf-32");
    let typo = APP.replace("f\"{count}\"", "f\"{coutn}\"");
    editor.open(&file, &typo);
    let shown = editor.diagnostics(&file);
    let line = typo.lines().nth(6).unwrap();
    let character = line[..line.find("coutn").unwrap()].chars().count();
    assert_eq!(shown[0]["range"]["start"], json!({ "line": 6, "character": character }));
    editor.stop();
}

#[test]
fn quick_edits_are_checked_once_after_the_last() {
    let dir = app("pause", &[("app.py", APP), ("parts.py", PARTS)]);
    let file = dir.join("app.py");
    let (mut editor, _) = Editor::start(json!({}));
    editor.open(&file, APP);
    // Let the check of the opened file finish.
    std::thread::sleep(Duration::from_millis(400));
    for typed in ["c", "co", "cou", "coun", "countt"] {
        editor.change(&file, &APP.replace("f\"{count}\"", &format!("f\"{{{typed}}}\"")));
    }
    let shown = editor.diagnostics(&file);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!(shown[0]["data"]["word"], "countt");
    let log = editor.stop();
    // One check when it opened, and one for the five edits.
    assert_eq!(log.matches("checked ").count(), 2, "{log}");
}

#[test]
fn a_file_outside_any_app_is_checked_on_its_own_and_others_are_left_alone() {
    let dir = std::env::temp_dir().join(format!("spidder-lsp-{}-alone", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let dir = std::fs::canonicalize(dir).unwrap();
    let (mut editor, _) = Editor::start(json!({}));
    // Plain Python is not spidder's to check.
    editor.open(&dir.join("script.py"), "print(undefined_name)\n");
    editor.open(&dir.join("widget.py"), "from spidder import component, p\n\n@component\ndef W():\n    return p(f\"{nope}\")\n");
    let shown = editor.diagnostics(&dir.join("widget.py"));
    assert_eq!(shown[0]["code"], "unknown-name", "{shown:?}");
    let unrelated: Vec<&Value> = editor.waiting.iter().filter(|message| message["params"]["uri"] == uri(&dir.join("script.py")).as_str()).collect();
    assert!(unrelated.is_empty(), "{unrelated:?}");
    editor.stop();
}

#[test]
fn unknown_requests_are_refused_and_arguments_checked() {
    let (mut editor, _) = Editor::start(json!({}));
    let answer = editor.request("textDocument/hover", json!({}));
    assert_eq!(answer["error"]["code"], -32601, "{answer}");
    editor.stop();

    let output = Command::new(env!("CARGO_BIN_EXE_spidder")).args(["lsp", "--tcp"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown argument `--tcp`"));
}

/// How long a check takes in the server, for an app of 41 files. Not run
/// by default: timings on shared machines are too noisy to fail a build.
/// `cargo test --release --test lsp -- --ignored --nocapture`
#[test]
#[ignore]
fn timing_of_a_check_of_41_files() {
    let mut files: Vec<(String, String)> = Vec::new();
    let mut imports = Vec::new();
    let mut calls = Vec::new();
    for i in 0..40 {
        let mut text = format!(
            "from spidder import component, state, div, p, button, input, ul, li\n\n\
             @component\ndef Card{i}(title: str, items: list):\n    count, set_count = state(0)\n    \
             text, set_text = state(\"\")\n    shown = [item for item in items if text in item]\n    \
             total = len(shown) + count\n    return div(\n        p(f\"{{title}}: {{total}}\", className=\"text-lg font-bold\"),\n        \
             input(value=text, on_input=set_text, className=\"border px-2\"),\n        \
             ul([li(item, key=item, className=\"py-1\") for item in shown]),\n        \
             button(\"More\", on_click=lambda: set_count(count + 1), className=\"rounded px-3\"),\n        \
             p(\"Many\" if total > 10 else \"Few\", className=\"text-sm\"),\n        className=\"rounded-xl border p-4\",\n    )\n"
        );
        for j in 0..5 {
            text.push_str(&format!(
                "\n@component\ndef Extra{i}_{j}(label: str):\n    on, set_on = state(False)\n    \
                 return button(label + (\" on\" if on else \" off\"), on_click=lambda: set_on(not on))\n"
            ));
        }
        files.push((format!("c{i}.py"), text));
        imports.push(format!("from c{i} import Card{i}"));
        calls.push(format!("        Card{i}(\"Card {i}\", [\"a\", \"b\", \"c\"]),"));
    }
    let entry = format!(
        "from spidder import component, div\n{}\n\n@component\ndef App():\n    return div(\n{}\n    )\n",
        imports.join("\n"),
        calls.join("\n")
    );
    files.push(("app.py".into(), entry));
    let borrowed: Vec<(&str, &str)> = files.iter().map(|(path, text)| (path.as_str(), text.as_str())).collect();
    let dir = app("timing", &borrowed);
    let file = dir.join("c7.py");
    let text = std::fs::read_to_string(&file).unwrap();

    let (mut editor, _) = Editor::start(json!({}));
    editor.open(&file, &text);
    let mut waits = Vec::new();
    for round in 0..10 {
        std::thread::sleep(Duration::from_millis(300));
        let typed = if round % 2 == 0 { text.replace("len(shown) + count", "len(shown) + coutn") } else { text.clone() };
        let sent = Instant::now();
        editor.change(&file, &typed);
        editor.diagnostics(&file);
        waits.push(sent.elapsed().as_secs_f64() * 1000.0);
    }
    let log = editor.stop();
    let mut checks: Vec<f64> = log
        .lines()
        .filter_map(|line| line.split(" in ").nth(1)?.split(" ms").next()?.parse().ok())
        .collect();
    checks.sort_by(f64::total_cmp);
    waits.sort_by(f64::total_cmp);
    println!(
        "41 files: check median {:.1} ms (min {:.1}, max {:.1}); edit to diagnostics median {:.0} ms, of which {} ms is the pause",
        checks[checks.len() / 2],
        checks[0],
        checks[checks.len() - 1],
        waits[waits.len() / 2],
        150
    );
    assert!(log.contains("checked 41 files"), "{log}");
}

#[test]
fn an_unknown_field_is_underlined_with_its_quotes_and_fixed() {
    let api = "from typing import TypedDict\n\nclass Product(TypedDict):\n    in_stock: int\n";
    let source = r#"from spidder import component, div
from api import Product

@component
def Stock(product: Product):
    return div(str(product["stock"]))

@component
def App():
    return div("Shop")
"#;
    let dir = app("fields", &[("app.py", source), ("api.py", api)]);
    let file = dir.join("app.py");
    let (mut editor, _) = Editor::start(json!({}));
    editor.open(&file, source);
    let shown = editor.diagnostics(&file);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!((&shown[0]["code"], &shown[0]["severity"]), (&json!("unknown-field"), &json!(2)));
    assert_eq!(shown[0]["data"], json!({ "suggestion": "\"in_stock\"", "word": "\"stock\"" }));
    let actions = editor.request(
        "textDocument/codeAction",
        json!({ "textDocument": { "uri": uri(&file) }, "range": shown[0]["range"], "context": { "diagnostics": [shown[0]] } }),
    );
    let edit = &actions["result"][0]["edit"]["changes"][uri(&file)];
    assert_eq!(*edit, json!([{ "range": shown[0]["range"], "newText": "\"in_stock\"" }]));
}

#[test]
fn a_misspelled_class_is_underlined_whole_and_fixed() {
    let source = r#"from spidder import component, div

@component
def App():
    return div["é p-4 md:bg-bleu-500/40 row"]("Hi")
"#;
    let dir = app("classes", &[("app.py", source)]);
    let file = dir.join("app.py");
    let (mut editor, _) = Editor::start(json!({}));
    editor.open(&file, source);
    let shown = editor.diagnostics(&file);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!((&shown[0]["code"], &shown[0]["severity"]), (&json!("unknown-class"), &json!(2)));
    assert_eq!(shown[0]["data"], json!({ "suggestion": "md:bg-blue-500/40", "word": "md:bg-bleu-500/40" }));
    let actions = editor.request(
        "textDocument/codeAction",
        json!({ "textDocument": { "uri": uri(&file) }, "range": shown[0]["range"], "context": { "diagnostics": [shown[0]] } }),
    );
    let edit = &actions["result"][0]["edit"]["changes"][uri(&file)];
    assert_eq!(*edit, json!([{ "range": shown[0]["range"], "newText": "md:bg-blue-500/40" }]));
}

#[test]
fn a_misspelled_style_is_underlined_and_fixed() {
    let source = r#"from spidder import component, p

@component
def App():
    return p("é", style={"color": "red", "font-szie": 20})
"#;
    let dir = app("styles", &[("app.py", source)]);
    let file = dir.join("app.py");
    let (mut editor, _) = Editor::start(json!({}));
    editor.open(&file, source);
    let shown = editor.diagnostics(&file);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert_eq!((&shown[0]["code"], &shown[0]["severity"]), (&json!("unknown-style"), &json!(2)));
    let actions = editor.request(
        "textDocument/codeAction",
        json!({ "textDocument": { "uri": uri(&file) }, "range": shown[0]["range"], "context": { "diagnostics": [shown[0]] } }),
    );
    let edit = &actions["result"][0]["edit"]["changes"][uri(&file)];
    assert_eq!(*edit, json!([{ "range": shown[0]["range"], "newText": "font-size" }]));
}
