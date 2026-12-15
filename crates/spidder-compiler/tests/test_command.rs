//! `spidder test`: finding test files, the report, and the exit status.
//!
//! The runs need a browser on this machine (CI's has Chrome). Without one,
//! they say so and pass; what needs none, the errors, always runs.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn spidder(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spidder"))
        .args(args)
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .output()
        .expect("run spidder")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

/// A project for one test: `files` written in a new, empty folder.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-test-command-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, contents) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }
    dir
}

/// Whether a browser `spidder test` can use is installed.
fn browser() -> bool {
    let on_path = |name: &str| {
        std::env::var_os("PATH")
            .is_some_and(|path| std::env::split_paths(&path).any(|folder| folder.join(name).is_file()))
    };
    let found = std::env::var_os("SPIDDER_BROWSER").is_some()
        || ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "microsoft-edge", "firefox"]
            .iter()
            .any(|name| on_path(name))
        || Path::new("/Applications/Google Chrome.app").exists();
    if !found {
        eprintln!("no browser installed: skipped");
    }
    found
}

const COUNTER: &str = r#"from spidder import button, component, div, p, state


@component
def Counter():
    count, set_count = state(0)
    return div(p(f"{count}"), button("Add", on_click=lambda: set_count(count + 1)))
"#;

const TESTS: &str = r#"from spidder.testing import render, click
from components.counter import Counter


def add(screen):
    click(screen.find(role="button", name="Add"))


def test_starts_at_zero():
    screen = render(Counter())
    assert screen.has(text="0")


def test_adds():
    screen = render(Counter())
    add(screen)
    assert screen.find(css="p").text == "1"


def test_adds_wrongly():
    screen = render(Counter())
    add(screen)
    assert screen.find(css="p").text == "5"
"#;

fn counter_project(name: &str) -> PathBuf {
    project(
        name,
        &[
            ("components/counter.py", COUNTER),
            ("tests/test_counter.py", TESTS),
            // A backend's pytest tests: not spidder's, so left alone.
            ("api/test_api.py", "import fastapi\n\ndef test_api():\n    assert True\n"),
            // Nothing is looked for in folders like these.
            ("node_modules/pkg/test_x.py", "from spidder.testing import render\n"),
            (".venv/lib/test_y.py", "from spidder.testing import render\n"),
        ],
    )
}

#[test]
fn runs_each_test_and_reports_what_failed_where() {
    if !browser() {
        return;
    }
    let dir = counter_project("report");
    let run = spidder(&dir, &["test"]);
    let out = text(&run.stdout);
    assert_eq!(run.status.code(), Some(1), "{out}\n{}", text(&run.stderr));
    assert!(out.contains("spidder test: 3 tests in 1 file"), "{out}");
    assert!(out.contains("tests/test_counter.py ..F"), "{out}");
    assert!(out.contains("FAILED tests/test_counter.py::test_adds_wrongly"), "{out}");
    assert!(out.contains("tests/test_counter.py:23\n    assert screen.find(css=\"p\").text == \"5\""), "{out}");
    assert!(out.contains("AssertionError: assert '1' == '5'"), "{out}");
    assert!(out.contains("1 failed, 2 passed in "), "{out}");

    // -k picks by name; all passing is 0.
    let run = spidder(&dir, &["test", "-k", "zero or (adds and not wrongly)"]);
    assert_eq!(run.status.code(), Some(0), "{}", text(&run.stdout));
    assert!(text(&run.stdout).contains("2 passed in "), "{}", text(&run.stdout));
}

#[test]
fn json_has_each_test() {
    if !browser() {
        return;
    }
    let dir = counter_project("json");
    let run = spidder(&dir, &["test", "--json"]);
    let out = text(&run.stdout);
    assert_eq!(run.status.code(), Some(1), "{out}");
    assert!(out.starts_with("{\"browser\": ") && out.trim_end().ends_with("]}"), "only the JSON: {out}");
    assert!(out.contains("\"passed\": 2, \"failed\": 1"), "{out}");
    assert!(out.contains("{\"file\": \"tests/test_counter.py\", \"name\": \"test_adds\", \"outcome\": \"passed\""), "{out}");
    assert!(
        out.contains("\"error\": \"AssertionError\", \"message\": \"assert '1' == '5'\", \"line\": 23, \"code\": \"assert screen.find(css=\\\"p\\\").text == \\\"5\\\"\""),
        "{out}"
    );
}

