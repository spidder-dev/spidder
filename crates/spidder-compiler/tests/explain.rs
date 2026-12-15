//! `spidderc explain`: every live value and the wires it drives.

use spidder_compiler::explain::explain;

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
