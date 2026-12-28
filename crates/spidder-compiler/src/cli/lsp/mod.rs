//! `spidder lsp`: a language server, so any editor shows spidder's errors
//! as you type, with a quick fix for a misspelled name.
//!
//! It speaks the Language Server Protocol on stdin and stdout. What it
//! checks is what `spidder check` checks, read from the editor's text
//! rather than the disk, so an edit shows its errors before it is saved:
//! for each open file, the app it belongs to from the app's entry file,
//! and the file itself if it uses spidder.
//!
//! Each check is of the whole app again. That takes about 15 ms for an
//! app of 40 files, quicker than the pause that starts it, so nothing is
//! kept between checks to go wrong. Edits less than `DELAY` apart are
//! checked once, after the last, and an edit that comes in during a check
//! waits for it, so the server never falls behind your typing.

mod text;
mod uri;

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use lsp_server::{Connection, ErrorCode, Message, Notification, Request, RequestId, Response};
use serde_json::{json, Value};

use crate::check::{Problem, Severity};
use crate::project::{unsaved_key, Project, Role, Unsaved};
use text::Encoding;

/// How long after the last edit to check: long enough not to report a
/// name you are halfway through typing, short enough to feel immediate.
const DELAY: Duration = Duration::from_millis(150);

pub fn command(args: &[String]) -> ExitCode {
    // Editors that start a server on stdio often say so.
    if let Some(other) = args.iter().find(|arg| *arg != "--stdio") {
        return super::usage_error(&format!("unknown argument `{other}`"));
    }
    let (connection, threads) = Connection::stdio();
    let served = serve(&connection);
    // The thread writing to stdout stops when nothing can send to it.
    drop(connection);
    match served.and_then(|()| threads.join().map_err(|err| err.to_string())) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("spidder lsp: {err}");
            ExitCode::FAILURE
        }
    }
}

fn serve(connection: &Connection) -> Result<(), String> {
    let (id, params) = connection.initialize_start().map_err(|err| err.to_string())?;
    let offered: Vec<&str> = params
        .pointer("/capabilities/general/positionEncodings")
        .and_then(Value::as_array)
        .map(|offered| offered.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    let encoding = Encoding::choose(&offered);
    let can_watch = params
        .pointer("/capabilities/workspace/didChangeWatchedFiles/dynamicRegistration")
        .and_then(Value::as_bool)
        == Some(true);
    let capabilities = json!({
        "positionEncoding": encoding.name(),
        // The whole text on each change: files are small, and it cannot
        // drift from what the editor shows.
        "textDocumentSync": { "openClose": true, "change": 1, "save": { "includeText": false } },
        "codeActionProvider": { "codeActionKinds": ["quickfix"] },
    });
    let info = json!({ "capabilities": capabilities, "serverInfo": { "name": "spidder", "version": env!("CARGO_PKG_VERSION") } });
    connection.initialize_finish(id, info).map_err(|err| err.to_string())?;

    let mut server = Server {
        connection,
        encoding,
        open: HashMap::new(),
        unsaved: Unsaved::default(),
        shown: HashMap::new(),
        apps: HashMap::new(),
        due: None,
    };
    if can_watch {
        // Files changed outside the editor: a branch switched, a file
        // added. Editors that cannot watch still report saves.
        let watchers = json!([{ "globPattern": "**/*.py" }, { "globPattern": "**/pyproject.toml" }]);
        let registration = json!({ "registrations": [{
            "id": "spidder-files",
            "method": "workspace/didChangeWatchedFiles",
            "registerOptions": { "watchers": watchers },
        }] });
        server.send(Request::new(RequestId::from(1), "client/registerCapability".into(), registration));
    }

    loop {
        let message = match server.due {
            Some(due) => match connection.receiver.recv_deadline(due) {
                Ok(message) => message,
                Err(err) if err.is_timeout() => {
                    server.check();
                    continue;
                }
                Err(_) => return Ok(()),
            },
            None => match connection.receiver.recv() {
                Ok(message) => message,
                Err(_) => return Ok(()),
            },
        };
        match message {
            Message::Request(request) => {
                if connection.handle_shutdown(&request).map_err(|err| err.to_string())? {
                    return Ok(());
                }
                server.request(request);
            }
            Message::Notification(notification) if notification.method == "exit" => return Ok(()),
            Message::Notification(notification) => server.notification(notification),
            // The answer to registering the watchers.
            Message::Response(_) => {}
        }
    }
}

struct Server<'c> {
    connection: &'c Connection,
    encoding: Encoding,
    /// The Python files open in the editor, by `unsaved_key`.
    open: HashMap<PathBuf, Open>,
    /// Their text, for the checks.
    unsaved: Unsaved,
    /// The problems each file shows now, by `unsaved_key`: its URI and
    /// diagnostics. A file with none is not here.
    shown: HashMap<PathBuf, (String, Vec<Value>)>,
    /// When to check next, if something changed.
    due: Option<Instant>,
    /// Each app checked, by its entry: its root, and the files the last
    /// check of it read. A file outside any app, in a folder `paths`
    /// names, is checked with the apps that read it.
    apps: HashMap<PathBuf, (PathBuf, HashSet<PathBuf>)>,
}