#[test]
fn a_test_imports_beside_itself_then_from_the_root() {
    if !browser() {
        return;
    }
    let dir = project(
        "imports",
        &[
            ("components/counter.py", COUNTER),
            ("tests/steps.py", "def button_text():\n    return \"Add\"\n"),
            (
                "tests/test_steps.py",
                "from spidder.testing import render, click\nfrom components.counter import Counter\nfrom steps import button_text\n\n\ndef test_x():\n    screen = render(Counter())\n    click(screen.find(text=button_text()))\n    assert screen.has(text=\"1\")\n",
            ),
        ],
    );
    let run = spidder(&dir, &["test", "tests/test_steps.py"]);
    assert_eq!(run.status.code(), Some(0), "{}\n{}", text(&run.stdout), text(&run.stderr));
}

#[test]
fn says_why_no_test_ran() {
    // Nothing to run: 5, as pytest.
    let empty = project("empty", &[("app.py", COUNTER)]);
    let run = spidder(&empty, &["test"]);
    assert_eq!(run.status.code(), Some(5));
    let said = text(&run.stderr);
    assert!(said.contains("no tests found. A test file is named test_*.py"), "{said}");
    assert!(said.contains("https://spidder.in/docs/testing"), "{said}");

    let dir = counter_project("errors");
    let run = spidder(&dir, &["test", "-k", "nothing_like_this"]);
    assert_eq!(run.status.code(), Some(5));
    assert!(text(&run.stderr).contains("no tests match -k"), "{}", text(&run.stderr));

    // A test file that does not compile: its error, and no run.
    std::fs::write(dir.join("tests/test_broken.py"), "from spidder.testing import render\n\ndef test_x():\n    render(Nothing())\n").unwrap();
    let run = spidder(&dir, &["test"]);
    assert_eq!(run.status.code(), Some(2));
    let err = text(&run.stderr);
    assert!(err.contains("tests/test_broken.py:4"), "{err}");
    assert!(err.contains("a test file did not compile, so no test ran"), "{err}");
    std::fs::remove_file(dir.join("tests/test_broken.py")).unwrap();

    // What was asked for makes no sense: 2, with the usage.
    for (args, expected) in [
        (&["test", "--fast"][..], "spidder test has no option --fast"),
        (&["test", "-k"][..], "-k takes what to run"),
        (&["test", "-k", "cart and"][..], "-k: an expression ended too soon"),
        (&["test", "--open", "--json"][..], "--open runs the tests in your own browser"),
        (&["test", "components/counter.py"][..], "is not a test file: name it test_*.py"),
        (&["test", "tests/test_nothing.py"][..], "tests/test_nothing.py does not exist"),
        (&["test", "--browser", "netscape"][..], "no browser called `netscape`"),
    ] {
        let run = spidder(&dir, args);
        assert_eq!(run.status.code(), Some(2), "{args:?}");
        assert!(text(&run.stderr).contains(expected), "{args:?}: {}", text(&run.stderr));
    }

    // The test it shows passes, as it is, in a project `spidder new` makes.
    if !browser() {
        return;
    }
    let example: String = said
        .lines()
        .skip_while(|line| !line.contains("from spidder.testing"))
        .take_while(|line| !line.starts_with("How to"))
        .map(|line| format!("{}\n", line.strip_prefix("    ").unwrap_or(line)))
        .collect();
    let new = project("new", &[]);
    std::fs::create_dir_all(&new).unwrap();
    assert!(spidder(&new, &["new", "app"]).status.success());
    std::fs::write(new.join("app/tests/test_counter.py"), &example).unwrap();
    let run = spidder(&new.join("app"), &["test"]);
    assert_eq!(run.status.code(), Some(0), "{example}\n{}\n{}", text(&run.stdout), text(&run.stderr));
}
