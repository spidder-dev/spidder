//! The warning for a field a `TypedDict` doesn't have.
//!
//! The files in `fields/` are read, never run. `right.py` and `hard.py` are
//! correct and must give nothing. In `wrong.py`, a comment at the end of a
//! line names each field of that line which isn't there.

use spidder_compiler::fields::{warnings, Source};

const LIBRARY: &str = include_str!("../library/spidder_ui.py");
const RIGHT: &str = include_str!("fields/right.py");
const HARD: &str = include_str!("fields/hard.py");
const WRONG: &str = include_str!("fields/wrong.py");

/// What is said about each file. A file imports those before it.
fn check(files: &[(&str, &str)]) -> Vec<Vec<String>> {
    let deps: Vec<(String, usize)> = files.iter().enumerate().map(|(i, (name, _))| (name.to_string(), i)).collect();
    let sources: Vec<Source> = files
        .iter()
        .enumerate()
        .map(|(i, (name, text))| Source { text, deps: &deps[..i], library: *name == "spidder.ui" })
        .collect();
    let found = warnings(&sources);
    files.iter().zip(found).map(|((_, text), found)| found.iter().map(|one| one.report(text, "f")).collect()).collect()
}

/// What is said about one body of code, with two types at hand.
fn say(body: &str) -> Vec<String> {
    let source = format!(
        "from typing import NotRequired, TypedDict\nclass Product(TypedDict):\n    id: int\n    in_stock: int\n    \
         full_name: str\n    note: NotRequired[str]\nclass Reset(TypedDict):\n    old_password: str\n    new_password: str\n{body}\n"
    );
    let found = check(&[("app", &source)]).remove(0);
    found.iter().map(|one| one.split_once(": `").map_or(one.clone(), |(_, message)| format!("`{message}"))).collect()
}

#[test]
fn right_code_is_never_marked() {
    let found = check(&[("spidder.ui", LIBRARY), ("right", RIGHT), ("hard", HARD)]);
    assert_eq!(found, [vec![], vec![], Vec::<String>::new()]);
    // A name in a `global` or `nonlocal` is left alone in its whole file, so
    // a case that uses one of these as well would test nothing.
    let loose: Vec<&str> = HARD.lines().filter_map(|line| line.trim().strip_prefix("global ").or(line.trim().strip_prefix("nonlocal "))).collect();
    assert_eq!(loose, ["current", "held"]);
}

/// `current` may hold anything once `change` ran, in every file.
#[test]
fn a_global_that_a_function_changes_is_not_followed() {
    let shop = "from typing import TypedDict\nclass Order(TypedDict):\n    id: int\ncurrent: Order = {\"id\": 1}\n";
    let change = "def change(row: dict):\n    global current\n    current = row\n";
    let page = "from shop import current\nprint(current[\"whatever\"])\n";
    assert_eq!(check(&[("shop", shop), ("page", page)])[1].len(), 1);
    assert_eq!(check(&[("shop", &format!("{shop}{change}")), ("page", page)]), [vec![], Vec::<String>::new()]);
}

#[test]
fn every_wrong_field_is_marked_and_nothing_else() {
    let found = check(&[("spidder.ui", LIBRARY), ("right", RIGHT), ("wrong", WRONG)]).remove(2);
    let marked: Vec<(usize, &str)> = found
        .iter()
        .map(|one| {
            let mut parts = one.split(':');
            let line = parts.nth(2).unwrap().parse().unwrap();
            (line, one.split("has no field `").nth(1).unwrap().split('`').next().unwrap())
        })
        .collect();
    let expected: Vec<(usize, &str)> = WRONG
        .lines()
        .enumerate()
        .filter_map(|(i, line)| Some((i + 1, line.split_once("  # ")?.1)))
        .flat_map(|(line, names)| names.split(' ').map(move |name| (line, name)))
        .collect();
    assert_eq!(marked, expected);
    assert!(marked.len() > 40);
}

