//! `spidder.ui`, the component library that ships with the compiler.

use std::path::{Path, PathBuf};

use spidder_compiler::library::Library;
use spidder_compiler::project::{Project, warnings};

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
fn a_misspelled_library_component_says_so_in_a_line() {
    let source = APP.replace("Button, TextField", "Buton");
    let err = Project::load(&app("typo", &source)).err().expect("rejects");
    assert!(err.contains("error: `spidder.ui` defines no `Buton`\n"), "{err}");
    assert!(err.contains("= help: did you mean `Button`?"), "{err}");

    // Close to nothing: a few names and a count, whatever the library grows
    // to, and none of its private ones.
    let source = APP.replace("Button, TextField", "Zebra");
    let err = Project::load(&app("unknown", &source)).err().expect("rejects");
    let line = err.lines().next().unwrap_or_default();
    assert!(line.starts_with("error: `spidder.ui` defines no `Zebra` (it defines: "), "{line}");
    assert!(line.ends_with(" more)"), "{line}");
    assert!(line.len() < 250, "{line}");
    assert!(!line.contains(" _"), "{line}");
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
fn a_release_build_ships_only_the_library_helpers_its_components_use() {
    // The file pickers' helpers are plain functions in spidder.ui. An app
    // with a Button doesn't call them, so they stay out; one with a
    // MultiFilePicker does.
    let helpers = ["function file_size_label(", "function files_added(", "function file_problem("];
    let button = "from spidder.ui import Button\n\n@component\ndef App():\n    return Button(\"Save\")\n";
    let bundle = Project::load(&app("button-only", button)).expect("loads").release();
    for helper in helpers {
        assert!(!bundle.contains(helper), "`{helper}` is not used:\n{bundle}");
    }
    let picker = "from spidder.ui import MultiFilePicker\n\n@component\ndef App():\n    files, set_files = state([])\n    return MultiFilePicker(files, set_files)\n";
    let bundle = Project::load(&app("picker", picker)).expect("loads").release();
    for helper in helpers {
        assert!(bundle.contains(helper), "`{helper}` is used:\n{bundle}");
    }
}

#[test]
fn a_date_picker_takes_its_date_as_text() {
    // #191: DatePicker's `value` is ISO text, and a date fails in the page:
    // the warning says so before anyone opens it.
    let source = r#"from datetime import date
from spidder import component, state, div
from spidder.ui import DatePicker

@component
def Booking():
    day, set_day = state("")
    return div(DatePicker(value=date(2027, 1, 5), on_change=set_day, label="Check-in"))
"#;
    let project = Project::load(&app("date-picker", source)).unwrap_or_else(|err| panic!("{err}"));
    let found: Vec<String> = warnings(&project.modules).into_iter().map(|(module, warning)| warning.report(&module.source, "app.py")).collect();
    // And none of the library's own calls.
    assert_eq!(
        found,
        ["warning: app.py:8: `DatePicker()` expects `value: str`, found a date: give it as text, its `.isoformat()` gives it as \"2027-01-05\""]
    );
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

/// Whether a release bundle carries the runtime's class merging. `flow-root`
/// is in its table of classes that set one property; the library's own
/// styles never use it.
fn merges_classes(bundle: &str) -> bool {
    bundle.contains("flow-root")
}

#[test]
fn a_release_leaves_out_class_merging_when_nothing_is_restyled() {
    let bundle = Project::load(&app("plain", APP)).expect("loads").release();
    assert!(!merges_classes(&bundle), "no className= anywhere, so no merging:\n{bundle}");
    // The library's own classes are still there, as written.
    assert!(bundle.contains("rounded-xl"), "{bundle}");

    // Passing a className on is not restyling: `Menu` hands its own to its
    // `Button`, and so can a component of yours.
    let entry = app(
        "forward-empty",
        r#"from spidder import component, div, state
from spidder.ui import Menu
from save import Save

@component
def App():
    picked, set_picked = state("")
    return div(Save(), Menu("Actions", [{"label": "Edit"}], on_select=lambda l: set_picked(l)), picked)
"#,
    );
    std::fs::write(
        entry.with_file_name("save.py"),
        r#"from spidder import component
from spidder.ui import Button

@component
def Save(className: str = ""):
    return Button("Save", className=className)
"#,
    )
    .unwrap();
    let bundle = Project::load(&entry).expect("loads").release();
    assert!(!merges_classes(&bundle), "every className passed on is empty:\n{bundle}");

    // A development build keeps the whole runtime, merging included.
    let project = Project::load(&app("plain-dev", APP)).expect("loads");
    let emitted = project.emit();
    let (_, ui_js) = emitted.iter().find(|(out, _)| out == Path::new("spidder/ui.js")).expect("ui.js");
    assert!(ui_js.contains("__rt.mergeClasses("), "{ui_js}");
}

#[test]
fn a_release_keeps_class_merging_when_anything_could_restyle() {
    let cases = [
        // Restyling a library component.
        ("library", APP.replace(r#"Button("Save")"#, r#"Button("Save", className="bg-emerald-600")"#)),
        // Through a component of yours that passes its className on.
        (
            "forwarded",
            r#"from spidder import component, div
from spidder.ui import Button

@component
def Save(className: str = ""):
    return Button("Save", className=className)

@component
def App():
    return div(Save(className="rounded-full"))
"#
            .to_string(),
        ),
        // An entry component a page could mount with a className from JavaScript.
        (
            "mounted",
            r#"from spidder import component, div, merge_classes
from spidder.ui import Button

@component
def App(className: str = ""):
    return div(Button("Save"), className=merge_classes("p-4", className))
"#
            .to_string(),
        ),
        // Restyling a component placed inside another's children.
        (
            "children",
            r#"from spidder import component
from spidder.ui import Button, Card

@component
def App():
    return Card("Title", children=[Button("Save", className="bg-red-600")])
"#
            .to_string(),
        ),
        // merge_classes called on two classes of your own.
        (
            "direct",
            r#"from spidder import component, div, merge_classes
from spidder.ui import Button

@component
def App():
    return div(Button("Save"), className=merge_classes("p-4", "p-8"))
"#
            .to_string(),
        ),
    ];
    for (name, source) in cases {
        let bundle = Project::load(&app(name, &source)).expect("loads").release();
        assert!(merges_classes(&bundle), "{name}: classes can be restyled, so merging stays:\n{bundle}");
    }

    // A className that is not empty by default, in a file the entry imports
    // (in the entry file, a page could pass one, and that keeps merging too).
    let entry = app(
        "default",
        r#"from spidder import component
from panel import Panel

@component
def App():
    return Panel()
"#,
    );
    std::fs::write(
        entry.with_file_name("panel.py"),
        r#"from spidder import component, div, merge_classes
from spidder.ui import Button

@component
def Panel(className: str = "p-8"):
    return div(Button("Save"), className=merge_classes("p-4", className))
"#,
    )
    .unwrap();
    let bundle = Project::load(&entry).expect("loads").release();
    assert!(merges_classes(&bundle), "a default of \"p-8\" is merged, so merging stays:\n{bundle}");

    // Another parameter passed on as a className is not always empty.
    std::fs::write(
        entry.with_file_name("panel.py"),
        r#"from spidder import component
from spidder.ui import Button

@component
def Panel(tone: str = "bg-red-600"):
    return Button("Save", className=tone)
"#,
    )
    .unwrap();
    let bundle = Project::load(&entry).expect("loads").release();
    assert!(merges_classes(&bundle), "`tone` is passed as a className, so merging stays:\n{bundle}");

    // The same file with an empty default: nothing restyles, so it goes.
    std::fs::write(
        entry.with_file_name("panel.py"),
        r#"from spidder import component, div, merge_classes
from spidder.ui import Button

@component
def Panel(className: str = ""):
    return div(Button("Save"), className=merge_classes("p-4", className))
"#,
    )
    .unwrap();
    let bundle = Project::load(&entry).expect("loads").release();
    assert!(!merges_classes(&bundle), "your own components gain too:\n{bundle}");
    assert!(bundle.contains("p-4"), "{bundle}");
}

/// A library standing in for an installed spidder-ui package.
fn installed(source: &str) -> Library {
    Library {
        source: source.to_string().into(),
        shown: "/env/lib/python3.12/site-packages/spidder_ui/__init__.py".into(),
        version: Some("9.9.9".into()),
    }
}

const INSTALLED: &str = r#"from spidder import component, button

@component
def Button(label: str, className: str = ""):
    return button(label, className="installed-button")
"#;

#[test]
fn an_installed_spidder_ui_replaces_the_built_in_copy() {
    let source = "from spidder import component, div\nfrom spidder.ui import Button\n\n@component\ndef App():\n    return div(Button(\"Save\"))\n";
    let project = Project::load_with(&app("installed", source), &installed(INSTALLED)).expect("loads");
    let emitted = project.emit();
    let (_, ui_js) = emitted.iter().find(|(out, _)| out == Path::new("spidder/ui.js")).expect("ui.js");
    assert!(ui_js.contains("installed-button"), "{ui_js}");
    // Without it, the built-in copy is used.
    let built_in = Project::load(&app("built-in", source)).expect("loads").emit();
    let (_, ui_js) = built_in.iter().find(|(out, _)| out == Path::new("spidder/ui.js")).expect("ui.js");
    assert!(!ui_js.contains("installed-button"));
}

#[test]
fn spidder_ui_and_spidder_dot_ui_are_one_module() {
    let source = r#"from spidder import component, state, div
from spidder.ui import Button
from spidder_ui import TextField

@component
def App():
    name, set_name = state("")
    return div(Button("Save"), TextField(name, on_input=set_name, label="Name"))
"#;
    let project = Project::load(&app("both-names", source)).expect("loads");
    assert_eq!(project.modules.iter().filter(|module| module.library).count(), 1, "the library loads once");
    let emitted = project.emit();
    let (_, app_js) = emitted.iter().find(|(out, _)| out == Path::new("app.js")).expect("app.js");
    assert!(app_js.contains(r#"import { Button } from "./spidder/ui.js";"#), "{app_js}");
    assert!(app_js.contains(r#"import { TextField } from "./spidder/ui.js";"#), "{app_js}");
    assert_eq!(emitted.iter().filter(|(out, _)| out.ends_with("ui.js")).count(), 1, "one ui.js");
}

#[test]
fn an_error_in_an_installed_library_names_its_file() {
    let broken = "from spidder import component, div\n\n@component\ndef Button(label: str):\n    return div(label, sise=1)\n";
    let source = "from spidder import component, div\nfrom spidder_ui import Button\n\n@component\ndef App():\n    return div(Button(\"Save\"))\n";
    let err = Project::load_with(&app("broken", source), &installed(broken)).err().expect("rejects");
    assert!(err.contains("site-packages/spidder_ui/__init__.py"), "{err}");
}
