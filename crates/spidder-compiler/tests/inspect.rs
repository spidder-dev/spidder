//! What `spidder dev` says of each element on the page: its line of Python,
//! what changes it, and which buttons do. tests/places.mjs compares the same
//! app's places with the page itself, in a browser.

use std::path::PathBuf;

use serde_json::{Value, json};
use spidder_compiler::inspect::inspect;
use spidder_compiler::project::Project;

fn app() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/places/app.py")
}

fn places() -> Value {
    let project = Project::load(&app()).unwrap_or_else(|report| panic!("{report}"));
    serde_json::from_str(&inspect(&project, "vscode://file{file}:{line}:{column}")).expect("JSON")
}

/// The line of `file` that has the comment `# @mark`.
fn marked(file: &str, mark: &str) -> usize {
    let source = std::fs::read_to_string(app().with_file_name("").join(file)).expect("the file is there");
    let found = source.lines().position(|line| line.ends_with(&format!("# @{mark}")));
    found.unwrap_or_else(|| panic!("no # @{mark} in {file}")) + 1
}

/// The place on the marked line.
fn place(places: &Value, file: &str, mark: &str) -> Value {
    let line = marked(file, mark);
    let all = places["files"][file]["places"].as_object().expect("places");
    let mut found = all.values().filter(|place| place["line"] == line);
    let place = found.next().unwrap_or_else(|| panic!("nothing is made on line {line} of {file}"));
    assert!(found.next().is_none(), "one place on line {line}");
    place.clone()
}

/// What reads what, `text: total`, for each part of the marked place.
fn parts(place: &Value) -> Vec<String> {
    let read = |value: &Value| match value {
        Value::String(name) => name.clone(),
        other => other.get("shared").or(other.get("page")).and_then(Value::as_str).expect("a name").to_string(),
    };
    place["parts"]
        .as_array()
        .expect("parts")
        .iter()
        .map(|part| {
            let reads: Vec<String> = part["reads"].as_array().expect("reads").iter().map(read).collect();
            format!("{}: {}", part["part"].as_str().expect("a part"), reads.join(", "))
        })
        .collect()
}

/// Who sets `value` of `App`: `click 77`, `every 62`.
fn set_by(places: &Value, value: &str) -> Vec<String> {
    who(&places["files"]["app.py"]["components"]["App"]["values"][value]["set_by"])
}

fn who(causes: &Value) -> Vec<String> {
    let name = |cause: &Value| cause.get("event").or(cause.get("runs")).and_then(Value::as_str).expect("why").to_string();
    causes.as_array().expect("a list").iter().map(|cause| format!("{} {}", name(cause), cause["line"])).collect()
}

fn at(event: &str, mark: &str) -> String {
    format!("{event} {}", marked("app.py", mark))
}

#[test]
fn each_part_says_what_it_reads() {
    let places = places();
    let of = |mark: &str| parts(&place(&places, "app.py", mark));
    assert_eq!(of("fixed"), Vec::<String>::new(), "written once");
    assert_eq!(of("price"), ["text: price"]);
    assert_eq!(of("total"), ["class: open", "text: total"]);
    assert_eq!(of("typed"), ["value: text"]);
    assert_eq!(of("list"), ["rows: todos"]);
    assert_eq!(of("branch"), ["inside: open"]);
    assert_eq!(of("orders"), ["text: loading, orders"]);
    assert_eq!(of("around"), ["text: theme, path, seconds"]);
    assert_eq!(of("in-card"), ["text: cart"]);
    assert_eq!(of("buy"), ["disabled: count"]);
    assert_eq!(of("call-panel"), ["title: count"]);
}

#[test]
fn a_value_says_where_it_comes_from() {
    let places = places();
    let values = &places["files"]["app.py"]["components"]["App"]["values"];
    let kind = |name: &str| (values[name]["kind"].as_str().unwrap_or("?").to_string(), values[name]["reads"].clone());
    assert_eq!(kind("count"), ("state".into(), json!([])));
    assert_eq!(kind("price"), ("computed".into(), json!([])), "it reads nothing, so it never changes");
    assert_eq!(kind("total"), ("computed".into(), json!(["count", "price"])));
    assert_eq!(kind("orders"), ("fetched".into(), json!(["count"])), "the address reads it");
    assert_eq!(kind("saving"), ("sent".into(), json!([])));
    assert_eq!(kind("path"), ("url".into(), json!([])));
    assert_eq!(values["count"]["line"], 51);
    assert_eq!((&values["loading"]["line"], &values["loading"]["column"]), (&json!(59), &json!(13)), "its own name");
    assert_eq!(places["files"]["app.py"]["components"]["Panel"]["values"]["title"]["kind"], "prop");
}

