//! `spidder docs`, and the README's examples, which it prints.
//!
//! Every example in the README with a component in it compiles, with no
//! warning. An AI tool copies them, and so do people. What an example leaves
//! out is in a comment above it:
//!
//! ```text
//! <!-- example
//! PEOPLE = [{"id": 1, "name": "Ada"}]      lines to put before it
//! -->
//! <!-- example store.py                    another file of the app
//! ...
//! -->
//! ```
//!
//! Its imports from spidder may be left out: they are added here.

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::{Command, Output};

const README: &str = include_str!("../../../README.md");

struct Example {
    line: usize,
    code: String,
    before: String,
    files: Vec<(String, String)>,
}

fn examples() -> Vec<Example> {
    let mut found = Vec::new();
    let (mut before, mut files) = (String::new(), Vec::new());
    let mut lines = README.lines().enumerate();
    while let Some((at, line)) = lines.next() {
        if let Some(file) = line.strip_prefix("<!-- example") {
            let text: String = lines.by_ref().map(|(_, l)| l).take_while(|l| *l != "-->").flat_map(|l| [l, "\n"]).collect();
            match file.trim() {
                "" => before.push_str(&text),
                file => files.push((file.to_string(), text)),
            }
        } else if line.starts_with("```") {
            let code: String = lines.by_ref().map(|(_, l)| l).take_while(|l| !l.starts_with("```")).flat_map(|l| [l, "\n"]).collect();
            let (before, files) = (std::mem::take(&mut before), std::mem::take(&mut files));
            if line == "```python" && code.contains("@component") {
                found.push(Example { line: at + 1, code, before, files });
            } else {
                assert!(before.is_empty() && files.is_empty(), "README.md:{}: `<!-- example` stands before no example with a component", at + 1);
            }
        } else {
            assert!(before.is_empty() && files.is_empty(), "README.md:{}: `<!-- example` goes right above its example", at + 1);
        }
    }
    found
}

/// The names a module defines: `def NAME`, `class NAME`.
fn defined(source: &str) -> BTreeSet<String> {
    source
        .lines()
        .filter_map(|line| line.strip_prefix("def ").or(line.strip_prefix("class ")))
        .map(|rest| rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect())
        .collect()
}

