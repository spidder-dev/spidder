//! Components across files: resolving imports, checking calls against the
//! imported signatures, and building one module per file or one bundle.

use std::path::{Path, PathBuf};

use spidder_compiler::project::Project;

/// A throwaway folder holding the given files.
fn folder(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-project-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, source) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, source).unwrap();
    }
    dir
}

const UI: &str = r#"
@component
def Badge(label: str, tone: str = "slate"):
    return span(label, className=f"bg-{tone}-100")

@component
def Maybe(show: bool):
    return p("x") if show else None
"#;

fn load(dir: &Path, entry: &str) -> Result<Project, String> {
    Project::load(&dir.join(entry))
}

fn module<'p>(project: &'p Project, out: &str) -> &'p str {
    let emitted = project.emit();
    let (_, js) = emitted.iter().find(|(path, _)| path == Path::new(out)).expect("module emitted");
    // Leak so the borrow can outlive `emitted`; fine in a test.
    Box::leak(js.clone().into_boxed_str())
}

#[test]
fn imports_from_the_entry_folder_and_subfolders() {
    let dir = folder("resolve", &[
        ("ui.py", UI),
        ("widgets/stat.py", "from ui import Badge\n\n@component\ndef Stat(n: int):\n    return div(Badge(f\"{n}\"))\n"),
        ("app.py", "from ui import Badge\nfrom widgets.stat import Stat\n\n@component\ndef App():\n    return div(Badge(\"a\"), Stat(1))\n"),
    ]);
    let project = load(&dir, "app.py").expect("loads");
    let outs: Vec<String> = project.modules.iter().map(|m| m.out.display().to_string()).collect();
    // Dependencies first, the entry last, and the shared ui.py loaded once.
    assert_eq!(outs, ["ui.js", "widgets/stat.js", "app.js"]);

    let app = module(&project, "app.js");
    assert!(app.contains(r#"import { Badge } from "./ui.js";"#), "{app}");
    assert!(app.contains(r#"import { Stat } from "./widgets/stat.js";"#), "{app}");
    let stat = module(&project, "widgets/stat.js");
    assert!(stat.contains(r#"import * as __rt from "../runtime.js";"#), "{stat}");
    assert!(stat.contains(r#"import { Badge } from "../ui.js";"#), "{stat}");
}

#[test]
fn relative_imports_and_aliases() {
    let dir = folder("relative", &[
        ("parts/ui.py", UI),
        ("parts/card.py", "from .ui import Badge as Label\n\n@component\ndef Card():\n    return div(Label(\"x\"))\n"),
        ("app.py", "from parts.card import Card\n\n@component\ndef App():\n    return Card()\n"),
    ]);
    let project = load(&dir, "app.py").expect("loads");
    let card = module(&project, "parts/card.js");
    assert!(card.contains(r#"import { Badge as Label } from "./ui.js";"#), "{card}");
    assert!(card.contains("Label({ label: () => \"x\" })"), "{card}");
}

#[test]
fn calls_are_checked_against_the_imported_signature() {
    let dir = folder("check", &[
        ("ui.py", UI),
        ("app.py", "from ui import Badge\n\n@component\ndef App():\n    return Badge(\"a\", colour=\"red\")\n"),
    ]);
    let err = load(&dir, "app.py").err().expect("rejects");
    // Reported in the file that made the call, at the call.
    assert!(err.contains("`Badge()` has no parameter `colour` (it takes: label, tone)"), "{err}");
    assert!(err.contains("app.py:5:"), "{err}");
}

#[test]
fn imported_components_follow_the_list_row_rule() {
    let dir = folder("rows", &[
        ("ui.py", UI),
        ("app.py", "from ui import Badge, Maybe\n\n@component\ndef App():\n    xs, set_xs = state([1])\n    return div(ul([Badge(f\"{x}\") for x in xs]), ul([Maybe(True) for x in xs]))\n"),
    ]);
    let err = load(&dir, "app.py").err().expect("Maybe is not one element");
    assert!(err.contains("`Maybe` cannot be a list row"), "{err}");
}

#[test]
fn a_misspelled_import_names_what_exists() {
    let dir = folder("missing", &[
        ("ui.py", UI),
        ("app.py", "from ui import Badg\n\n@component\ndef App():\n    return p(\"x\")\n"),
    ]);
    let err = load(&dir, "app.py").err().expect("rejects");
    // Close to one of them: that one, and no list to read past.
    assert!(err.contains("error: `ui` defines no `Badg`\n"), "{err}");
    assert!(err.contains("app.py:1:16"), "{err}");
    assert!(err.contains("= help: did you mean `Badge`?"), "{err}");
    // Close to none of them: what there is.
    std::fs::write(dir.join("app.py"), "from ui import Zebra\n\n@component\ndef App():\n    return p(\"x\")\n").unwrap();
    let err = load(&dir, "app.py").err().expect("rejects");
    assert!(err.contains("error: `ui` defines no `Zebra` (it defines: Badge, Maybe)\n"), "{err}");
    assert!(!err.contains("help:"), "{err}");
}

#[test]
fn private_names_are_not_offered_for_a_misspelled_import() {
    let ui = "from spidder import component, p\n\n@component\ndef _Badges():\n    return p(\"x\")\n\n@component\ndef Card():\n    return p(\"x\")\n";
    let app = |name: &str| format!("from ui import {name}\n\n@component\ndef App():\n    return p(\"x\")\n");
    let dir = folder("private-names", &[("ui.py", ui), ("app.py", &app("Badges"))]);
    let err = load(&dir, "app.py").err().expect("rejects");
    assert!(err.contains("`ui` defines no `Badges` (it defines: Card)"), "{err}");
    assert!(!err.contains("_Badges"), "{err}");
    // Asked for with its underscore, it is.
    std::fs::write(dir.join("app.py"), app("_Badgs")).unwrap();
    let err = load(&dir, "app.py").err().expect("rejects");
    assert!(err.contains("did you mean `_Badges`?"), "{err}");
    // A file with nothing else in it is not an empty one.
    let only = &ui[..ui.find("\n@component\ndef Card").unwrap()];
    std::fs::write(dir.join("ui.py"), only).unwrap();
    std::fs::write(dir.join("app.py"), app("Zebra")).unwrap();
    let err = load(&dir, "app.py").err().expect("rejects");
    assert!(err.contains("`ui` defines no `Zebra` (it defines only private names)"), "{err}");
}

#[test]
fn circular_imports_are_reported() {
    let dir = folder("circle", &[
        ("a.py", "from b import B\n\n@component\ndef A():\n    return div(B())\n"),
        ("b.py", "from a import A\n\n@component\ndef B():\n    return p(\"b\")\n"),
    ]);
    let err = load(&dir, "a.py").err().expect("rejects");
    assert!(err.contains("circular import"), "{err}");
    assert!(err.contains("a.py → ") && err.contains("b.py → "), "{err}");
}

#[test]
fn errors_in_an_imported_file_name_that_file() {
    let dir = folder("broken", &[
        ("ui.py", "@component\ndef Badge():\n    return p(nope)\n"),
        ("app.py", "from ui import Badge\n\n@component\ndef App():\n    return Badge()\n"),
    ]);
    let err = load(&dir, "app.py").err().expect("rejects");
    assert!(err.contains("ui.py:3:"), "{err}");
}

#[test]
fn modules_that_are_not_files_are_left_alone() {
    // `typing` and `spidder` are not ours; nothing tries to load them.
    let dir = folder("external", &[(
        "app.py",
        "from typing import Callable\nfrom spidder import component, p\n\n@component\ndef App():\n    return p(\"x\")\n",
    )]);
    assert!(load(&dir, "app.py").is_ok());

    // But calling a name from a module we could not find says why.
    let dir = folder("unfound", &[("app.py", "from widgets import Chart\n\n@component\ndef App():\n    return Chart()\n")]);
    let err = load(&dir, "app.py").err().expect("rejects");
    assert!(err.contains("`Chart` is imported from `widgets`, but no `widgets` file"), "{err}");
}

#[test]
fn an_imported_name_cannot_clash_with_a_local_component() {
    let dir = folder("clash", &[
        ("ui.py", UI),
        ("app.py", "from ui import Badge\n\n@component\ndef Badge():\n    return p(\"x\")\n"),
    ]);
    let err = load(&dir, "app.py").err().expect("rejects");
    assert!(err.contains("two components named `Badge`"), "{err}");
}

#[test]
fn single_file_compile_explains_imports_it_cannot_read() {
    let err = spidder_compiler::compile("from ui import Badge\n\n@component\ndef App():\n    return Badge()\n")
        .expect_err("no files to read");
    assert!(err.to_string().contains("`Badge` is imported from `ui`"), "{err}");
}

#[test]
fn release_bundles_every_file_into_one() {
    let dir = folder("release", &[
        ("ui.py", UI),
        ("parts/card.py", "from ui import Badge\n\n@component\ndef Card():\n    return div(Badge(\"x\"))\n"),
        // A second `Badge` in another file: scopes keep them apart.
        ("app.py", "from parts.card import Card\n\n@component\ndef App():\n    return div(Card(), Icon())\n\n@component\ndef Icon():\n    return span(\"i\")\n"),
    ]);
    let bundle = load(&dir, "app.py").expect("loads").release();
    assert!(!bundle.contains("import "), "{bundle}");
    assert!(bundle.contains("const Badge=__m_ui.Badge;"), "{bundle}");
    assert!(bundle.contains("const Card=__m_parts_card.Card;"), "{bundle}");
    assert!(bundle.contains("const __x_App=__m_app.App;"), "{bundle}");
    assert!(bundle.contains("__x_App as App"), "{bundle}");
    assert!(!bundle.contains("as Card"), "only the entry's components are exported:\n{bundle}");
}

const MONEY: &str = r#""""Helpers only: no component."""
CURRENCY = "$"

def money(amount):
    return CURRENCY + f"{amount:,.2f}"
"#;

#[test]
fn helpers_and_constants_import_across_files() {
    let dir = folder("helpers", &[
        ("lib/money.py", MONEY),
        ("app.py", "from lib.money import money, CURRENCY as SIGN\n\n@component\ndef App():\n    total, set_total = state(5)\n    return div(p(money(total)), p(SIGN))\n"),
    ]);
    let project = load(&dir, "app.py").expect("loads");
    let money_js = module(&project, "lib/money.js");
    assert!(money_js.contains("export const CURRENCY = \"$\";"), "{money_js}");
    assert!(money_js.contains("export function money(amount) {"), "{money_js}");
    let app = module(&project, "app.js");
    assert!(app.contains(r#"import { money, CURRENCY as SIGN } from "./lib/money.js";"#), "{app}");
    assert!(app.contains("money(total.get())"), "{app}");

    // A release bundle ships the helper file, though it has no component.
    let bundle = project.release();
    assert!(bundle.contains("function money(amount){"), "{bundle}");
    assert!(bundle.contains("const SIGN=__m_lib_money.CURRENCY;"), "{bundle}");
}

const SHARED: &str = r#"
UNUSED = "never read"
PREFIX = "@"

def tag(name):
    return PREFIX + name

def shout(name):
    return tag(name).upper()

def unused(name):
    return "unused: " + name

@component
def Label(name: str):
    return span(shout(name))

@component
def Other(name: str):
    return span(unused(name))
"#;

#[test]
fn a_release_leaves_out_helpers_and_constants_nothing_shipped_uses() {
    let dir = folder("unused-helpers", &[
        ("shared.py", SHARED),
        // The entry's own helper ships even unused: the bundle exports it.
        ("app.py", "from shared import Label\n\ndef own(x):\n    return x\n\n@component\ndef App():\n    return div(Label(\"a\"), p(\"shout unused tag\"))\n"),
    ]);
    let bundle = load(&dir, "app.py").expect("loads").release();
    // Reached from Label, then from shout, then from tag.
    for kept in ["function shout(", "function tag(", "const PREFIX="] {
        assert!(bundle.contains(kept), "`{kept}` is used:\n{bundle}");
    }
    // Other isn't used, so neither is the helper only it calls; a string
    // that names a helper keeps nothing.
    for dropped in ["function unused(", "UNUSED", "function Other("] {
        assert!(!bundle.contains(dropped), "`{dropped}` is unused:\n{bundle}");
    }
    assert!(bundle.contains("function own("), "{bundle}");

    // Used from another file, by a component that ships, it is kept.
    let dir = folder("used-helper", &[
        ("shared.py", SHARED),
        ("app.py", "from shared import Label, unused\n\n@component\ndef App():\n    return div(Label(\"a\"), p(unused(\"b\")))\n"),
    ]);
    let bundle = load(&dir, "app.py").expect("loads").release();
    assert!(bundle.contains("function unused("), "{bundle}");
    assert!(bundle.contains("const unused=__m_shared.unused;"), "{bundle}");
    assert!(!bundle.contains("UNUSED"), "{bundle}");
}

#[test]
fn imported_helpers_are_checked_and_the_entry_needs_a_component() {
    let dir = folder("helper-calls", &[
        ("lib/money.py", MONEY),
        ("app.py", "from lib.money import money\n\n@component\ndef App():\n    return p(money(1, 2))\n"),
        ("only.py", "from lib.money import money\n\nX = money(1)\n"),
    ]);
    let err = load(&dir, "app.py").err().expect("rejects");
    assert!(err.contains("`money()` takes 1 positional argument but 2 were given"), "{err}");
    let err = load(&dir, "only.py").err().expect("rejects");
    assert!(err.contains("no `@component`"), "{err}");
}

#[test]
fn computed_values_ship_only_when_used() {
    let dir = folder("computed-shaking", &[
        ("plain.py", "@component\ndef App():\n    n, set_n = state(0)\n    return button(f\"{n}\", on_click=lambda: set_n(n + 1))\n"),
        ("computed.py", "@component\ndef App():\n    n, set_n = state(0)\n    double = n * 2\n    return button(f\"{double}\", on_click=lambda: set_n(n + 1))\n"),
    ]);
    // The scheduler knows about computed values, but must not pull in
    // `computed()` (and the `eq` it uses) for an app that has none.
    let plain = load(&dir, "plain.py").expect("loads").release();
    assert!(!plain.contains("function computed"), "{plain}");
    assert!(!plain.contains("function eq"), "{plain}");
    let computed = load(&dir, "computed.py").expect("loads").release();
    assert!(computed.contains("function computed"), "{computed}");
}

#[test]
fn focus_and_key_helpers_ship_only_when_used() {
    let dir = folder("focus-shaking", &[
        ("plain.py", "@component\ndef App():\n    d = {\"a\": 1}\n    return p(str(list(d.keys())))\n"),
        ("widget.py", "@component\ndef App():\n    k, set_k = state(\"\")\n    return div(tabindex=\"0\", on_keydown=lambda key: set_k(key))\n"),
        ("dialog.py", "@component\ndef App():\n    return dialog(modal=True, children=[input(autofocus=True)])\n"),
    ]);
    // `Object.keys` and `.keys()` must not pull in the runtime's `widgetKeys`
    // (it was once named `keys`, and shipped to every app).
    let plain = load(&dir, "plain.py").expect("loads").release();
    for helper in ["NAV_KEYS", "widgetKeys", "function modal", "function focusSoon", "giveFocusBack"] {
        assert!(!plain.contains(helper), "{helper} is not shipped:\n{plain}");
    }
    let widget = load(&dir, "widget.py").expect("loads").release();
    assert!(widget.contains("function widgetKeys"), "{widget}");
    let dialog = load(&dir, "dialog.py").expect("loads").release();
    assert!(dialog.contains("function modal") && dialog.contains("function focusSoon"), "{dialog}");
}

#[test]
fn a_component_used_only_in_a_builder_lambda_ships_in_the_release_bundle() {
    // `Badge` from another file appears only inside `cell=lambda ...`, and
    // `Grid` only falls back to `Note`: both must still be in the bundle.
    let dir = folder("builder", &[
        ("ui.py", UI),
        ("grid.py", "from typing import Callable\nfrom spidder import Element\n\n@component\ndef Note(text: str):\n    return small(text)\n\n@component\ndef Grid(rows: list, cell: Callable[[dict], Element] = None):\n    return ul([li(cell(row) or Note(row[\"name\"]), key=row[\"name\"]) for row in rows])\n"),
        ("app.py", "from ui import Badge\nfrom grid import Grid\n\n@component\ndef App():\n    return div(Grid([], cell=lambda row: Badge(row[\"name\"])))\n"),
    ]);
    let bundle = load(&dir, "app.py").expect("loads").release();
    assert!(bundle.contains("const Badge=__m_ui.Badge;"), "{bundle}");
    assert!(bundle.contains("function Note("), "{bundle}");
}

#[test]
fn shared_state_is_imported_from_its_file() {
    let dir = folder("shared", &[
        ("store.py", "from spidder import state\n\ncart, set_cart = state([])\nunused, set_unused = state(0)\n"),
        ("badge.py", "from store import cart\n\n@component\ndef Badge():\n    return span(f\"{len(cart)} items\")\n"),
        ("app.py", "from badge import Badge\nfrom store import cart as basket, set_cart\n\n@component\ndef App():\n    return div(Badge(), button(\"Add\", on_click=lambda: set_cart(basket + [\"tea\"])))\n"),
    ]);
    let project = load(&dir, "app.py").expect("loads");
    let store = module(&project, "store.js");
    // A development build keeps it over a reload after a save.
    assert!(store.contains(r#"export const cart = __rt.devState("cart", []);"#), "{store}");
    let app = module(&project, "app.js");
    // One value for both files: imported, never made again.
    assert!(app.contains(r#"import { cart as basket, set_cart } from "./store.js";"#), "{app}");
    assert!(!app.contains("__rt.signal(") && !app.contains("__rt.devState("), "{app}");
    assert!(app.contains(r#"set_cart([...basket.get(), "tea"])"#), "{app}");
    // A release keeps the shared value both files use, once, and leaves out
    // the one nothing uses.
    let release = project.release();
    assert_eq!(release.matches("signal([])").count(), 1, "{release}");
    assert!(!release.contains("set_unused"), "{release}");
}

#[test]
fn state_is_kept_over_a_reload_in_development_only() {
    let dir = folder("kept", &[(
        "app.py",
        "from spidder import state\n\n@component\ndef App():\n    count, set_count = state(0)\n    \
         return button(f\"{count}\", on_click=lambda: set_count(count + 1))\n",
    )]);
    let project = load(&dir, "app.py").expect("loads");
    let app = module(&project, "app.js");
    assert!(app.contains(r#"const count = __rt.devState("App.count", 0);"#), "{app}");
    // A release makes a plain signal, and ships none of the keeping.
    let release = project.release();
    assert!(!release.contains("devState") && !release.contains("spidder-kept"), "{release}");
}

#[test]
fn js_files_are_copied_with_the_files_they_import() {
    let dir = folder("js", &[
        ("lib/chart.js", "import { scale } from \"./scale.js\";\nexport function drawBars(el, v) { el.textContent = scale(v); }\n"),
        ("lib/scale.js", "export const scale = (v) => v;\n"),
        ("charts/bars.py", "@js(\"../lib/chart.js\", name=\"drawBars\")\ndef draw_bars(element, values: list): ...\n"),
        ("app.py", "from charts.bars import draw_bars\n\n@component\ndef App():\n    return div(use=lambda el: draw_bars(el, [1]))\n"),
    ]);
    let project = load(&dir, "app.py").expect("loads");
    let outs: Vec<String> = project.scripts.iter().map(|script| script.out.display().to_string()).collect();
    assert_eq!(outs, ["lib/chart.js", "lib/scale.js"]);
    // Served beside the modules in a development build...
    let bars = module(&project, "charts/bars.js");
    assert!(bars.contains(r#"import { drawBars as __js_draw_bars } from "../lib/chart.js";"#), "{bars}");
    assert!(project.emit().iter().any(|(path, _)| path == Path::new("lib/scale.js")));
    // ...and imported from the bundle's folder in a release.
    let release = project.release();
    assert!(release.starts_with(r#"import{drawBars as __js1}from"./lib/chart.js";"#), "{release}");
    // A change to one is a change to the app.
    assert!(project.sources().iter().any(|path| path.ends_with("lib/scale.js")));
}

#[test]
fn js_files_that_are_missing_or_outside_the_app_are_errors() {
    let missing = folder("js-missing", &[
        ("app.py", "@js(\"./nope.js\")\ndef f() -> int: ...\n\n@component\ndef App():\n    return p(f())\n"),
    ]);
    let report = load(&missing, "app.py").err().expect("rejects");
    assert!(report.contains("`./nope.js` cannot be read") && report.contains("does not exist"), "{report}");
    assert!(report.contains("app.py:1:"), "{report}");

    let outside = folder("js-outside", &[
        ("app/app.py", "@js(\"../shared.js\")\ndef f() -> int: ...\n\n@component\ndef App():\n    return p(f())\n"),
        ("shared.js", "export const f = () => 1;\n"),
    ]);
    let report = load(&outside, "app/app.py").err().expect("rejects");
    assert!(report.contains("is outside the app's folder"), "{report}");

    let broken = folder("js-broken-import", &[
        ("a.js", "import { b } from \"./b.js\";\nexport const f = b;\n"),
        ("app.py", "@js(\"./a.js\")\ndef f() -> int: ...\n\n@component\ndef App():\n    return p(f())\n"),
    ]);
    let report = load(&broken, "app.py").err().expect("rejects");
    assert!(report.contains("imports") && report.contains("b.js") && report.contains("does not exist"), "{report}");
}

#[test]
fn source_maps_point_back_at_the_python() {
    let dir = folder("maps", &[
        ("lib.py", "def double(x):\n    if x:\n        return x * 2\n    return 0\n"),
        ("app.py", "from lib import double\n\n@component\ndef App():\n    return p(str(double(2)))\n"),
    ]);
    let project = load(&dir, "app.py").expect("loads");
    // A development build: a map beside each module, holding its Python.
    let app = module(&project, "app.js");
    assert!(app.ends_with("//# sourceMappingURL=app.js.map\n"), "{app}");
    assert!(!app.contains("/*@"), "markers are taken out: {app}");
    let map = module(&project, "lib.js.map");
    assert!(map.contains("\"sources\":[\"lib.py\"]"), "{map}");
    assert!(map.contains("\"sourcesContent\":[\"def double(x):\\n"), "{map}");
    // A release: one map over every file, and the bundle without markers.
    let (bundle, map) = project.release_with_map("app.js");
    assert!(!bundle.contains("/*@"), "{bundle}");
    assert!(map.contains("\"lib.py\"") && map.contains("\"app.py\""), "{map}");
    // Without a map, the release is what it always was.
    assert_eq!(project.release(), bundle);
}

#[test]
fn a_release_split_by_page_puts_each_page_in_a_file_of_its_own() {
    let card = "@component\ndef Card(title: str):\n    return div(h2(title))\n";
    let dir = folder("split", &[
        ("ui.py", card),
        ("pages/home.py", "from ui import Card\n\n@component\ndef Home():\n    return div(Card(\"Home\"))\n"),
        ("pages/about.py", "from ui import Card\n\n@component\ndef Team():\n    return p(\"Us\")\n\n@component\ndef About():\n    return div(Card(\"About\"), Team())\n"),
        ("pages/help.py", "@component\ndef Help():\n    return p(\"Help\")\n"),
        (
            "app.py",
            "from pages.home import Home\nfrom pages.about import About\nfrom pages.help import Help\n\n\
             @component\ndef App():\n    return div(Help(), Router({\"/\": Home, \"/about\": About, \"/help\": Help}))\n",
        ),
    ]);
    let project = load(&dir, "app.py").expect("loads");
    let (main, pages) = project.release_split("app.js").expect("splits");
    let files: Vec<&str> = pages.iter().map(|(file, _)| file.as_str()).collect();
    // Help is shown outside the Router too, so it stays in the main bundle.
    assert_eq!(files, ["_pages/Home.js", "_pages/About.js"]);
    assert!(main.contains(r#"__rt.lazy("./_pages/About.js",(__m)=>__m.About())"#), "{main}");
    assert!(main.contains("function Card(") && main.contains("function Help("), "{main}");
    assert!(!main.contains("function Team(") && !main.contains("function About("), "{main}");
    let about = &pages[1].1;
    assert!(about.contains(r#"import{__m_ui,__rt}from"../app.js";"#), "{about}");
    assert!(about.contains("function Team(") && about.contains("export{__x_About as About};"), "{about}");
    // The main bundle answers every runtime call the pages make.
    assert!(main.contains("function lazy("), "{main}");
}

#[test]
fn a_one_file_app_is_not_split() {
    let dir = folder("split-one", &[(
        "app.py",
        "@component\ndef Home():\n    return p(\"Home\")\n\n@component\ndef App():\n    return Router({\"/\": Home})\n",
    )]);
    let project = load(&dir, "app.py").expect("loads");
    // Each component of the file compiled is exported, so none can wait.
    assert!(project.release_split("app.js").is_none());
}

const CARD: &str = "@component\ndef Card(title: str):\n    return div(h2(title), className=\"card\")\n";

#[test]
fn folders_named_in_paths_are_searched_and_built_beside_the_app() {
    let dir = folder("paths", &[
        ("app/pyproject.toml", "[project]\nname = \"app\"\n\n[tool.spidder]\npaths = [\n  \"../shared\",  # cards and buttons\n  '../more', # \"quoted\" in a comment\n]\n"),
        ("app/app.py", "from cards import Card\nfrom widgets.stat import Stat\n\n@component\ndef App():\n    return div(Card(\"a\"), Stat(1))\n"),
        ("shared/cards.py", CARD),
        // A file in a shared folder imports from its own folder, and from another.
        ("more/widgets/stat.py", "from cards import Card\n\n@component\ndef Stat(n: int):\n    return Card(f\"{n}\")\n"),
    ]);
    let project = load(&dir, "app/app.py").expect("loads");
    let outs: Vec<String> = project.modules.iter().map(|m| m.out.display().to_string()).collect();
    assert_eq!(outs, ["_paths/shared/cards.js", "_paths/more/widgets/stat.js", "app.js"]);

    let app = module(&project, "app.js");
    assert!(app.contains(r#"import { Card } from "./_paths/shared/cards.js";"#), "{app}");
    let stat = module(&project, "_paths/more/widgets/stat.js");
    assert!(stat.contains(r#"import * as __rt from "../../../runtime.js";"#), "{stat}");
    assert!(stat.contains(r#"import { Card } from "../../shared/cards.js";"#), "{stat}");

    // The dev map names a shared file where it is on disk, as it is not
    // served with the app; a release map names it by its place in the build.
    let map = module(&project, "_paths/shared/cards.js.map");
    let on_disk = std::fs::canonicalize(dir.join("shared/cards.py")).unwrap();
    assert!(map.contains(&format!("\"sources\":[\"file://{}\"]", on_disk.display())), "{map}");
    let (_, map) = project.release_with_map("app.js");
    assert!(map.contains("\"_paths/shared/cards.py\""), "{map}");
}

#[test]
fn a_relative_import_can_climb_into_a_folder_paths_names() {
    let dir = folder("paths-relative", &[
        ("app/pyproject.toml", "[tool.spidder]\npaths = [\"../shared\"]\n"),
        ("app/app.py", "from ..shared.cards import Card\nfrom cards import Card as Same\n\n@component\ndef App():\n    return div(Card(\"a\"), Same(\"b\"))\n"),
        ("shared/cards.py", CARD),
    ]);
    let project = load(&dir, "app/app.py").expect("loads");
    // One file, however it is reached.
    let outs: Vec<String> = project.modules.iter().map(|m| m.out.display().to_string()).collect();
    assert_eq!(outs, ["_paths/shared/cards.js", "app.js"]);
}

#[test]
fn folders_outside_the_app_need_paths() {
    let dir = folder("paths-missing", &[
        ("app/pyproject.toml", "[tool.spidder]\nentry = \"app.py\"\n"),
        ("app/app.py", "from ..shared.cards import Card\n\n@component\ndef App():\n    return Card(\"a\")\n"),
        ("shared/cards.py", CARD),
    ]);
    let report = load(&dir, "app/app.py").err().expect("rejects");
    assert!(report.contains("is outside") && report.contains("paths = [\"../shared\"]"), "{report}");

    let dir = folder("paths-wrong", &[
        ("app/pyproject.toml", "[tool.spidder]\npaths = [\"../shraed\"]\n"),
        ("app/app.py", "@component\ndef App():\n    return p(\"a\")\n"),
    ]);
    let report = load(&dir, "app/app.py").err().expect("rejects");
    assert!(report.contains("paths names \"../shraed\", which is not a folder"), "{report}");
}

#[test]
fn two_shared_folders_with_one_name_build_apart() {
    let dir = folder("paths-same-name", &[
        ("app/pyproject.toml", "[tool.spidder]\npaths = [\"../a/ui\", \"../b/ui\"]\n"),
        ("app/app.py", "from cards import Card\nfrom buttons import Go\n\n@component\ndef App():\n    return div(Card(\"a\"), Go())\n"),
        ("a/ui/cards.py", CARD),
        ("b/ui/buttons.py", "@component\ndef Go():\n    return button(\"Go\")\n"),
    ]);
    let project = load(&dir, "app/app.py").expect("loads");
    let outs: Vec<String> = project.modules.iter().map(|m| m.out.display().to_string()).collect();
    assert_eq!(outs, ["_paths/ui/cards.js", "_paths/ui-2/buttons.js", "app.js"]);
}

#[test]
fn a_package_is_imported_through_its_init_file() {
    let dir = folder("package", &[
        ("ui.py", UI),
        // `__init__.py` names what the package offers: from its own modules,
        // and what they import.
        ("kit/__init__.py", "from .stat import Stat, double, Badge as Label\n\n__all__ = [\"Stat\", \"double\", \"Label\"]\n"),
        ("kit/stat.py", "from ui import Badge\n\ndef double(n: int) -> int:\n    return n * 2\n\n@component\ndef Stat(n: int):\n    return div(Badge(f\"{n}\"))\n"),
        ("app.py", "from kit import Stat, double, Label\n\n@component\ndef App():\n    return div(Stat(double(2)), Label(\"x\"))\n"),
    ]);
    let project = load(&dir, "app.py").expect("loads");
    let app = module(&project, "app.js");
    // Each name is imported from the file that defines it.
    assert!(app.contains(r#"import { Stat, double } from "./kit/stat.js";"#), "{app}");
    assert!(app.contains(r#"import { Badge as Label } from "./ui.js";"#), "{app}");
    // Calls are still checked against the real signature.
    std::fs::write(dir.join("app.py"), "from kit import Stat\n\n@component\ndef App():\n    return div(Stat(\"x\", m=1))\n").unwrap();
    let err = load(&dir, "app.py").err().expect("a wrong prop is an error");
    assert!(err.contains("`m`"), "{err}");
    // The release bundle holds them once.
    std::fs::write(dir.join("app.py"), "from kit import Stat\n\n@component\ndef App():\n    return div(Stat(1))\n").unwrap();
    let bundle = load(&dir, "app.py").expect("loads").release();
    assert_eq!(bundle.matches("function Stat(").count(), 1, "{bundle}");
}

#[test]
fn a_package_comes_before_a_file_of_the_same_name() {
    let dir = folder("package-first", &[
        ("kit.py", "@component\ndef Old():\n    return p(\"old\")\n"),
        ("kit/__init__.py", "@component\ndef New():\n    return p(\"new\")\n"),
        ("app.py", "from kit import New\n\n@component\ndef App():\n    return div(New())\n"),
    ]);
    let project = load(&dir, "app.py").expect("loads, as Python would, from kit/__init__.py");
    assert!(module(&project, "app.js").contains(r#"from "./kit/__init__.js""#));
}

#[test]
fn a_file_may_hold_only_imports_but_the_app_needs_a_component() {
    let dir = folder("only-imports", &[
        ("ui.py", UI),
        ("kit/__init__.py", ""),
        ("names.py", "from ui import Badge\n"),
        ("app.py", "from names import Badge\n\n@component\ndef App():\n    return div(Badge(\"a\"))\n"),
    ]);
    load(&dir, "app.py").expect("a file of imports can be imported from");
    let err = load(&dir, "names.py").err().expect("but not mounted");
    assert!(err.contains("no `@component` function"), "{err}");
    std::fs::write(dir.join("app.py"), "from kit import X\n\n@component\ndef App():\n    return p(\"x\")\n").unwrap();
    let err = load(&dir, "app.py").err().expect("an empty package defines nothing");
    assert!(err.contains("`kit` defines no `X` (it defines nothing)"), "{err}");
}

#[test]
fn whole_modules_are_imported_by_name_instead() {
    let dir = folder("whole-modules", &[
        ("kit/__init__.py", ""),
        ("kit/stat.py", "@component\ndef Stat():\n    return p(\"s\")\n"),
        ("app.py", "from kit import stat\n\n@component\ndef App():\n    return div(stat.Stat())\n"),
    ]);
    let err = load(&dir, "app.py").err().expect("a module is not a name");
    assert!(err.contains("`stat` is a module of `kit`") && err.contains("`from kit.stat import Stat`"), "{err}");
    std::fs::write(dir.join("app.py"), "import kit\n\n@component\ndef App():\n    return p(\"x\")\n").unwrap();
    let err = load(&dir, "app.py").err().expect("nor is a whole package");
    assert!(err.contains("`import kit` imports the whole module") && err.contains("app.py:1:8"), "{err}");
    std::fs::write(dir.join("kit/__init__.py"), "from . import stat\n").unwrap();
    std::fs::write(dir.join("app.py"), "from kit.stat import Stat\n\n@component\ndef App():\n    return Stat()\n").unwrap();
    load(&dir, "app.py").expect("kit/__init__.py is not read for kit.stat");
    std::fs::write(dir.join("app.py"), "from kit import Stat\n\n@component\ndef App():\n    return Stat()\n").unwrap();
    let err = load(&dir, "app.py").err().expect("from . import names a module");
    assert!(err.contains("`stat` is a module") && err.contains("`from .stat import ...`"), "{err}");
}
