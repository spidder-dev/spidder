//! `spidderc explain`: every live value and the wires it drives.

use spidder_compiler::explain::{explain, explain_json};

const APP: &str = r#"from typing import Callable

@component
def Badge(label: str, tone: str = "slate"):
    return span(label, className=f"bg-{tone}-100")

@component
def Row(item: dict, on_delete: Callable[[int], None]):
    return li(item["text"], button("x", on_click=lambda: on_delete(item["id"])))

@component
def App():
    items, set_items = state([])
    next_id, set_next_id = state(1)
    unused, set_unused = state(0)
    return div(
        h1(f"{len(items)} items"),
        Badge("static"),
        p("Nothing yet") if not items else ul([
            Row(i, key=i["id"], on_delete=lambda id: set_items([x for x in items if x["id"] != id]))
            for i in items
        ]),
        button("Add", on_click=lambda: set_next_id(next_id + 1)),
    )
"#;

fn report() -> String {
    explain(APP, "app.py").expect("should explain")
}

/// The lines of `report` under the heading that starts with `heading`.
fn section<'r>(report: &'r str, heading: &str) -> Vec<&'r str> {
    report
        .lines()
        .skip_while(|line| !line.starts_with(heading))
        .skip(1)
        .take_while(|line| line.starts_with("  "))
        .collect()
}

#[test]
fn props_wire_to_the_nodes_that_read_them() {
    let report = report();
    let badge = section(&report, "Badge (line 4)");
    assert_eq!(badge[0], "  label  prop, line 4", "{report}");
    assert!(badge[1].starts_with("    → text in <span>") && badge[1].ends_with("line 5"), "{report}");
    assert!(badge[3].starts_with("    → class of <span>"), "{report}");
}

#[test]
fn state_lists_each_wire_with_its_line() {
    let report = report();
    let app = section(&report, "App (line 12)");
    assert_eq!(app[0], "  items  state, line 13", "{report}");
    assert!(app[1].starts_with("    → text in <h1>") && app[1].ends_with("line 17"), "{report}");
    assert!(app[2].contains("whether <p> or <ul> shows") && app[2].ends_with("line 19"), "{report}");
    assert!(app[3].contains("which rows the list in <ul> has"), "{report}");
    assert!(app[3].ends_with("(while <ul> shows)"), "a conditional write says so:\n{report}");
}

#[test]
fn row_items_are_live_inside_their_row() {
    let report = report();
    let app = section(&report, "App (line 12)");
    let row = app.iter().position(|line| line.starts_with("  i  row item of the list in <ul>"));
    let row = row.expect("the row item is listed");
    assert!(app[row + 1].contains("prop `item` of Row"), "{report}");
    assert!(app[row + 1].ends_with("(while <ul> shows, in each row)"), "contexts nest:\n{report}");
}

#[test]
fn values_off_the_page_are_called_out() {
    let report = report();
    let app = section(&report, "App (line 12)");
    let next = app.iter().position(|line| line.starts_with("  next_id")).expect("listed");
    assert_eq!(app[next + 1], "    · not on the page: only event handlers read it", "{report}");
    let unused = app.iter().position(|line| line.starts_with("  unused")).expect("listed");
    assert_eq!(app[unused + 1], "    · never read", "{report}");
}

#[test]
fn callbacks_and_constants_are_not_live() {
    let report = report();
    // `on_delete` is a function, not a value that changes.
    assert!(!report.contains("on_delete  prop"), "{report}");
    // `Badge("static")` still wires the prop inside Badge, but nothing in App.
    assert!(!section(&report, "App (line 12)").iter().any(|line| line.contains("of Badge")), "{report}");
}

#[test]
fn summary_counts_values_wires_and_static_nodes() {
    let report = report();
    assert!(report.contains("3 components · 7 live values · 7 wires"), "{report}");
    assert!(report.contains("No component re-runs."), "{report}");
}

#[test]
fn errors_are_compile_errors() {
    let err = explain("@component\ndef App():\n    return p(nope)\n", "app.py").expect_err("rejects");
    assert!(err.to_string().contains("`nope` is not defined"));
}

#[test]
fn fetched_values_and_lifetime_reads_are_explained() {
    let source = r#"@component
def Users():
    user_id, set_user_id = state(1)
    ticks, set_ticks = state(0)
    every(1, lambda: set_ticks(ticks + 1))
    user, loading, error = fetch(f"/api/users/{user_id}")
    return p(user["name"] if user else "-")
"#;
    let report = explain(source, "app.py").expect("explains");
    let users = section(&report, "Users (line 2)");
    let at = |name: &str| users.iter().position(|line| line.starts_with(&format!("  {name}  "))).expect(name);
    // The URL is a wire: changing user_id fetches again.
    assert!(users[at("user_id") + 1].contains("the URL `user` fetches"), "{report}");
    // A value only a timer reads is not on the page, and is not unused.
    assert_eq!(users[at("ticks") + 1], "    · not on the page: only event handlers read it", "{report}");
    // Values fetch fills in are labelled as such.
    assert!(users[at("user")].contains("fetched, line 6"), "{report}");
    assert!(users[at("loading") + 1].ends_with("never read"), "{report}");
}

