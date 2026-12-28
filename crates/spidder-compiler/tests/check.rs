//! `spidder check`: every error and warning, as text and as JSON.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::Output;

fn spidder(dir: &Path, args: &[&str]) -> Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_spidder"))
        .args(args)
        .current_dir(dir)
        .output()
        .expect("run spidder")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).to_string()
}

/// A folder holding `files`, emptied first.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-check-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    dir
}

const PYPROJECT: &str = "[project]\nname = \"x\"\n\n[tool.spidder]\nentry = \"app.py\"\n";

/// Two components with an error each, and an imported file with an error
/// in a helper: a build stops at the first, a check finds all three.
const APP: &str = r#"from spidder import component, state, div, p, button
from parts import Card, total

@component
def Counter():
    count, set_count = state(0)
    return button(f"{coutn}", on_click=lambda: set_count(count + 1))

@component
def App():
    return div(Counter(), Card(titel="x"), p(f"{total([1, 2])}"))
"#;

const PARTS: &str = r#"from spidder import component, div

def total(items: list) -> int:
    return len(itmes)

@component
def Card(title: str):
    return div(title)
"#;

#[test]
fn every_error_is_reported_and_a_build_still_stops_at_the_first() {
    let dir = project("all", &[("pyproject.toml", PYPROJECT), ("app.py", APP), ("parts.py", PARTS)]);
    let output = spidder(&dir, &["check"]);
    let text = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{text}");
    // By file, then by line.
    let found: Vec<&str> = text.lines().filter(|line| line.starts_with("  --> ")).collect();
    assert_eq!(found, ["  --> app.py:7:22", "  --> app.py:11:32", "  --> parts.py:4:16"], "{text}");
    assert!(text.contains("error: `coutn` is not defined in this component"), "{text}");
    // In a helper, the name is not defined in the function.
    assert!(text.contains("error: `itmes` is not defined in this function"), "{text}");
    assert!(text.contains("error: `Card()` has no parameter `titel` (it takes: title)"), "{text}");
    assert!(text.ends_with("Checked 2 files: 3 errors.\n"), "{text}");

    // The build reports the first error it meets, in the imported file, as before.
    let build = spidder(&dir, &["app.py"]);
    let errors = String::from_utf8_lossy(&build.stderr);
    assert_eq!(errors.matches("error:").count(), 1, "{errors}");
    assert!(errors.contains("--> parts.py:4:16"), "{errors}");
}