/// `code` without its comments and the text of its strings.
fn words(code: &str) -> BTreeSet<String> {
    let mut words = BTreeSet::new();
    for line in code.lines() {
        let mut quote = None;
        let mut word = String::new();
        for c in line.chars().chain([' ']) {
            match quote {
                // An f-string's `{name}` is code.
                Some((q, _)) if c == q => quote = None,
                Some((q, _)) if c == '{' => quote = Some((q, true)),
                Some((q, _)) if c == '}' => quote = Some((q, false)),
                Some((_, false)) => continue,
                _ => {}
            }
            if c.is_alphanumeric() || c == '_' {
                word.push(c);
                continue;
            }
            // `children=[...]` and `event.key` are not names of spidder's.
            if !word.is_empty() && c != '=' {
                words.insert(std::mem::take(&mut word));
            }
            word.clear();
            match c {
                '#' if quote.is_none() => break,
                '"' if quote.is_none() => quote = Some((c, false)),
                _ => {}
            }
        }
    }
    words
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-docs-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn spidder(args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_spidder"));
    command.args(args);
    command
}

fn text(output: &Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

#[test]
fn every_example_in_the_readme_compiles() {
    let spidder_names: BTreeSet<String> =
        [include_str!("../../../python/spidder/elements.py"), include_str!("../../../python/spidder/reactive.py")]
            .iter()
            .flat_map(|source| defined(source))
            .collect();
    let ui_names = defined(include_str!("../library/spidder_ui.py"));
    let examples = examples();
    assert!(examples.len() >= 17, "only {} examples found", examples.len());
    let mut failed = String::new();
    for example in examples {
        let own = defined(&format!("{}{}", example.before, example.code));
        let imported: BTreeSet<String> = format!("{}{}", example.before, example.code)
            .lines()
            .filter_map(|line| line.strip_prefix("from ")?.split_once(" import ").map(|(_, names)| words(names)))
            .flatten()
            .collect();
        let missing: Vec<String> =
            words(&format!("{}{}", example.before, example.code)).into_iter().filter(|w| !own.contains(w) && !imported.contains(w)).collect();
        let mut app = String::new();
        for (module, names) in [("spidder", &spidder_names), ("spidder.ui", &ui_names)] {
            let from: Vec<&str> = missing
                .iter()
                .filter(|w| names.contains(*w) && !(module == "spidder.ui" && spidder_names.contains(*w)))
                .map(String::as_str)
                .collect();
            if !from.is_empty() {
                app.push_str(&format!("from {module} import {}\n", from.join(", ")));
            }
        }
        app.push_str(&example.before);
        app.push_str(&example.code);
        let dir = folder(&format!("readme-{}", example.line));
        std::fs::write(dir.join("app.py"), &app).unwrap();
        for (file, source) in &example.files {
            std::fs::write(dir.join(file), source).unwrap();
        }
        let output = spidder(&["check"]).current_dir(&dir).output().unwrap();
        if !output.status.success() || !text(&output).contains("no problems") {
            failed.push_str(&format!("README.md:{}:\n{}\n", example.line, text(&output)));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(failed.is_empty(), "{failed}");
}

/// The README says how small a counter is. The runtime grows from release to
/// release, so the number is measured again here.
#[test]
fn the_size_of_a_counter_in_the_readme_is_still_true() {
    let kb = |text: &str, before: &str, after: &str| -> f64 {
        let number = text.split_once(before).and_then(|(_, rest)| rest.split_once(after)).map(|(number, _)| number);
        number.and_then(|n| n.parse().ok()).unwrap_or_else(|| panic!("no size between `{before}` and `{after}` in:\n{text}"))
    };
    let said = kb(README, "A counter is about ", " KB gzipped");
    let dir = folder("counter-size");
    std::fs::write(dir.join("counter.py"), include_str!("../../../examples/counter.py")).unwrap();
    let output = spidder(&["build", "counter.py", "--no-prerender", "--no-css"]).current_dir(&dir).output().unwrap();
    let report = text(&output);
    let built = report.lines().find(|line| line.contains("counter.js (")).unwrap_or_else(|| panic!("{report}"));
    let measured = kb(built, " KB, ", " KB gzipped");
    assert!((said - measured).abs() < 0.25, "README.md says a counter is {said} KB gzipped, and it is {measured} KB: change the README");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The example AI tools copy, in the `AGENTS.md` of every project.
#[test]
fn the_example_in_agents_md_compiles() {
    let guide = include_str!("../src/cli/agents.md");
    let example = guide.split("```python\n").nth(1).and_then(|rest| rest.split("```").next()).unwrap();
    let dir = folder("agents-example");
    std::fs::write(dir.join("app.py"), example).unwrap();
    let output = spidder(&["check"]).current_dir(&dir).output().unwrap();
    assert!(text(&output).contains("no problems"), "{}", text(&output));
}

#[test]
fn docs_lists_pages_and_prints_them() {
    let list = spidder(&["docs"]).output().unwrap();
    let list = text(&list);
    for part in ["getting-started", "    sending-data", "DataTable", concat!("spidder ", env!("CARGO_PKG_VERSION"))] {
        assert!(list.contains(part), "no {part} in:\n{list}");
    }
    let page = text(&spidder(&["docs", "forms", "Select"]).output().unwrap());
    assert!(page.starts_with("# Forms\n") && page.contains("from spidder.ui import Select\n\ndef Select("), "{page}");
}

#[test]
fn a_word_nothing_mentions_and_an_option_are_mistakes() {
    let output = spidder(&["docs", "xyzzy"]).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(text(&output).contains("Nothing in the docs mentions `xyzzy`"), "{}", text(&output));
    let output = spidder(&["docs", "--json"]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
}

/// `spidder docs everyday-python | head -1` closes the pipe early.
#[cfg(unix)]
#[test]
fn a_reader_may_stop_early() {
    let command = format!("{} docs everyday-python pages testing status | head -1", env!("CARGO_BIN_EXE_spidder"));
    let output = Command::new("bash").args(["-c", &format!("{command}; exit ${{PIPESTATUS[0]}}")]).output().unwrap();
    assert_eq!(text(&output), "# Everyday Python\n");
    assert!(output.status.success());
}
