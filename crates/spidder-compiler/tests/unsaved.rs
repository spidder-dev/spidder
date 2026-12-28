//! Checking the text open in an editor rather than what is saved, as
//! `spidder lsp` will: an edit shows its errors before it is saved.

use std::path::{Path, PathBuf};

use spidder_compiler::check::Problem;
use spidder_compiler::library::Library;
use spidder_compiler::project::{Project, Role, Unsaved};

/// A throwaway folder holding the given files.
fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-unsaved-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, source) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, source).unwrap();
    }
    dir
}

fn check(dir: &Path, unsaved: &Unsaved) -> Vec<Problem> {
    Project::check_unsaved(&dir.join("app.py"), dir, &Library::built_in(), Role::Entry, unsaved).problems
}

fn codes(problems: &[Problem]) -> Vec<&str> {
    problems.iter().map(|problem| problem.code.as_str()).collect()
}

const APP: &str = r#"from spidder import component, state, div, button
from parts import Card

@component
def App():
    count, set_count = state(0)
    return div(Card(title="x"), button(f"{count}", on_click=lambda: set_count(count + 1)))
"#;

const PARTS: &str = r#"from spidder import component, div

@component
def Card(title: str):
    return div(title)
"#;

#[test]
fn an_unsaved_error_is_found_and_the_disk_is_left_alone() {
    let dir = folder("error", &[("app.py", APP), ("parts.py", PARTS)]);
    let mut unsaved = Unsaved::default();
    let edited = APP.replace("f\"{count}\"", "f\"{coutn}\"");
    unsaved.set(&dir.join("app.py"), edited.clone());

    let problems = check(&dir, &unsaved);
    assert_eq!(codes(&problems), ["unknown-name"]);
    // Where it is in the unsaved text: line 7, 1-based.
    let span = problems[0].span.as_ref().expect("a span");
    let line = edited.lines().nth(6).unwrap();
    assert_eq!((span.line, span.column), (7, line.find("coutn").unwrap() + 1));
    assert_eq!(std::fs::read_to_string(dir.join("app.py")).unwrap(), APP);

    // Closing the file without saving: the saved text is fine.
    unsaved.remove(&dir.join("app.py"));
    assert!(unsaved.is_empty());
    assert_eq!(codes(&check(&dir, &unsaved)), Vec::<&str>::new());
}

#[test]
fn an_unsaved_fix_clears_a_saved_error() {
    let broken = APP.replace("f\"{count}\"", "f\"{coutn}\"");
    let dir = folder("fix", &[("app.py", &broken), ("parts.py", PARTS)]);
    assert_eq!(codes(&check(&dir, &Unsaved::default())), ["unknown-name"]);

    let mut unsaved = Unsaved::default();
    unsaved.set(&dir.join("app.py"), APP.to_string());
    assert_eq!(codes(&check(&dir, &unsaved)), Vec::<&str>::new());
}

#[test]
fn an_unsaved_change_to_an_imported_file_shows_in_the_file_importing_it() {
    let dir = folder("imported", &[("app.py", APP), ("parts.py", PARTS)]);
    let mut unsaved = Unsaved::default();
    // Renaming `Card` in parts.py breaks the import in app.py.
    unsaved.set(&dir.join("parts.py"), PARTS.replace("def Card", "def Panel"));

    let problems = check(&dir, &unsaved);
    assert_eq!(codes(&problems), ["no-such-component"]);
    assert_eq!(problems[0].file.as_deref(), Some(dir.join("app.py").display().to_string().as_str()));
}

#[test]
fn a_file_that_was_never_saved_can_be_imported() {
    let dir = folder("new", &[("app.py", APP), ("parts.py", PARTS)]);
    let mut unsaved = Unsaved::default();
    let edited = APP
        .replace("from parts import Card", "from parts import Card\nfrom extra import total")
        .replace("f\"{count}\"", "f\"{count} of {total([1, 2])}\"");
    unsaved.set(&dir.join("app.py"), edited);
    // Without extra.py, `total` comes from nowhere.
    assert_eq!(codes(&check(&dir, &unsaved)), ["unresolved-import"]);

    unsaved.set(&dir.join("extra.py"), "def total(items: list) -> int:\n    return len(items)\n".to_string());
    assert!(!dir.join("extra.py").exists());
    assert_eq!(codes(&check(&dir, &unsaved)), Vec::<&str>::new());
}

#[test]
fn a_path_written_another_way_is_the_same_file() {
    let dir = folder("paths", &[("app.py", APP), ("parts.py", PARTS)]);
    let mut unsaved = Unsaved::default();
    std::fs::create_dir_all(dir.join("sub")).unwrap();
    unsaved.set(&dir.join("sub/../parts.py"), PARTS.replace("def Card", "def Panel"));
    assert_eq!(codes(&check(&dir, &unsaved)), ["no-such-component"]);

    unsaved.remove(&dir.join("parts.py"));
    assert!(unsaved.is_empty());
}

#[test]
fn an_unsaved_edit_in_a_shared_folder_shows_in_the_app() {
    let dir = folder("shared", &[
        ("app/pyproject.toml", "[tool.spidder]\npaths = [\"../shared\"]\n"),
        ("app/app.py", APP),
        ("shared/parts.py", PARTS),
    ]);
    let app = dir.join("app");
    assert_eq!(codes(&check(&app, &Unsaved::default())), Vec::<&str>::new());
    let mut unsaved = Unsaved::default();
    unsaved.set(&dir.join("shared/parts.py"), PARTS.replace("def Card", "def Panel"));
    let problems = check(&app, &unsaved);
    assert_eq!(codes(&problems), ["no-such-component"]);
}
