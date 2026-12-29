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

/// The name is found where it is written, in another file too.
#[test]
fn a_misspelled_style_is_a_warning_with_the_name_that_was_meant() {
    let app = r#"from spidder import component, button, div, p, state
from looks import CARD

EXTRA = {"sparkle": 1}

@component
def Panel(text: str, style: dict):
    return p(text, style={"color": "red", **style})

@component
def App():
    big, set_big = state(False)
    look = {"fontsize": 20} if big else {"font_size": 14}
    return div["p-4"](
        Panel("A component's own", style={"tone": "calm"}),
        p("Look", style=look | EXTRA),
        p("Text", style="colr: red"),
        button("Save", on_click=lambda: set_big(True), style=dict(colr="red")),
        style={**CARD, "backgroundColour": "white", "--tone": "red"},
    )
"#;
    let looks = "CARD = {\"max-widht\": 320, \"padding\": 8}\n";
    let dir = project("styles", &[("pyproject.toml", PYPROJECT), ("app.py", app), ("looks.py", looks)]);
    let output = spidder(&dir, &["check"]);
    let said = [
        "warning: app.py:4: CSS has no property `sparkle`, so it gives no style",
        "warning: app.py:13: CSS has no property `fontsize`, did you mean `font_size`?",
        "warning: app.py:18: CSS has no property `colr`, did you mean `color`?",
        "warning: app.py:19: CSS has no property `backgroundColour`, did you mean `backgroundColor`?",
        "warning: looks.py:1: CSS has no property `max-widht`, did you mean `max-width`?",
    ];
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(stdout(&output), format!("{}\n\nChecked 2 files: 5 warnings.\n", said.join("\n\n")));

    let json = stdout(&spidder(&dir, &["check", "--json"]));
    let at = r#""file":"app.py","line":18,"column":67,"end_line":18,"end_column":71,"code":"unknown-style""#;
    assert!(json.contains(at) && json.contains(r#""suggestion":"color"}"#), "{json}");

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

/// Components, each a `def` line and what it returns.
type Parts<'a> = &'a [(&'a str, &'a str)];

fn components(parts: Parts) -> String {
    let parts = parts.iter().map(|(def, view)| format!("\n@component\ndef {def}:\n    return {view}\n"));
    format!("from spidder import component, div, p, Router\n{}", parts.collect::<String>())
}

/// A page starts with the last component in its file.
#[test]
fn a_page_that_starts_with_a_piece_is_a_warning() {
    let warned: &[(Parts, &str)] = &[
        // The app is above a piece it uses, whether that needs a value or not.
        (
            &[("App()", "div(Field(\"Name\"))"), ("Field(label: str)", "p(label)")],
            "8: the page starts with `Field`, the last component in this file, not with `App`. Put `App` last",
        ),
        (
            &[("Shop()", "div(Footer())"), ("Footer()", "p(\"2027\")")],
            "8: the page starts with `Footer`, the last component in this file, not with `Shop`. Put `Shop` last",
        ),
        // It uses it as a page, or through another piece.
        (
            &[("App()", "Router({\"/\": Home})"), ("Home()", "p(\"home\")")],
            "8: the page starts with `Home`, the last component in this file, not with `App`. Put `App` last",
        ),
        (
            &[("Shop()", "div(Row())"), ("Row()", "div(Cell())"), ("Cell()", "p(\"1\")")],
            "12: the page starts with `Cell`, the last component in this file, not with `Shop`. Put `Shop` last",
        ),
        // `App` doesn't use the last one.
        (
            &[("App()", "p(\"a\")"), ("Old()", "p(\"b\")")],
            "8: the page starts with `Old`, the last component in this file, not with `App`. Put `App` last",
        ),
        // Two could be the app.
        (
            &[("Home()", "div(Foot())"), ("About()", "div(Foot())"), ("Foot()", "p(\"2027\")")],
            "12: the page starts with `Foot`, the last component in this file, which `About` uses. \
             Put the component to start with last",
        ),
        // Nothing uses it, and it needs values.
        (
            &[("Tree(depth: int)", "div(Tree(depth - 1) if depth > 0 else None)")],
            "4: the page starts with `Tree`, the last component in this file, and nothing gives it `depth`. \
             Put a component that uses it last, or give `depth` a default",
        ),
        (
            &[("Home()", "p(\"a\")"), ("Card(title: str, size: int, tone: str = \"\", *, note)", "p(title, tone, note, str(size))")],
            "8: the page starts with `Card`, the last component in this file, and nothing gives it `title`, `size` and `note`. \
             Put a component that uses it last, or give them defaults",
        ),
    ];
    let fine: &[Parts] = &[
        // The app last, also inside another.
        &[("Field(label: str)", "p(label)"), ("App()", "div(Field(\"Name\"))")],
        &[("App()", "p(\"a\")"), ("Frame(children)", "div(children)"), ("Root()", "Frame(children=[App()])")],
        // It shows without its children and its handler.
        &[("Pick(children, on_pick, tone: str = \"\")", "div(children, on_click=lambda: on_pick(), className=tone)")],
        // It shows itself, inside itself.
        &[("Tree(depth: int = 3)", "div(Tree(depth - 1) if depth > 0 else None)")],
        // Two that are apart, and no `App`.
        &[("One()", "p(\"1\")"), ("Two()", "p(\"2\")")],
    ];
    let cases = warned.iter().map(|(parts, said)| (*parts, format!("warning: app.py:{said}")));
    for (parts, said) in cases.chain(fine.iter().map(|parts| (*parts, String::new()))) {
        let source = components(parts);
        let dir = project("start", &[("pyproject.toml", PYPROJECT), ("app.py", &source)]);
        let checked = spidder(&dir, &["check"]);
        let expected = match said.as_str() {
            "" => "Checked 1 file: no problems.\n".to_string(),
            said => format!("{said}\n\nChecked 1 file: 1 warning.\n"),
        };
        assert_eq!((stdout(&checked), checked.status.code()), (expected, Some(0)), "{source}");
        let built = spidder(&dir, &["build", "--no-prerender", "--no-css"]);
        assert!(built.status.success(), "{source}");
        assert_eq!(String::from_utf8_lossy(&built.stderr).trim_end(), said, "{source}");
    }
}

/// Only the file a page starts from is asked for its last component.
#[test]
fn a_file_of_pieces_can_end_with_any_of_them() {
    let pieces = components(&[("App()", "div(Field(\"Name\"))"), ("Field(label: str)", "p(label)")]);
    let app = "from spidder import component\nfrom pieces import App\n\n@component\ndef Main():\n    return App()\n";
    let dir = project("pieces", &[("pyproject.toml", PYPROJECT), ("app.py", app), ("pieces.py", &pieces)]);
    assert_eq!(stdout(&spidder(&dir, &["check"])), "Checked 2 files: no problems.\n");
    assert_eq!(stdout(&spidder(&dir, &["check", "pieces.py"])), "Checked 1 file: no problems.\n");

    // In no project, a file with an `App` is taken for the app, and another
    // for the pieces of one.
    let named = |app: &str| pieces.replace("App", app);
    let test = format!("{pieces}\ndef test_name():\n    assert True\n");
    let dir = project("alone", &[("page.py", &pieces), ("cards.py", &named("Card")), ("test_page.py", &test)]);
    let json = stdout(&spidder(&dir, &["check", "--json", "page.py", "cards.py", "test_page.py"]));
    let at = r#""file":"page.py","line":8,"column":5,"end_line":8,"end_column":10,"code":"wrong-start""#;
    assert!(json.contains(at) && json.matches("wrong-start").count() == 1, "{json}");
}

/// A component with an error isn't known, and may be the app.
#[test]
fn the_last_component_is_not_judged_while_there_is_an_error() {
    let source = components(&[("Field(label: str)", "p(label)"), ("App()", "div(Field(\"Name\"), p(coutn))")]);
    let dir = project("error-in-app", &[("pyproject.toml", PYPROJECT), ("app.py", &source)]);
    let said = stdout(&spidder(&dir, &["check"]));
    assert!(said.contains("`coutn` is not defined") && said.ends_with("Checked 1 file: 1 error.\n"), "{said}");
}

/// With `--component`, the page starts with the one that was asked for.
#[test]
fn a_component_that_was_asked_for_is_the_one_that_was_meant() {
    let source = components(&[("App()", "div(Field(\"Name\"), Foot())"), ("Field(label: str)", "p(label)"), ("Foot()", "p(\"2027\")")]);
    let dir = project("asked", &[("app.py", &source)]);
    let build = |name: &str| {
        let built = spidder(&dir, &["build", "app.py", "--component", name, "--no-prerender", "--no-css"]);
        assert!(built.status.success(), "{built:?}");
        String::from_utf8_lossy(&built.stderr).trim_end().to_string()
    };
    assert_eq!((build("App"), build("Foot")), (String::new(), String::new()));
    let said = "warning: app.py:8: the page starts with `Field`, and nothing gives it `label`. \
                Start with a component that uses it, or give `label` a default";
    assert_eq!(build("Field"), said);
}
