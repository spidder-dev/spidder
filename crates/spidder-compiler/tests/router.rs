//! `Router`: the table of pages is checked when the app is compiled, and
//! each mistake is reported on its line, in Python terms.

use spidder_compiler::compile;

const PAGES: &str = r#"
@component
def Home():
    return h1("Home")

@component
def User(id: str, tab: str = "posts"):
    return h1(id)

@component
def Count(n: int):
    return p(n)

@component
def Tab(tab: str):
    return p(tab)

@component
def Missing(title: str = "Not found"):
    return h1(title)

@component
def Oops(message: str):
    return p(message)

@component
def Sorry():
    return p("Sorry")

@component
def Broken(message: str, code: str):
    return p(message)

@component
def Counted(message: int):
    return p(message)
"#;

/// The error compiling `App` returning `view` gives, with its line.
fn error(view: &str) -> String {
    let source = format!("{PAGES}\n@component\ndef App():\n    return {view}\n");
    let err = compile(&source).expect_err("should reject");
    err.report(&source, "app.py")
}

fn compiles(view: &str) -> String {
    let source = format!("{PAGES}\n@component\ndef App():\n    return {view}\n");
    compile(&source).unwrap_or_else(|err| panic!("{}", err.report(&source, "app.py")))
}

#[test]
fn a_table_compiles_to_one_router_call() {
    let js = compiles(r#"div(Router({"/": Home, "/users/<id>": User}, not_found=Missing))"#);
    assert!(js.contains("__rt.router(["), "{js}");
    assert!(js.contains(r#"(__p) => User({ id: () => __p("id") })"#), "{js}");
    assert!(js.contains("(__p) => Missing()"), "{js}");
}

#[test]
fn navigate_is_an_action() {
    let js = compiles(r#"button("Go", on_click=lambda: navigate("/users/" + "ada"))"#);
    assert!(js.contains("__rt.navigate("), "{js}");
}

#[test]
fn navigate_takes_one_path() {
    let report = error(r#"button("Go", on_click=lambda: navigate())"#);
    assert!(report.contains("`navigate()` takes one path"), "{report}");
}

#[test]
fn the_table_must_be_a_dict() {
    let report = error(r#"Router([Home])"#);
    assert!(report.contains("takes a dict from paths to pages"), "{report}");
    let report = error(r#"Router({})"#);
    assert!(report.contains("takes a dict from paths to pages"), "{report}");
}

#[test]
fn a_page_is_a_component_named_not_called() {
    let report = error(r#"Router({"/": Home()})"#);
    assert!(
        report.contains("write `Home`, not `Home(...)`: `Router()` builds it when its path is visited, and gives it the path's params as props"),
        "{report}"
    );
    let report = error(r#"div(Router({"/": Home}, not_found=Missing()))"#);
    assert!(report.contains("write `Missing`, not `Missing(...)`: `Router()` builds it when no path matches, and gives it no props"), "{report}");
    let report = error(r#"Router({"/": Nowhere})"#);
    assert!(report.contains("`Nowhere` is not a component this file defines or imports"), "{report}");
    let report = error(r#"Router({"/": "Home"})"#);
    assert!(report.contains("a page in `Router()` is a component"), "{report}");
}

#[test]
fn a_path_starts_with_a_slash() {
    let report = error(r#"Router({"users": Home})"#);
    assert!(report.contains("starting with `/`"), "{report}");
}

#[test]
fn bad_params_are_named() {
    let report = error(r#"Router({"/users/<1d>": User})"#);
    assert!(report.contains("not a Python name"), "{report}");
    let report = error(r#"Router({"/users/<id>/<id>": User})"#);
    assert!(report.contains("the same param twice"), "{report}");
    let report = error(r#"Router({"/users/x<id>": User})"#);
    assert!(report.contains("A param is a whole part"), "{report}");
}

#[test]
fn a_param_must_be_a_prop_of_the_page() {
    let report = error(r#"Router({"/users/<name>": User})"#);
    assert!(report.contains("`User()` has no prop `name`"), "{report}");
    assert!(report.contains("its props: id, tab"), "{report}");
}

#[test]
fn a_page_must_get_every_prop_it_needs() {
    let report = error(r#"Router({"/users": User})"#);
    assert!(report.contains("`User()` needs `id`, but the path `/users` does not give it"), "{report}");
}

#[test]
fn params_are_strings() {
    let report = error(r#"Router({"/count/<n>": Count})"#);
    assert!(report.contains("declares `n: int`"), "{report}");
    assert!(report.contains("`int(n)`"), "{report}");
}

#[test]
fn two_patterns_for_the_same_paths_clash() {
    let report = error(r#"Router({"/users/<id>": User, "/users/<tab>": Tab})"#);
    assert!(report.contains("`/users/<tab>` and `/users/<id>` match the same paths"), "{report}");
    // A trailing slash makes no difference.
    let report = error(r#"Router({"/users/<id>": User, "/users/<id>/": User})"#);
    assert!(report.contains("match the same paths"), "{report}");
    // A fixed part beside a param is no clash: the fixed one wins.
    compiles(r#"Router({"/users/<id>": User, "/users/new": Home})"#);
}

#[test]
fn not_found_takes_no_props() {
    let report = error(r#"Router({"/": Home}, not_found=User)"#);
    assert!(report.contains("the `not_found` page is given no props"), "{report}");
    let report = error(r#"Router({"/": Home}, fallback=Home)"#);
    assert!(report.contains("nothing else"), "{report}");
}

#[test]
fn errors_point_at_the_line() {
    let report = error("Router({\"/\": Home, \"/x\": Nowhere})");
    // The last line of the file, at `Nowhere`.
    let line = PAGES.lines().count() + 4;
    let column = "    return Router({\"/\": Home, \"/x\": ".len() + 1;
    assert!(report.contains(&format!("app.py:{line}:{column}")), "{report}");
}

#[test]
fn router_is_a_reserved_name() {
    let source = "@component\ndef Router():\n    return p(\"x\")\n";
    let err = compile(source).expect_err("should reject");
    assert!(err.to_string().contains("part of spidder"), "{err}");
}

#[test]
fn location_gives_two_live_values() {
    let source = "@component\ndef Nav():\n    path, query = location()\n    \
                  return p(path + query.get(\"q\", \"\"))\n";
    let js = compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")));
    assert!(js.contains("const path = __rt.urlPath();"), "{js}");
    assert!(js.contains("const query = __rt.urlQuery();"), "{js}");
}

#[test]
fn a_path_named_underscore_is_not_used() {
    let app = |names: &str| compile(&format!("@component\ndef Search():\n    {names} = location()\n    return p(query.get(\"q\", \"\"))\n"));
    let js = app("_, query").expect("compiles");
    assert!(js.contains("const _ = __rt.urlPath(false);") && js.contains("const query = __rt.urlQuery();"), "{js}");
    let js = app("path, query").expect("compiles");
    assert!(js.contains("const path = __rt.urlPath();"), "{js}");
}

#[test]
fn location_must_be_unpacked() {
    for body in ["url = location()", "path, query = location(\"x\")", "a, b, c = location()"] {
        let source = format!("@component\ndef Nav():\n    {body}\n    return p(\"x\")\n");
        let err = compile(&source).expect_err("should reject");
        assert!(err.to_string().contains("path, query = location()"), "{body}: {err}");
    }
}

#[test]
fn location_elsewhere_says_it_goes_in_the_body() {
    // In a handler, a lambda, the view or a helper: declared once, in the body.
    let places = [
        "@component\ndef Nav():\n    def clear():\n        path, query = location()\n        navigate(path)\n\n    return button(\"x\", on_click=clear)\n",
        "@component\ndef Nav():\n    return button(\"x\", on_click=lambda: navigate(location()[0]))\n",
        "@component\ndef Nav():\n    return p(location()[0])\n",
        "def where() -> str:\n    path, query = location()\n    return path\n\n@component\ndef Nav():\n    return p(where())\n",
    ];
    for source in places {
        let err = compile(source).expect_err("should reject");
        let report = err.report(source, "app.py");
        assert!(err.to_string().contains("`location()` goes on a line of its own in a component's body"), "{report}");
        assert!(!err.to_string().contains("is not supported"), "{report}");
    }
}

#[test]
fn navigate_can_replace() {
    let js = compiles(r#"button("Go", on_click=lambda: navigate("?q=x", replace=True))"#);
    assert!(js.contains(r#"__rt.navigate("?q=x", true)"#), "{js}");
    let report = error(r#"button("Go", on_click=lambda: navigate("/", push=True))"#);
    assert!(report.contains("only `replace=` and `scroll=`"), "{report}");
}

#[test]
fn navigate_can_leave_the_page_where_it_is() {
    for (call, written) in [
        (r#"navigate("?page=2", scroll=False)"#, r#"__rt.navigate("?page=2", false, false)"#),
        (r#"navigate("?page=2", replace=True, scroll=False)"#, r#"__rt.navigate("?page=2", true, false)"#),
        // What the default is needs no words.
        (r#"navigate("?page=2", scroll=True)"#, r#"__rt.navigate("?page=2")"#),
    ] {
        let js = compiles(&format!(r#"button("Go", on_click=lambda: {call})"#));
        assert!(js.contains(written), "{call}: {js}");
    }
    // Written out, as `replace=` is.
    let report = error(r#"button("Go", on_click=lambda: navigate("/", scroll=1 > 2))"#);
    assert!(report.contains("each written as `True` or `False`"), "{report}");
}

#[test]
fn links_and_images_within_the_app_go_through_its_folder() {
    let js = compiles(r#"div(a("Home", href="/"), a("Out", href="https://example.com"), img(src="/logo.png"), img(src="logo.png"))"#);
    assert!(js.contains(r#"setAttribute("href", __rt.appUrl("/"))"#), "{js}");
    assert!(js.contains(r#"setAttribute("href", "https://example.com")"#), "{js}");
    assert!(js.contains(r#"setAttribute("src", __rt.appUrl("/logo.png"))"#), "{js}");
    assert!(js.contains(r#"setAttribute("src", "logo.png")"#), "{js}");
}

#[test]
fn an_error_page_is_given_the_message() {
    let js = compiles(r#"div(Router({"/": Home}, error=Oops))"#);
    assert!(js.contains(r#"], null, (__p) => Oops({ message: () => __p("message") }));"#), "{js}");
    // It need not read the message.
    let js = compiles(r#"div(Router({"/": Home}, not_found=Missing, error=Sorry))"#);
    assert!(js.contains("], (__p) => Missing(), (__p) => Sorry());"), "{js}");
}

#[test]
fn a_router_without_an_error_page_compiles_as_before() {
    let js = compiles(r#"div(Router({"/": Home}, not_found=Missing))"#);
    assert!(js.contains("], (__p) => Missing());"), "{js}");
}

#[test]
fn an_error_page_takes_only_the_message() {
    let report = error(r#"div(Router({"/": Home}, error=Broken))"#);
    assert!(report.contains("the `error` page is given only `message`"), "{report}");
    // It has `message`: the other parameter gets a default.
    assert!(report.contains("`Broken()` needs `code`. Give `code` a default"), "{report}");
    // It has none: its parameter is the message under another name, which a
    // default would hide.
    let report = error(r#"div(Router({"/": Home}, error=Tab))"#);
    assert!(
        report.contains("but `Tab()` needs `tab`. Name it `message`, so the page sees the error: `def Tab(message: str)`"),
        "{report}"
    );
    let report = error(r#"div(Router({"/": Home}, error=Counted))"#);
    assert!(report.contains("declares it as int. Declare `message: str`"), "{report}");
    let report = error(r#"div(Router({"/": Home}, error=Oops()))"#);
    assert!(
        report.contains("write `Oops`, not `Oops(...)`: `Router()` builds it when a page raises an error, and gives it the error's text as `message`"),
        "{report}"
    );
}

#[test]
fn the_keywords_are_named_in_the_error() {
    let report = error(r#"div(Router({"/": Home}, fallback=Missing))"#);
    assert!(report.contains("`Router()` takes the table of pages, `not_found=` and `error=`, nothing else"), "{report}");
}