struct Open {
    uri: String,
    path: PathBuf,
    text: String,
}

/// The key a file is known by, however its path is written.
fn key(path: &Path) -> PathBuf {
    unsaved_key(path).unwrap_or_else(|| path.to_path_buf())
}

impl Server<'_> {
    fn send(&self, message: impl Into<Message>) {
        // Only fails once the editor has gone, and the loop then ends.
        let _ = self.connection.sender.send(message.into());
    }

    /// Check as soon as nothing else is waiting.
    fn check_now(&mut self) {
        let now = Instant::now();
        self.due = Some(self.due.map_or(now, |due| due.min(now)));
    }

    /// Check after a pause in typing.
    fn check_after_pause(&mut self) {
        self.due = Some(Instant::now() + DELAY);
    }

    fn notification(&mut self, notification: Notification) {
        let params = &notification.params;
        let document = params.get("textDocument");
        let uri = document.and_then(|document| document.get("uri")).and_then(Value::as_str);
        let path = uri.and_then(uri::to_path);
        match notification.method.as_str() {
            "textDocument/didOpen" => {
                let (Some(uri), Some(path)) = (uri, path) else { return };
                let python = document.and_then(|document| document.get("languageId")).and_then(Value::as_str)
                    == Some("python")
                    || path.extension().is_some_and(|extension| extension == "py");
                let Some(text) = document.and_then(|document| document.get("text")).and_then(Value::as_str) else {
                    return;
                };
                if python {
                    self.unsaved.set(&path, text.to_string());
                    self.open.insert(key(&path), Open { uri: uri.to_string(), path, text: text.to_string() });
                    self.check_now();
                }
            }
            "textDocument/didChange" => {
                let Some(path) = path else { return };
                // The whole text, as the server asked for: the last change is the latest.
                let changes = params.get("contentChanges").and_then(Value::as_array);
                let Some(text) = changes.and_then(|changes| changes.last()).and_then(|change| change.get("text")) else {
                    return;
                };
                let Some(text) = text.as_str() else { return };
                if let Some(open) = self.open.get_mut(&key(&path)) {
                    open.text = text.to_string();
                    self.unsaved.set(&path, text.to_string());
                    self.check_after_pause();
                }
            }
            "textDocument/didSave" => self.check_now(),
            "textDocument/didClose" => {
                let Some(path) = path else { return };
                if self.open.remove(&key(&path)).is_some() {
                    self.unsaved.remove(&path);
                    self.check_now();
                }
            }
            "workspace/didChangeWatchedFiles" => self.check_after_pause(),
            _ => {}
        }
    }

    fn request(&mut self, request: Request) {
        let response = match request.method.as_str() {
            "textDocument/codeAction" => Response::new_ok(request.id, self.code_actions(&request.params)),
            _ => Response::new_err(
                request.id,
                ErrorCode::MethodNotFound as i32,
                format!("spidder lsp does not answer {}", request.method),
            ),
        };
        self.send(response);
    }

    /// Check every app with a file open, and show what changed.
    fn check(&mut self) {
        self.due = None;
        let started = Instant::now();
        let library = super::library();

        // What to check, as `spidder check` would for each open file.
        let mut plans: Vec<(PathBuf, PathBuf, Role)> = Vec::new();
        let mut planned: HashSet<PathBuf> = HashSet::new();
        let mut plan = |file: &Path, root: &Path, role: Role| {
            if planned.insert(key(file)) {
                plans.push((file.to_path_buf(), root.to_path_buf(), role));
            }
        };
        for (file, open) in &self.open {
            match super::check::app_of(file) {
                Some((root, entry)) => {
                    if entry.is_file() || self.open.contains_key(&key(&entry)) {
                        plan(&entry, &root, Role::Entry);
                    }
                    if *file != key(&entry) && imports_spidder(&open.text) {
                        plan(&open.path, &root, Role::Part);
                    }
                }
                None => {
                    let importers = self.apps.iter().filter(|(_, (_, read))| read.contains(file));
                    for (entry, (root, _)) in importers {
                        if entry.is_file() || self.open.contains_key(entry) {
                            plan(entry, root, Role::Entry);
                        }
                    }
                    if imports_spidder(&open.text) {
                        plan(&open.path, open.path.parent().unwrap_or(Path::new("/")), Role::Alone);
                    }
                }
            }
        }

        let mut read: HashSet<PathBuf> = HashSet::new();
        let mut found: Vec<(PathBuf, Problem)> = Vec::new();
        for (file, root, role) in &plans {
            let checked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                Project::check_unsaved(file, root, library, *role, &self.unsaved)
            }));
            let Ok(checked) = checked else {
                eprintln!("spidder lsp: checking {} failed. Please report it with the file.", file.display());
                continue;
            };
            read.extend(checked.files.iter().map(|file| key(file)));
            if *role == Role::Entry {
                let files = checked.files.iter().map(|file| key(file)).collect();
                self.apps.insert(key(file), (root.clone(), files));
            }
            for problem in checked.problems {
                // A problem with no one file, such as an import cycle, goes on the file checked.
                let place = problem.file.as_ref().map_or_else(|| file.clone(), PathBuf::from);
                if !place.is_absolute() {
                    continue;
                }
                if !found.iter().any(|(_, known)| *known == problem) {
                    found.push((place, problem));
                }
            }
        }

        // A `pyproject.toml` is seldom open, but an editor lists its problems.
        for file in self.open.keys() {
            for problem in super::check::settings(file, Path::to_path_buf) {
                let place = PathBuf::from(problem.file.as_deref().unwrap_or_default());
                if !found.iter().any(|(_, known)| *known == problem) {
                    found.push((place, problem));
                }
            }
        }

        let mut by_file: HashMap<PathBuf, (PathBuf, Vec<Problem>)> = HashMap::new();
        for (place, problem) in found {
            by_file.entry(key(&place)).or_insert_with(|| (place, Vec::new())).1.push(problem);
        }
        let mut shown: HashMap<PathBuf, (String, Vec<Value>)> = HashMap::new();
        let count = |severity: Severity| by_file.values().flat_map(|(_, list)| list).filter(|p| p.severity == severity).count();
        let (errors, warnings) = (count(Severity::Error), count(Severity::Warning));
        for (file, (place, mut problems)) in by_file {
            problems.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
            let (uri, text) = match self.open.get(&file) {
                Some(open) => (open.uri.clone(), open.text.clone()),
                None => match std::fs::read_to_string(&place) {
                    Ok(text) => (uri::from_path(&place), text),
                    Err(_) => continue,
                },
            };
            let lines: Vec<&str> = text.lines().collect();
            let diagnostics = problems.iter().map(|problem| diagnostic(problem, &lines, self.encoding)).collect();
            shown.insert(file, (uri, diagnostics));
        }

        // Only what changed: a file cleared, or showing something new.
        for (file, (uri, _)) in &self.shown {
            if !shown.contains_key(file) {
                self.publish(uri, &[]);
            }
        }
        for (file, (uri, diagnostics)) in &shown {
            if self.shown.get(file).is_none_or(|(_, before)| before != diagnostics) {
                self.publish(uri, diagnostics);
            }
        }
        self.shown = shown;
        let count = |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
        eprintln!(
            "checked {} in {:.1} ms: {}, {}",
            count(read.len(), "file"),
            started.elapsed().as_secs_f64() * 1000.0,
            count(errors, "error"),
            count(warnings, "warning")
        );
    }

    fn publish(&self, uri: &str, diagnostics: &[Value]) {
        let params = json!({ "uri": uri, "diagnostics": diagnostics });
        self.send(Notification::new("textDocument/publishDiagnostics".into(), params));
    }

    /// "Change to `count`", for each problem spidder suggested a fix for,
    /// while the text it covers is what was checked. After an edit that
    /// changed it, a fix would replace the wrong text.
    fn code_actions(&self, params: &Value) -> Vec<Value> {
        let Some(uri) = params.pointer("/textDocument/uri").and_then(Value::as_str) else { return Vec::new() };
        let Some(open) = uri::to_path(uri).and_then(|path| self.open.get(&key(&path))) else { return Vec::new() };
        let diagnostics = params.pointer("/context/diagnostics").and_then(Value::as_array);
        let mut actions = Vec::new();
        for diagnostic in diagnostics.into_iter().flatten() {
            if diagnostic.get("source").and_then(Value::as_str) != Some("spidder") {
                continue;
            }
            let fix = diagnostic.pointer("/data/suggestion").and_then(Value::as_str);
            let word = diagnostic.pointer("/data/word").and_then(Value::as_str);
            let (Some(fix), Some(word)) = (fix, word) else { continue };
            let place = |at: &str| {
                let line = diagnostic.pointer(&format!("/range/{at}/line"))?.as_u64()?;
                let character = diagnostic.pointer(&format!("/range/{at}/character"))?.as_u64()?;
                text::offset(&open.text, line as u32, character as u32, self.encoding)
            };
            let (Some(start), Some(end)) = (place("start"), place("end")) else { continue };
            if open.text.get(start..end) != Some(word) {
                continue;
            }
            actions.push(json!({
                "title": format!("Change to `{fix}`"),
                "kind": "quickfix",
                "diagnostics": [diagnostic],
                "isPreferred": true,
                "edit": { "changes": { uri: [{ "range": diagnostic["range"], "newText": fix }] } },
            }));
        }
        actions
    }
}

