//! `spidder.ui`, the component library that ships with the compiler.

use std::path::{Path, PathBuf};

use spidder_compiler::project::Project;

fn app(name: &str, source: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-library-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("app.py");
    std::fs::write(&file, source).unwrap();
    file
}

const APP: &str = r#"from spidder import component, state, div
from spidder.ui import Button, TextField

@component
def App():
    name, set_name = state("")
    return div(TextField(name, on_input=lambda v: set_name(v), label="Name"), Button("Save"))
"#;

#[test]
fn the_library_ships_inside_the_compiler() {
    let project = Project::load(&app("load", APP)).expect("loads");
    let library = &project.modules[0];
    assert!(library.library, "spidder.ui comes from the compiler, not the project folder");
    assert_eq!(library.out, Path::new("spidder/ui.js"));
    // Not a file to watch: it is part of the compiler.
    assert!(!project.sources().iter().any(|path| path.ends_with("ui.py")));

    let emitted = project.emit();
    let (_, app_js) = emitted.iter().find(|(out, _)| out == Path::new("app.js")).expect("app.js");
    assert!(app_js.contains(r#"import { Button, TextField } from "./spidder/ui.js";"#), "{app_js}");
}

#[test]
fn calls_to_the_library_are_checked() {
    let source = APP.replace(r#"Button("Save")"#, r#"Button("Save", colour="red")"#);
    let err = Project::load(&app("check", &source)).err().expect("rejects");
    assert!(err.contains("`Button()` has no parameter `colour`"), "{err}");
    assert!(err.contains("app.py:7:"), "reported at the call, in your file:\n{err}");

    // `on_input` is `Callable[[str], None]`, so the lambda must take the text.
    let source = APP.replace("lambda v: set_name(v)", "lambda: set_name(\"x\")");
    let err = Project::load(&app("arity", &source)).err().expect("rejects");
    assert!(err.contains("callback `on_input` takes 1 argument(s), found 0"), "{err}");
}

#[test]
fn a_misspelled_library_component_lists_what_exists() {
    let source = APP.replace("Button, TextField", "Buton");
    let err = Project::load(&app("typo", &source)).err().expect("rejects");
    // The list is the library's, in order; adding a component must not
    // break this, so only its start and the name to suggest are checked.
    assert!(err.contains("`spidder.ui` defines no `Buton` (it defines: "), "{err}");
    assert!(err.contains(" Button, "), "{err}");
}

#[test]
fn a_release_build_ships_only_the_components_used() {
    let bundle = Project::load(&app("release", APP)).expect("loads").release();
    for used in ["function Button(", "function TextField(", "function App("] {
        assert!(bundle.contains(used), "`{used}` is used:\n{bundle}");
    }
    for unused in ["function Card(", "function Tabs(", "function Switch(", "function Alert("] {
        assert!(!bundle.contains(unused), "`{unused}` is not used, so it is not shipped");
    }
}

#[test]
fn components_used_only_inside_children_are_kept() {
    let source = r#"from spidder import component, p
from spidder.ui import Card, Badge

@component
def App():
    return Card("Title", children=Badge("new"))
"#;
    let bundle = Project::load(&app("children", source)).expect("loads").release();
    assert!(bundle.contains("function Card(") && bundle.contains("function Badge("), "{bundle}");
}