#[test]
fn computed_values_are_live_and_wired_from_what_they_read() {
    let source = "@component\ndef C():\n    items, set_items = state([1])\n    total = sum(items)\n    return p(total)\n";
    let report = explain(source, "app.py").expect("explains");
    let items = section(&report, "  items  state, line 3");
    assert!(items.iter().any(|line| line.contains("`total`, computed") && line.contains("line 4")), "{report}");
    let total = section(&report, "  total  computed, line 4");
    assert!(total.iter().any(|line| line.contains("text in <p>")), "{report}");
}

#[test]
fn unpacked_rows_are_shown_by_their_names() {
    let source = "@component\ndef C():\n    items, set_items = state([\"a\"])\n    return ul([li(f\"{i}. {item}\", key=item) for i, item in enumerate(items, 1)])\n";
    let report = explain(source, "app.py").expect("explains");
    assert!(report.contains("  i, item  row item of the list in <ul>, line 4"), "{report}");
    assert!(!report.contains("__item"), "an internal name leaked:\n{report}");
    let row = section(&report, "  i, item  row item");
    assert!(row.iter().any(|line| line.contains("text in <li>") && line.contains("(in each row)")), "{report}");
}

#[test]
fn shared_state_shows_where_each_component_reads_it() {
    let source = r#"
cart, set_cart = state([])

@component
def Badge():
    return span(f"{len(cart)} in cart")

@component
def Add():
    return button("Add", on_click=lambda: set_cart(cart + ["tea"]))

@component
def Plain():
    return p("x")

@component
def Own():
    cart, set_cart = state(0)
    return p(cart)
"#;
    let report = explain(source, "app.py").expect("should explain");
    assert_eq!(section(&report, "Badge"), ["  cart  shared state", "    → text in <span>                           line 6"], "{report}");
    assert_eq!(section(&report, "Add"), ["  cart  shared state", "    · not on the page: only event handlers read it"], "{report}");
    // A component that does not read it does not list it.
    assert_eq!(section(&report, "Plain"), ["  no live values: built once, never written again"], "{report}");
    // A component's own value of the same name is its own.
    assert_eq!(section(&report, "Own"), ["  cart  state, line 18", "    → text in <p>                              line 19"], "{report}");
}

#[test]
fn use_shows_what_the_javascript_reads() {
    let source = r#"
@js("./chart.js")
def draw(element, points: list): ...

@component
def Chart():
    points, set_points = state([1])
    return div(use=lambda el: draw(el, points))
"#;
    let report = explain(source, "app.py").expect("should explain");
    assert_eq!(
        section(&report, "Chart"),
        ["  points  state, line 7", "    → the JavaScript `use=` gives <div>        line 8"],
        "{report}"
    );
}