#[test]
fn json_gives_each_problem_its_span_and_code() {
    let dir = project("json", &[("pyproject.toml", PYPROJECT), ("app.py", APP), ("parts.py", PARTS)]);
    let output = spidder(&dir, &["check", "--json"]);
    let json = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{json}");
    assert!(json.starts_with(r#"{"version":1,"files":["app.py","parts.py"],"problems":[{"severity":"error","#), "{json}");
    assert!(
        json.contains(
            r#""file":"app.py","line":7,"column":22,"end_line":7,"end_column":27,"code":"unknown-name","message":"`coutn` is not defined in this component","suggestion":"count"}"#
        ),
        "{json}"
    );
    // The span covers the name it points at, here the misspelled parameter.
    assert!(json.contains(r#""line":11,"column":32,"end_line":11,"end_column":37,"code":"unknown-prop""#), "{json}");
    assert_eq!(json.lines().count(), 1, "one line: {json}");
}

#[test]
fn a_clean_app_passes_and_a_warning_does_not_fail() {
    let clean = r#"from spidder import component, div

@component
def App():
    return div("hi")
"#;
    let dir = project("clean", &[("pyproject.toml", PYPROJECT), ("app.py", clean)]);
    let output = spidder(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "Checked 1 file: no problems.\n");

    let warned = r#"from spidder import component, div

@component
def App(tone: str = "red"):
    return div("hi", className=f"bg-{tone}-100")
"#;
    let dir = project("warned", &[("app.py", warned)]);
    let output = spidder(&dir, &["check", "--json"]);
    let json = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{json}");
    assert!(json.contains(r#""severity":"warning","file":"app.py","line":5,"#), "{json}");
    assert!(json.contains(r#""code":"assembled-class-name""#), "{json}");
}

/// A field that isn't in a type of another file, as after a rename in the
/// backend and `spidder api`.
#[test]
fn an_unknown_field_is_a_warning_with_the_name_that_was_meant() {
    let api = "from typing import TypedDict\n\nclass Product(TypedDict):\n    id: int\n    in_stock: int\n";
    let app = r#"from spidder import component, div, fetch, p
from api import Product

@component
def App():
    data, loading, error = fetch("/api/product")
    product: Product | None = data
    return div(p(f"{product['stock']} left") if product else None)
"#;
    let dir = project("fields", &[("pyproject.toml", PYPROJECT), ("app.py", app), ("api.py", api)]);
    let output = spidder(&dir, &["check"]);
    let said = "warning: app.py:8: `Product` has no field `stock`, did you mean `in_stock`?";
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), format!("{said}\n\nChecked 2 files: 1 warning.\n"));

    let json = stdout(&spidder(&dir, &["check", "--json"]));
    let at = r#""file":"app.py","line":8,"column":29,"end_line":8,"end_column":36,"code":"unknown-field""#;
    assert!(json.contains(at) && json.contains(r#""suggestion":"'in_stock'"}"#), "{json}");

    let built = spidder(&dir, &["build", "--no-prerender", "--no-css"]);
    assert!(built.status.success());
    assert!(String::from_utf8_lossy(&built.stderr).contains(said));
}

/// The whole name is what the warning is about, dashes and colons too.
#[test]
fn a_misspelled_class_is_a_warning_with_the_name_that_was_meant() {
    let app = r#"from spidder import component, button, div
from looks import BOX

@component
def App():
    return div[f"{BOX} row"](button["p-4 hovr:bg-blue-600 text-white"]("Save"))
"#;
    let looks = "BOX = \"flex itms-center\"\n";
    let dir = project("classes", &[("pyproject.toml", PYPROJECT), ("app.py", app), ("looks.py", looks)]);
    let output = spidder(&dir, &["check"]);
    let said = [
        "warning: app.py:6: Tailwind has no class `hovr:bg-blue-600`, did you mean `hover:bg-blue-600`?",
        "warning: looks.py:1: Tailwind has no class `itms-center`, did you mean `items-center`?",
    ];
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(stdout(&output), format!("{}\n\n{}\n\nChecked 2 files: 2 warnings.\n", said[0], said[1]));

    let json = stdout(&spidder(&dir, &["check", "--json"]));
    let at = r#""file":"app.py","line":6,"column":42,"end_line":6,"end_column":58,"code":"unknown-class""#;
    assert!(json.contains(at) && json.contains(r#""suggestion":"hover:bg-blue-600"}"#), "{json}");

    let built = spidder(&dir, &["build", "--no-prerender", "--no-css"]);
    assert!(built.status.success());
    assert!(said.iter().all(|said| String::from_utf8_lossy(&built.stderr).contains(said)), "{built:?}");
}

/// The names of a type's fields can come from a backend's description, by
/// `spidder api`, and a message is printed in a terminal.
#[test]
fn a_name_in_a_message_cannot_act_in_the_terminal() {
    let app = r#"from typing import TypedDict
from spidder import component, div

Odd = TypedDict("Odd", {"a\x1b]0;title\x07b": str, "c\u202ed\nerror: e": str, "👩‍💻 नाम": str})

@component
def App():
    odd: Odd = ODD
    return div(odd["zzz"])
"#;
    for (i, wrong) in [r#"Odd(zzz="")"#, "Odd()", r#"{"zzz": ""}"#].iter().enumerate() {
        let dir = project(&format!("plain{i}"), &[("app.py", &app.replace("ODD", wrong))]);
        for args in [&["check", "app.py"][..], &["build", "app.py", "--no-prerender", "--no-css"]] {
            let output = spidder(&dir, args);
            let said = stdout(&output) + &String::from_utf8_lossy(&output.stderr);
            assert!(said.contains(r"`a\u{1b}]0;title\u{7}b`"), "{wrong}: {said:?}");
            assert!(!said.contains(|c: char| c.is_control() && c != '\n' || c == '\u{202e}'), "{wrong}: {said:?}");
            assert!(!said.contains("\nerror: e"), "{wrong}: {said:?}");
            // Letters of every language, and joined emoji, are shown as they are.
            assert!(!said.contains("नाम") || said.contains("👩‍💻 नाम"), "{wrong}: {said:?}");
        }
    }
}

#[test]
fn media_warnings_are_reported_and_do_not_fail() {
    let warned = r#"from spidder import component, div, img, video

@component
def App():
    return div(
        img(src="/cat.jpg"),
        video(src="/intro.mp4", autoplay=True),
        img(src="/line.svg", alt=""),
    )
"#;
    let dir = project("media-warned", &[("app.py", warned)]);
    let output = spidder(&dir, &["check", "--json"]);
    let json = stdout(&output);
    assert_eq!(output.status.code(), Some(0), "{json}");
    assert!(json.contains(r#""severity":"warning","file":"app.py","line":6,"#), "{json}");
    assert!(json.contains(r#""code":"missing-alt""#), "{json}");
    assert!(json.contains(r#""line":7,"#) && json.contains(r#""code":"autoplay-with-sound""#), "{json}");
    assert_eq!(json.matches(r#""code":"missing-alt""#).count(), 1, "alt=\"\" is fine: {json}");
}

#[test]
fn a_new_project_checks_clean() {
    let dir = project("new", &[]);
    std::fs::create_dir_all(&dir).unwrap();
    assert!(spidder(&dir, &["new", "myapp"]).status.success());
    let output = spidder(&dir.join("myapp"), &["check"]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert!(stdout(&output).ends_with(": no problems.\n"), "{}", stdout(&output));
}

#[test]
fn a_file_the_app_imports_is_checked_from_the_apps_folder() {
    // `from parts.card` means `<app folder>/parts/card.py` in every file,
    // and a file of helpers needs no component of its own.
    let card = "from spidder import component, div\nfrom parts.text import shout\n\n@component\ndef Card(title: str):\n    return div(shout(title))\n";
    let text = "def shout(text: str) -> str:\n    return text.upper() + \"!\"\n";
    let app = "from spidder import component, div\nfrom parts.card import Card\n\n@component\ndef App():\n    return div(Card(\"hi\"))\n";
    let dir = project(
        "nested",
        &[("pyproject.toml", PYPROJECT), ("app.py", app), ("parts/card.py", card), ("parts/text.py", text)],
    );
    let output = spidder(&dir, &["check", "parts/card.py", "parts/text.py"]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));
    assert_eq!(stdout(&output), "Checked 2 files: no problems.\n");

    // From inside the folder too.
    let output = spidder(&dir.join("parts"), &["check", "card.py"]);
    assert_eq!(output.status.code(), Some(0), "{}", stdout(&output));

    // The entry file must have a component to show.
    let dir = project("entry", &[("pyproject.toml", PYPROJECT), ("app.py", text)]);
    let output = spidder(&dir, &["check"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(stdout(&output).contains("no `@component`"), "{}", stdout(&output));
}

#[test]
fn a_file_two_named_files_import_is_reported_once() {
    let dir = project("twice", &[("pyproject.toml", PYPROJECT), ("app.py", APP), ("parts.py", PARTS)]);
    let output = spidder(&dir, &["check", "app.py", "parts.py"]);
    let text = stdout(&output);
    assert_eq!(text.matches("--> parts.py:4:16").count(), 1, "{text}");
    assert!(text.ends_with("Checked 2 files: 3 errors.\n"), "{text}");
}

#[test]
fn syntax_errors_and_mistakes_in_the_command() {
    let dir = project("syntax", &[("app.py", "from spidder import component\n\n@component\ndef App(:\n")]);
    let output = spidder(&dir, &["check", "--json"]);
    let json = stdout(&output);
    assert_eq!(output.status.code(), Some(1), "{json}");
    assert!(json.contains(r#""line":4,"#) && json.contains(r#""code":"syntax""#), "{json}");

    let output = spidder(&dir, &["check", "missing.py"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot find missing.py"));

    let output = spidder(&dir, &["check", "--strict"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn a_misspelling_comes_with_what_it_is_closest_to() {
    let card = "from spidder import component, div\n\n\n@component\ndef Card(title: str):\n    return div(title)\n";
    let head = "from spidder import component, state, div, button, p\nfrom card import Card\n\n\n@component\ndef App():\n    count, set_count = state(0)\n";
    // (the line, what is misspelled, what is suggested)
    let cases = [
        ("    return p(f\"{coutn}\")", "coutn", Some("count")),
        ("    return Card(titel=\"x\")", "titel", Some("title")),
        ("    return buton(\"x\")", "buton", Some("button")),
        ("    return Crad(\"x\")", "Crad", Some("Card")),
        ("    return button(\"+\", on_click=lambda: set_cuont(count + 1))", "set_cuont", Some("set_count")),
        // Too far from anything, or more likely a missing import.
        ("    return p(totl)", "totl", None),
        ("    return Table(\"x\")", "Table", None),
    ];
    for (index, (line, wrong, right)) in cases.into_iter().enumerate() {
        let app = format!("{head}{line}\n");
        let dir = project(&format!("suggest-{index}"), &[("pyproject.toml", PYPROJECT), ("app.py", &app), ("card.py", card)]);
        let json = stdout(&spidder(&dir, &["check", "--json"]));
        // The span is the misspelled name, so an editor can replace it.
        let column = line.find(wrong).unwrap() + 1;
        let place = format!(r#""line":8,"column":{column},"end_line":8,"end_column":{}"#, column + wrong.len());
        assert!(json.contains(&place), "{wrong}: {place} in {json}");
        let suggestion = match right {
            Some(right) => format!(r#","suggestion":"{right}"}}"#),
            None => r#","suggestion":null}"#.to_string(),
        };
        assert!(json.contains(&suggestion), "{wrong}: {json}");
        // `spidder check` and `spidder build` say it too.
        let report = String::from_utf8_lossy(&spidder(&dir, &["check"]).stderr).to_string()
            + &stdout(&spidder(&dir, &["check"]));
        match right {
            Some(right) => assert!(report.contains(&format!("= help: did you mean `{right}`?")), "{report}"),
            None => assert!(!report.contains("help:"), "{report}"),
        }
    }
    // An import of a name its module does not define.
    let dir = project("suggest-import", &[("pyproject.toml", PYPROJECT), ("app.py", "from card import Crad\n"), ("card.py", card)]);
    let json = stdout(&spidder(&dir, &["check", "--json"]));
    assert!(json.contains(r#""line":1,"column":18,"end_line":1,"end_column":22,"code":"no-such-component""#), "{json}");
    assert!(json.contains(r#","suggestion":"Card"}"#), "{json}");
}