#[test]
fn a_value_lists_the_buttons_that_change_it() {
    let places = places();
    assert_eq!(set_by(&places, "count"), [at("click", "more"), at("click", "reset")]);
    // Through a function of the component's, and one that it calls.
    assert_eq!(set_by(&places, "text"), [at("click", "reset"), at("input", "typed"), at("click", "add")]);
    // A row's own button, through the callback the row was given; and an
    // answer that `then=` adds.
    let delete = format!("on_delete {}", marked("app.py", "list") + 1);
    assert_eq!(set_by(&places, "todos"), [at("click", "reset"), at("click", "add"), delete, at("click", "save")]);
    assert_eq!(set_by(&places, "saving"), [at("click", "save")]);
    assert_eq!(set_by(&places, "orders"), [at("click", "again")]);
    // No button: a timer.
    assert_eq!(set_by(&places, "seconds"), ["every 62"]);
    assert_eq!(set_by(&places, "open"), ["after 63".to_string(), at("click", "open")]);
    assert_eq!(set_by(&places, "price"), Vec::<String>::new());
}

#[test]
fn a_callback_prop_lists_who_calls_it() {
    let places = places();
    let row = &places["files"]["parts/row.py"]["components"]["Row"];
    assert_eq!(who(&row["callbacks"]["on_delete"]), [format!("click {}", marked("parts/row.py", "delete"))]);
    let delete = place(&places, "parts/row.py", "delete");
    assert_eq!(delete["events"][0]["calls"], json!(["on_delete"]));
}

#[test]
fn shared_state_is_set_from_any_file() {
    let places = places();
    let cart = &places["files"]["parts/store.py"]["shared"]["cart"];
    assert_eq!((&cart["line"], who(&cart["set_by"])), (&json!(4), vec![at("on_click", "buy")]));
    let read = &place(&places, "app.py", "in-card")["parts"][0]["reads"][0];
    assert_eq!(*read, json!({"shared": "cart", "file": "parts/store.py"}));
}

#[test]
fn a_place_says_what_it_is_and_when_it_shows() {
    let places = places();
    let of = |mark: &str| place(&places, "app.py", mark);
    assert_eq!(of("total")["element"], "p");
    assert_eq!(of("call-panel")["calls"], json!({"name": "Panel", "file": "app.py"}));
    assert_eq!(of("buy")["calls"], json!({"name": "Button", "file": null}), "spidder.ui's own files are not described");
    assert_eq!(of("router")["router"], true);
    assert_eq!(of("inside")["shown"][0]["reads"], json!(["open"]));
    assert_eq!(of("inside")["shown"][0]["when"], true);
    assert_eq!(of("go")["events"][0]["goes"], true);
    assert_eq!(of("dark")["events"][0]["theme"], true);
    let row = places["files"]["app.py"]["places"].as_object().unwrap().values().find(|place| place["calls"]["name"] == "Row");
    let row = row.expect("the row is called");
    assert_eq!(row["scope"][0]["reads"], json!(["todos"]));
    assert_eq!(row["calls"]["file"], "parts/row.py");
    let files: Vec<&String> = places["files"].as_object().unwrap().keys().collect();
    assert_eq!(files, ["app.py", "parts/row.py", "parts/store.py"], "only the project's own");
}

/// Only the page `spidder dev` serves is told: a build, a release and a
/// test run are as they were.
#[test]
fn a_build_holds_none_of_it() {
    let project = Project::load(&app()).unwrap_or_else(|report| panic!("{report}"));
    let told = ["placed(", "placeOf", "caller(", "$file", "$from", "$now"];
    let served: String = project.emit_inspected().into_iter().map(|(_, code)| code).collect();
    assert!(served.contains("__rt.placed(") && served.contains("$from"));
    let build: String = project.emit().into_iter().map(|(_, code)| code).collect();
    let release = project.release();
    for name in told {
        assert!(!build.contains(name), "`{name}` in a build");
        assert!(!release.contains(name), "`{name}` in a release");
    }
}