#[test]
fn json_gives_each_value_its_kind_place_and_wires() {
    let json = explain_json(APP, "app.py").expect("should explain");
    assert_eq!(json.lines().count(), 1, "one line: {json}");
    assert!(json.starts_with(r#"{"version":1,"file":"app.py","components":[{"name":"Badge","line":4,"column":5,"values":["#), "{json}");
    // A prop is placed at its component; its wires at the element they write.
    assert!(
        json.contains(
            r#"{"name":"label","kind":"prop","detail":null,"line":4,"column":5,"handler_reads":0,"wires":[{"target":"text in <span>","line":5,"column":12,"context":null}]}"#
        ),
        "{json}"
    );
    // State: where it is made, and what reads it in handlers.
    assert!(
        json.contains(r#"{"name":"items","kind":"state","detail":null,"line":13,"column":5,"handler_reads":1,"wires":[{"target":"text in <h1>","line":17,"column":9,"context":null}"#),
        "{json}"
    );
    assert!(json.contains(r#"{"name":"unused","kind":"state","detail":null,"line":15,"column":5,"handler_reads":0,"wires":[]}"#), "{json}");
    // A row's item says whose it is, and its wires when they are written.
    assert!(json.contains(r#""kind":"row","detail":"the list in <ul>""#), "{json}");
    assert!(json.contains(r#""context":"while <ul> shows, in each row""#), "{json}");
    // The totals are the text report's.
    let report = explain(APP, "app.py").expect("should explain");
    let summary = report.lines().find(|line| line.contains(" component")).expect("a summary line");
    let numbers: Vec<&str> = summary.split(' ').filter(|word| word.parse::<usize>().is_ok()).collect();
    assert_eq!(numbers.len(), 3, "{summary}");
    assert!(
        json.contains(&format!(r#""totals":{{"components":{},"values":{},"wires":{},"#, numbers[0], numbers[1], numbers[2])),
        "{summary} / {json}"
    );
}

#[test]
fn json_columns_count_characters_and_places_it_lacks_are_null() {
    let source = r#"
cart, set_cart = state([])

@component
def Badge():
    return span("🕷️ 🕸", strong(f"{len(cart)}"))

@component
def Bare():
    label, set_label = state("x")
    return label
"#;
    let json = explain_json(source, "app.py").expect("should explain");
    // Shared state is made at the top of the file, not in the component.
    assert!(json.contains(r#"{"name":"cart","kind":"shared","detail":null,"line":null,"column":null,"#), "{json}");
    // `strong(` comes after a spider, a variation selector, a space and a
    // web in quotes: columns count characters, not their bytes.
    let line = source.lines().nth(5).unwrap();
    let at = line.find("strong(").unwrap();
    let column = line[..at].chars().count() + 1;
    assert!(column < at + 1, "the line has characters of more than one byte");
    assert!(
        json.contains(&format!(r#"{{"target":"text in <strong>","line":6,"column":{column},"context":null}}"#)),
        "{column}: {json}"
    );
    // Text with no element around it has no place of its own.
    assert!(json.contains(r#"{"target":"text","line":null,"column":null,"context":null}"#), "{json}");
}

#[test]
fn json_escapes_what_it_quotes() {
    let source = r#"
@component
def App():
    items, set_items = state([])
    return ul([li(item["a"]) for item in items])
"#;
    let json = explain_json(source, "dir \"x\"/app.py").expect("should explain");
    assert!(json.contains(r#""file":"dir \"x\"/app.py""#), "{json}");
}

#[test]
fn json_places_each_value_a_fetch_makes_at_its_own_name() {
    let source = r#"
@component
def Users():
    users, loading, error = fetch("/api/users")
    errors, set_errors = state(0)
    return div(p(f"{len(users)}"), p("Loading") if loading else p(f"{error} {errors}"))
"#;
    let json = explain_json(source, "app.py").expect("should explain");
    let line = source.lines().nth(3).unwrap();
    for name in ["users", "loading", "error"] {
        let column = line.find(&format!("{name},")).or_else(|| line.find(&format!("{name} ="))).unwrap() + 1;
        assert!(
            json.contains(&format!(r#"{{"name":"{name}","kind":"fetched","detail":null,"line":4,"column":{column},"#)),
            "{name} at {column}: {json}"
        );
    }
    // A name that contains another, `errors` and `error`, is not mistaken for it.
    assert!(json.contains(r#"{"name":"errors","kind":"state","detail":null,"line":5,"column":5,"#), "{json}");
}

#[test]
fn a_body_that_sets_names_again_shows_its_python_names() {
    let source = r#"
@component
def App():
    items, set_items = state([])
    hide, set_hide = state(False)
    shown = items
    if hide:
        shown = [i for i in items if i]
    left = 0
    for i in items:
        left += 1
    first, *rest = items
    def label(i):
        return f"{i} of {left}"
    return div(p(f"{left} {first} {rest}"), ul([li(label(i)) for i in shown]))
"#;
    let report = explain(source, "app.py").expect("should explain");
    // No JavaScript names: `shown$2`, `$values3`.
    assert!(!report.contains('$'), "{report}");
    let app = section(&report, "App");
    let at = |line: &str| app.iter().position(|found| *found == line).unwrap_or_else(|| panic!("{line}: {report}"));
    // What a block reads inside, `hide`, is a wire to what it sets.
    assert!(app[at("  hide  state, line 5") + 1].starts_with("    → `shown`, computed"), "{report}");
    // A constant the block sets again from scratch says so.
    assert_eq!(app[at("  left  computed, line 9") + 1], "    · set again on line 11 before anything reads it", "{report}");
    // Each value of an unpacking is read from what the right side reads.
    assert!(app[at("  items  state, line 4")..].iter().any(|line| line.starts_with("    → `rest`, computed")), "{report}");
}

#[test]
fn a_saved_state_says_so() {
    let source = "@component\ndef App():\n    name, set_name = saved_state(\"name\", \"\")\n    return input(value=name, on_input=set_name)\n";
    let report = explain(source, "app.py").expect("should explain");
    assert_eq!(section(&report, "App (line 2)")[0], "  name  saved state, line 3", "{report}");
}