/// A problem as the editor shows it. Lines past the end of the file are
/// its last line, and a problem with no place in the file is on the first.
fn diagnostic(problem: &Problem, lines: &[&str], encoding: Encoding) -> Value {
    let line_at = |line: usize| line.saturating_sub(1).min(lines.len().saturating_sub(1));
    let text_of = |index: usize| lines.get(index).copied().unwrap_or("");
    let place = |line: usize, column: usize| {
        let index = line_at(line);
        json!({ "line": index, "character": text::column(text_of(index), column, encoding) })
    };
    let (start, end, word) = match &problem.span {
        Some(span) => {
            // What the span covers, for a quick fix to check it is still there.
            let word = (span.line == span.end_line && span.end_column > span.column).then(|| {
                text_of(line_at(span.line))
                    .chars()
                    .skip(span.column - 1)
                    .take(span.end_column - span.column)
                    .collect::<String>()
            });
            (place(span.line, span.column), place(span.end_line, span.end_column), word)
        }
        None => (
            json!({ "line": 0, "character": 0 }),
            json!({ "line": 0, "character": encoding.len(text_of(0)) }),
            None,
        ),
    };
    let mut diagnostic = json!({
        "range": { "start": start, "end": end },
        "severity": if problem.severity == Severity::Error { 1 } else { 2 },
        "code": problem.code,
        "source": "spidder",
        "message": problem.message,
    });
    if let (Some(fix), Some(word)) = (&problem.suggestion, word.filter(|word| !word.is_empty())) {
        diagnostic["data"] = json!({ "suggestion": fix, "word": word });
    }
    if problem.code == "deprecated" {
        // `DiagnosticTag.Deprecated`: an editor strikes it through.
        diagnostic["tags"] = json!([2]);
    }
    diagnostic
}