#[test]
fn the_field_that_was_meant_is_named() {
    for (written, meant) in [
        // Renamed in the backend: a word more, less, or written another way.
        ("stock", "did you mean `in_stock`?"),
        ("inStock", "did you mean `in_stock`?"),
        ("in-stock", "did you mean `in_stock`?"),
        ("name", "did you mean `full_name`?"),
        ("product_id", "did you mean `id`?"),
        ("notes", "did you mean `note`?"),
        ("ID", "did you mean `id`?"),
        // Misspelt here.
        ("in_stok", "did you mean `in_stock`?"),
        ("ful_name", "did you mean `full_name`?"),
        ("nte", "did you mean `note`?"),
    ] {
        assert_eq!(say(&format!("def f(p: Product): return p['{written}']")), [format!("`Product` has no field `{written}`, {meant}")]);
    }
    // Two are as likely as each other.
    let two = "`Reset` has no field `password`, did you mean `old_password` or `new_password`?";
    assert_eq!(say("def f(r: Reset): return r['password']"), [two]);
    // Nothing is close: a wrong guess is worse than the list.
    for far in ["price", "kind", ""] {
        let list = format!("`Product` has no field `{far}`. It has `id`, `in_stock`, `full_name`, `note`");
        assert_eq!(say(&format!("def f(p: Product): return p['{far}']")), [list]);
    }
}

#[test]
fn a_field_that_may_be_missing_is_not_marked() {
    assert!(say("def f(p: Product): return p['note'], p.get('note')").is_empty());
    // Nor is leaving one out, even one that is needed.
    assert!(say("p: Product = {'id': 1}").is_empty());
}

#[test]
fn a_long_type_is_listed_in_part() {
    let fields: String = (0..30).map(|i| format!("    field{i:02}x: int\n")).collect();
    let source = format!("from typing import TypedDict\nclass Big(TypedDict):\n{fields}def f(b: Big): return b['zzz']\n");
    let found = check(&[("app", &source)]).remove(0);
    assert_eq!(found.len(), 1);
    assert!(found[0].ends_with("`field06x`, `field07x` and 22 more"), "{found:?}");
}

/// `spidder api` takes names from a backend's description, which anyone may
/// have written, and a warning is printed in a terminal.
#[test]
fn a_name_cannot_act_in_the_terminal() {
    let source = r#"from typing import TypedDict
Odd = TypedDict("Odd", {"a\x1b]0;title\x07b": int, "c\u202ed": int, "line\nbreak": int, "LONG": int})
def f(o: Odd): return o["zzz"], o["\x1b[2J"]
"#
    .replace("LONG", &"x".repeat(5000));
    let found = check(&[("app", &source)]).remove(0);
    assert_eq!(found.len(), 2);
    for one in &found {
        assert!(!one.contains(|c: char| c.is_control() || c == '\u{202e}'), "{one:?}");
        assert!(one.len() < 400, "{}", one.len());
    }
    assert!(found[0].contains(r"`a\u{1b}]0;title\u{7}b`, `c\u{202e}d`, `line\u{a}break`, `xxxxx"), "{}", found[0]);
}

/// Code that compiles must not fail for a warning.
#[test]
fn very_deep_code_is_left_alone() {
    let sum = vec!["'a'"; 40_000].join(" + ");
    let lists = format!("{}p['zzz']{}", "(".repeat(150), ")".repeat(150));
    let found = say(&format!("def f(p: Product): return {sum}\ndef g(p: Product): return {lists}"));
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_file_that_does_not_parse_and_a_library_say_nothing() {
    let typed = "from typing import TypedDict\nclass A(TypedDict):\n    id: int\ndef f(a: A): return a['idd']\n";
    assert_eq!(check(&[("spidder.ui", typed), ("b", &format!("{typed}def ("))]), [vec![], Vec::<String>::new()]);
    assert_eq!(check(&[("app", typed)])[0].len(), 1);
}

#[test]
fn what_a_saved_state_holds_is_followed_as_a_states_is() {
    for call in ["state(Product(", "saved_state(\"product\", Product("] {
        let body = format!(
            "from spidder import saved_state, state\ndef App():\n    p, set_p = {call}id=1, in_stock=2, full_name=\"\"))\n    return p[\"stock\"]"
        );
        assert_eq!(say(&body), ["`Product` has no field `stock`, did you mean `in_stock`?"], "{call}");
    }
}