/// Whether `source` imports spidder, as the VS Code extension decides it:
/// `from spidder import ...`, `from spidder.ui import ...`, `import spidder`.
/// Importing `spidder.server` doesn't count: that's the server's own file.
fn imports_spidder(source: &str) -> bool {
    let of_server = |rest: &str| {
        rest.strip_prefix(".server")
            .is_some_and(|rest| !rest.starts_with(|next: char| next.is_alphanumeric() || next == '_'))
    };
    source.lines().any(|line| {
        let line = line.trim_start_matches([' ', '\t']);
        let after = |keyword: &str| {
            let rest = line.strip_prefix(keyword)?;
            let name = rest.trim_start_matches([' ', '\t']);
            (name.len() < rest.len()).then_some(name)
        };
        if let Some(name) = after("from") {
            let rest = name.strip_prefix("spidder_ui").or_else(|| name.strip_prefix("spidder"));
            return rest.is_some_and(|rest| rest.starts_with([' ', '\t', '.']) && !of_server(rest));
        }
        after("import").and_then(|name| name.strip_prefix("spidder")).is_some_and(|rest| {
            !of_server(rest) && !rest.starts_with(|next: char| next.is_alphanumeric() || next == '_')
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An editor strikes through what is deprecated, and offers the new name.
    #[test]
    fn a_deprecated_name_is_struck_through() {
        let shown = |code| {
            let line = "from spidder.ui import Stat";
            let warning = crate::lint::Warning { at: 23, len: None, code, message: "m".into(), suggestion: Some("Metric".into()) };
            diagnostic(&Problem::warning(&warning, line, "app.py"), &[line], Encoding::Utf16)
        };
        let deprecated = shown("deprecated");
        assert_eq!(deprecated["tags"], json!([2]));
        assert_eq!(deprecated["data"], json!({ "suggestion": "Metric", "word": "Stat" }));
        assert_eq!(shown("unknown-field").get("tags"), None);
    }

    #[test]
    fn spidder_imports_are_recognised() {
        for source in [
            "from spidder import component",
            "  from spidder.ui import Button",
            "from\tspidder_ui import Button",
            "import spidder",
            "import spidder.testing",
            "x = 1\nimport spidder, os",
            "from spidder.server import table_page\nfrom spidder import component",
            "from spidder.servers import x",
        ] {
            assert!(imports_spidder(source), "{source}");
        }
        for source in [
            "from spiddery import x",
            "import spidder_ui",
            "# from spidder import x",
            "fromspidder import x",
            "import os",
            "from spidder.server import table_page",
            "import spidder.server",
            "import spidder.server as server",
        ] {
            assert!(!imports_spidder(source), "{source}");
        }
    }
}
