//! Release bundles: one minified file holding the app and only the parts of
//! the runtime it uses.
//!
//! A development build writes each module next to the whole, commented
//! runtime, which is easy to read in DevTools. A release build instead:
//!
//! 1. **Tree-shakes the runtime.** It is split into its top-level
//!    declarations. Starting from what the generated code calls (`__rt.name`)
//!    and the public API (`mount`, `signal`, `effect`), declarations are kept
//!    only if something kept refers to them. An app without lists ships no
//!    list-update code. The methods of the standard library's types are
//!    called by name, so each is kept only when the app names it (see
//!    `Marked`): an app that never calls `strftime` ships none of it.
//! 2. **Wraps each part in its own scope.** The runtime and every module
//!    become an immediately-run function returning what they export. Names
//!    can then never collide: a component named `run`, or two files that both
//!    define `Icon`, is fine.
//! 3. **Minifies** the result (see `minify`).

use std::collections::BTreeSet;

use crate::minify::{identifiers, minify};

/// Runtime functions every bundle exports, so a page can mount components
/// and drive their props from JavaScript.
pub const PUBLIC_API: &[&str] = &["mount", "signal", "effect"];

/// One compiled module, ready to bundle.
pub struct Module {
    /// A name unique within the bundle, used for its scope variable.
    pub id: String,
    /// The component functions, from `codegen::emit_bundled`.
    pub code: String,
    /// Component names this module exports.
    pub exports: Vec<String>,
    /// Names it uses from earlier modules: (module id, exported name, local name).
    pub imports: Vec<(String, String, String)>,
    /// JavaScript functions it declares with `@js`: (where from, relative to
    /// the bundle or a URL; the name there; the local name).
    pub scripts: Vec<(String, String, String)>,
}

/// Whether `name` can be written bare in an import: `drawChart`, `default`.
fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|first| first.is_ascii_alphabetic() || first == '_' || first == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

/// Build a release bundle. `modules` must list dependencies before the
/// modules that use them; the last one is the entry, whose components the
/// bundle exports.
pub fn release(runtime: &str, modules: &[Module]) -> String {
    minify(&main_bundle(runtime, modules, &[], false))
}

/// One page of a release split by page (`spidder build --split`): a file
/// of its own, which the main bundle loads the first time the page shows.
pub struct Page {
    /// Its path from the output folder, e.g. `_pages/About.js`.
    pub file: String,
    /// Its components, by the file they come from, dependencies first. An
    /// import from a module `id` of this page is written `page:id`; any
    /// other comes from the main bundle.
    pub modules: Vec<Module>,
    /// The page component: (its module's id, its name).
    pub export: (String, String),
}

/// A release split by page: the main bundle, as `release` makes it but
/// without the pages' code, and each page's file, in the order of `pages`.
/// The main bundle also exports the runtime and each module's scope, for
/// the pages to import; `main_file` is its path from the output folder.
pub fn release_split(runtime: &str, modules: &[Module], pages: &[Page], main_file: &str) -> (String, Vec<String>) {
    let in_pages: Vec<&Module> = pages.iter().flat_map(|page| &page.modules).collect();
    let main = minify(&main_bundle(runtime, modules, &in_pages, true));
    let files = pages.iter().map(|page| minify(&page_file(page, main_file))).collect();
    (main, files)
}

/// A page's file: its modules, each in its own scope, importing the
/// runtime and the main bundle's scopes they use.
fn page_file(page: &Page, main_file: &str) -> String {
    let up = "../".repeat(page.file.matches('/').count());
    let mut from_main: BTreeSet<String> = BTreeSet::from(["__rt".to_string()]);
    let mut body = String::new();
    for module in &page.modules {
        body.push_str(&format!("const {} = (() => {{\n", page_scope_name(&module.id)));
        for (from, name, local) in &module.imports {
            let scope = match from.strip_prefix("page:") {
                Some(id) => page_scope_name(id),
                None => {
                    from_main.insert(scope_name(from));
                    scope_name(from)
                }
            };
            body.push_str(&format!("const {local} = {scope}.{name};\n"));
        }
        body.push_str(&module.code);
        body.push_str(&format!("return {{ {} }};\n}})();\n", module.exports.join(", ")));
    }
    let (id, name) = &page.export;
    let names: Vec<&str> = from_main.iter().map(String::as_str).collect();
    format!(
        "// Built by spidder (release, one page). Do not edit.\nimport {{ {} }} from \"{up}{main_file}\";\n{body}\
         const __x_{name} = {}.{name};\nexport {{ __x_{name} as {name} }};\n",
        names.join(", "),
        page_scope_name(id),
    )
}

/// The scope variable holding the components of a module in a page's file.
fn page_scope_name(id: &str) -> String {
    format!("__c{}", &scope_name(id)[3..])
}

/// The main bundle, unminified. `elsewhere`: modules in the pages' files,
/// whose runtime calls the main bundle must answer. With `share`, it
/// exports the runtime and each module's scope too, for the pages.
fn main_bundle(runtime: &str, modules: &[Module], elsewhere: &[&Module], share: bool) -> String {
    let mut all: Vec<&Module> = modules.iter().collect();
    all.extend(elsewhere);
    let used = runtime_calls(&all);
    let uses = |libraries: &[&str]| used.iter().any(|name| libraries.iter().any(|prefix| name.starts_with(prefix)));
    let runtime = if uses(CLASS_LIBRARIES) { runtime.to_string() } else { without_marked(runtime, "// class hook") };
    let (declarations, kept) = if uses(RECORD_LIBRARIES) {
        without_unused_entries(&runtime, &all, &used)
    } else {
        without_unused_entries(&without_marked(&runtime, "// record hook"), &all, &used)
    };

    let mut out = String::from("// Built by spidder (release). Do not edit.\n");
    // `@js` functions: one import each at the top, where imports must be,
    // handed to the module that declares them below.
    let mut scripts: Vec<(&str, &str)> = Vec::new();
    for module in modules {
        for (from, export, _) in &module.scripts {
            if !scripts.contains(&(from.as_str(), export.as_str())) {
                scripts.push((from, export));
                let imported = if is_identifier(export) { export.clone() } else { format!("{export:?}") };
                out.push_str(&format!("import {{ {imported} as __js{} }} from {from:?};\n", scripts.len()));
            }
        }
    }
    let script_name = |from: &str, export: &str| {
        let index = scripts.iter().position(|known| *known == (from, export)).expect("imported above");
        format!("__js{}", index + 1)
    };
    out.push_str("const __rt = (() => {\n");
    for declaration in declarations.iter().filter(|d| kept.contains(&d.name)) {
        out.push_str(&declaration.code);
        out.push('\n');
    }
    // Only what the modules call, plus the public API, leaves the scope.
    let mut returned: Vec<&str> = used.iter().map(String::as_str).collect();
    for name in PUBLIC_API {
        if !returned.contains(name) {
            returned.push(name);
        }
    }
    out.push_str(&format!("return {{ {} }};\n}})();\n", returned.join(", ")));

    for module in modules {
        out.push_str(&format!("const {} = (() => {{\n", scope_name(&module.id)));
        for (from, name, local) in &module.imports {
            out.push_str(&format!("const {local} = {}.{name};\n", scope_name(from)));
        }
        for (from, export, local) in &module.scripts {
            out.push_str(&format!("const {local} = __rt.jsFunction({});\n", script_name(from, export)));
        }
        out.push_str(&module.code);
        out.push_str(&format!("return {{ {} }};\n}})();\n", module.exports.join(", ")));
    }

    // Exported under other names: a top-level `const Number` for a component
    // called `Number` would be what the runtime reaches when it calls
    // JavaScript's `Number()`, and the same for `Map`, `Set`, `Math`...
    let entry = modules.last().expect("at least one module");
    let mut exported: Vec<&str> = Vec::new();
    for name in &entry.exports {
        out.push_str(&format!("const __x_{name} = {}.{name};\n", scope_name(&entry.id)));
        exported.push(name);
    }
    for name in PUBLIC_API {
        // A component of the same name wins; the runtime's stays reachable
        // through the component module's own import of it.
        if !entry.exports.iter().any(|export| export == name) {
            out.push_str(&format!("const __x_{name} = __rt.{name};\n"));
            exported.push(name);
        }
    }
    let mut aliases: Vec<String> = exported.iter().map(|name| format!("__x_{name} as {name}")).collect();
    if share {
        aliases.push("__rt".to_string());
        aliases.extend(modules.iter().map(|module| scope_name(&module.id)));
    }
    out.push_str(&format!("export {{ {} }};\n", aliases.join(", ")));
    out
}

/// The scope variable holding a module's exports.
fn scope_name(id: &str) -> String {
    let safe: String =
        id.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    format!("__m_{safe}")
}

/// One top-level declaration of the runtime.
struct Declaration {
    name: String,
    /// Its source, without `export`.
    code: String,
    /// Other declarations it refers to.
    refers_to: BTreeSet<String>,
}

/// Split the runtime into its top-level declarations.
///
/// The runtime is written for this: every top-level declaration starts at
/// column 0 with `function`, `export function`, `const` or `let`, and nothing
/// else does. A declaration runs until the next one; the comments in
/// between are removed by the minifier.
fn declarations(runtime: &str) -> Vec<Declaration> {
    let mut starts: Vec<(usize, String)> = Vec::new();
    let mut offset = 0;
    for line in runtime.split_inclusive('\n') {
        let declaration = line.strip_prefix("export ").unwrap_or(line);
        let rest = ["function ", "const ", "let ", "class "]
            .iter()
            .find_map(|keyword| declaration.strip_prefix(keyword));
        if let Some(rest) = rest {
            let name: String =
                rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            starts.push((offset, name));
        }
        offset += line.len();
    }

    let mut declarations: Vec<Declaration> = starts
        .iter()
        .enumerate()
        .map(|(index, (start, name))| {
            let end = starts.get(index + 1).map_or(runtime.len(), |(next, _)| *next);
            let text = &runtime[*start..end];
            let code = text.strip_prefix("export ").unwrap_or(text).trim_end().to_string();
            Declaration { name: name.clone(), code, refers_to: BTreeSet::new() }
        })
        .collect();

    let names: Vec<String> = declarations.iter().map(|d| d.name.clone()).collect();
    for declaration in &mut declarations {
        // Names in its code: not in comments, strings or the text of a
        // template, and not properties (`a.every`), so a word that only
        // looks like a runtime name keeps nothing. A local variable with a
        // runtime name still does, which can only keep too much.
        let words = identifiers(&declaration.code);
        declaration.refers_to = names
            .iter()
            .filter(|name| **name != declaration.name && words.contains(name.as_str()))
            .cloned()
            .collect();
    }
    declarations
}

/// Runtime names the modules call, as `__rt.name`, in first-use order.
/// The runtime functions of the standard library that need lines marked
/// `// record hook`, all named with one of these: those that make a value
/// with hooks (a `datetime.date`, a `Counter`, an object of the app's own
/// classes, a builtin type from `type()`), and those whose errors are kinds
/// of another (a JSONDecodeError and a StatisticsError are ValueErrors, an
/// error class of the app's is a kind of its base).
const RECORD_LIBRARIES: &[&str] =
    &["pyDt", "pyCol", "pyJson", "pyStat", "pyRe", "pyClass", "pyType", "pyErrorClass", "pyUuid", "pyZoneInfo", "pyTimeStrftime"];

/// The runtime functions that need lines marked `// class hook`, the checks
/// only objects of the app's own classes reach (`len()` calling `__len__`,
/// `str()` of a class): those that make a class, `type()`, and a class read
/// as a value. Each is a record library too.
const CLASS_LIBRARIES: &[&str] = &["pyClass", "pyType"];

/// The runtime without its lines marked `marker` at their end: for
/// `// record hook`, the checks in its core functions (`+`, `<`, `str()`)
/// that hand a library record to its own hooks; for `// class hook`, those
/// only an object of the app's own classes reaches. An app that makes no
/// such value never reaches them, so it ships the core functions without them.
fn without_marked(runtime: &str, marker: &str) -> String {
    runtime.lines().filter(|line| !line.trim_end().ends_with(marker)).map(|line| format!("{line}\n")).collect()
}

/// A line of the runtime that an app may not need, marked at its end:
///
/// - `// method`: an entry of a library type's `methods`, such as a date's
///   `strftime`. Methods are called by name (`__rt.pyMethod(day, "strftime",
///   ...)`), so one is kept only when its name is a string in the app's code,
///   or in a `pyMethod` call of the runtime that the app keeps.
/// - `// hook for NAME`: kept only when the runtime function NAME is, such
///   as a date's `format`, which only `pyFormat` reads.
///
/// A marked line that opens a block (`group: (m, args) => {`) takes the
/// lines after it, up to the one at its own indentation that closes it.
struct Marked {
    /// Its lines, as indices into the runtime's lines: [first, last].
    lines: (usize, usize),
    need: Need,
}

enum Need {
    /// A method's name.
    Method(String),
    /// A runtime function's name.
    Function(String),
}

fn marked_entries(lines: &[&str]) -> Vec<Marked> {
    let mut marked = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let line = line.trim_end();
        let (code, need) = if let Some(code) = line.strip_suffix("// method") {
            let name: String = code.trim_start().chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            (code, Need::Method(name))
        } else if let Some((code, name)) = line.rsplit_once("// hook for ") {
            (code, Need::Function(name.to_string()))
        } else {
            continue;
        };
        let mut last = index;
        if code.trim_end().ends_with('{') {
            let indent = code.len() - code.trim_start().len();
            last = (index + 1..lines.len())
                .find(|&next| {
                    let text = lines[next];
                    !text.trim().is_empty() && text.len() - text.trim_start().len() == indent
                })
                .expect("a marked block closes at its own indentation");
        }
        marked.push(Marked { lines: (index, last), need });
    }
    marked
}

/// The declarations of the runtime without the marked entries the app
/// doesn't need (see `Marked`), and those of them it keeps. Keeping one can
/// make another needed (a method that calls `pyFormat`), so this goes on
/// until nothing more is.
fn without_unused_entries(runtime: &str, modules: &[&Module], used: &[String]) -> (Vec<Declaration>, BTreeSet<String>) {
    let lines: Vec<&str> = runtime.lines().collect();
    let marked = marked_entries(&lines);
    let quoted = |code: &str, name: &str| code.contains(&format!("\"{name}\"")) || code.contains(&format!("'{name}'"));
    let mut methods: BTreeSet<&str> = BTreeSet::new();
    for entry in &marked {
        if let Need::Method(name) = &entry.need
            && modules.iter().any(|module| quoted(&module.code, name))
        {
            methods.insert(name);
        }
    }
    let mut functions: BTreeSet<&str> = BTreeSet::new();
    loop {
        let mut dropped = vec![false; lines.len()];
        for entry in &marked {
            let needed = match &entry.need {
                Need::Method(name) => methods.contains(name.as_str()),
                Need::Function(name) => functions.contains(name.as_str()),
            };
            if !needed {
                dropped[entry.lines.0..=entry.lines.1].fill(true);
            }
        }
        let trimmed: String =
            lines.iter().zip(&dropped).filter(|(_, dropped)| !**dropped).map(|(line, _)| format!("{line}\n")).collect();
        let declarations = declarations(&trimmed);
        let kept = keep(&declarations, used);
        let mut more = false;
        for entry in &marked {
            match &entry.need {
                Need::Function(name) if kept.contains(name) => more |= functions.insert(name),
                Need::Method(name) => {
                    let calls = declarations
                        .iter()
                        .any(|d| kept.contains(&d.name) && d.code.contains("pyMethod(") && quoted(&d.code, name));
                    if calls {
                        more |= methods.insert(name);
                    }
                }
                Need::Function(_) => {}
            }
        }
        if !more {
            return (declarations, kept);
        }
    }
}

fn runtime_calls(modules: &[&Module]) -> Vec<String> {
    let mut used = Vec::new();
    // Each `@js` function is bound through `jsFunction` (see `main_bundle`).
    if modules.iter().any(|module| !module.scripts.is_empty()) {
        used.push("jsFunction".to_string());
    }
    for module in modules {
        let mut rest = module.code.as_str();
        while let Some(index) = rest.find("__rt.") {
            rest = &rest[index + "__rt.".len()..];
            let name: String =
                rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if !used.contains(&name) {
                used.push(name);
            }
        }
    }
    used
}

/// Every declaration reachable from what is used and the public API.
fn keep(declarations: &[Declaration], used: &[String]) -> BTreeSet<String> {
    let mut kept = BTreeSet::new();
    let mut pending: Vec<String> = used.to_vec();
    pending.extend(PUBLIC_API.iter().map(|name| name.to_string()));
    while let Some(name) = pending.pop() {
        if !kept.insert(name.clone()) {
            continue;
        }
        match declarations.iter().find(|d| d.name == name) {
            Some(declaration) => pending.extend(declaration.refers_to.iter().cloned()),
            None => panic!("generated code calls `__rt.{name}`, which the runtime does not define"),
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUNTIME: &str = "\
// header comment
let CURRENT = null;

/** A signal. */
export function signal(v) {
  return { get: () => v, set: (n) => schedule(n) };
}

export function effect(fn) { CURRENT = fn; fn(); }

export function untrack(fn) { return fn(); }

export function mount(c, t) { const n = untrack(() => c()); t.appendChild(n); }

export function each() { return longest([]); }

function longest(values) { return values; }

function schedule(n) { /* uses each? no: comments do not count */ return n; }
";

    fn module(code: &str) -> Module {
        Module { id: "app".into(), code: code.into(), exports: vec!["App".into()], imports: vec![], scripts: vec![] }
    }

    #[test]
    fn keeps_only_what_is_reachable() {
        let bundle = release(RUNTIME, &[module("function App() { return __rt.effect(() => 1); }\n")]);
        for kept in ["function signal", "function effect", "function mount", "function untrack", "function schedule", "let CURRENT"] {
            assert!(bundle.contains(kept), "`{kept}` should be kept:\n{bundle}");
        }
        for dropped in ["function each", "function longest"] {
            assert!(!bundle.contains(dropped), "`{dropped}` is unused:\n{bundle}");
        }
    }

    #[test]
    fn follows_references_between_declarations() {
        let bundle = release(RUNTIME, &[module("function App() { return __rt.each(); }\n")]);
        assert!(bundle.contains("function each") && bundle.contains("function longest"), "{bundle}");
    }

    #[test]
    fn a_property_or_a_string_with_a_runtime_name_keeps_nothing() {
        // `a.each(...)`, `"each"` and the text of a template only look like the
        // runtime's `each`; `${longest(v)}` inside a template is a real use.
        let runtime = format!(
            "{RUNTIME}\nexport function check(a, v) {{ a.each(); log(\"each\", `each of ${{longest(v)}}`); }}\n"
        );
        let bundle = release(&runtime, &[module("function App() { return __rt.check([], 1); }\n")]);
        assert!(!bundle.contains("function each"), "`each` is only named, never used:\n{bundle}");
        assert!(bundle.contains("function longest"), "`longest` is called inside a template:\n{bundle}");
    }

    /// A library type, as the runtime writes one: `pyDtMake` makes it (a
    /// name of a library with records, so the app uses one), and
    /// its methods and format hook are marked.
    const LIBRARY: &str = "\
export function pyDtMake() { return { [RECORD]: HOOKS }; }

const HOOKS = {
  format: (value, spec) => formatted(spec), // hook for pyFormat
  methods: {
    short: (value) => one(value), // method
    long: (value, args) => { // method
      const n = args[0];
      return two(n);
    },
    other: (value) => three(value), // method
  },
};

export function pyFormat(value, spec) { return HOOKS.format(value, spec); }

export function pySplit(text) { return pyMethod(text, \"other\", [], {}); }

export function pyMethod(value, name, args, named) { return value[RECORD].methods[name](value, args, named); }

const RECORD = Symbol(\"record\");
function formatted(spec) { return spec; }
function one(v) { return 1; }
function two(v) { return 2; }
function three(v) { return 3; }
";

    fn library_bundle(app: &str) -> String {
        release(&format!("{RUNTIME}\n{LIBRARY}"), &[module(app)])
    }

    #[test]
    fn keeps_only_the_methods_an_app_calls_by_name() {
        let bundle = library_bundle("function App() { return __rt.pyMethod(__rt.pyDtMake(), \"long\", [1], {}); }\n");
        // The whole of a method of several lines, and what it calls.
        assert!(bundle.contains("long:(value,args)=>{\nconst n=args[0];\nreturn two(n);\n},"), "{bundle}");
        assert!(bundle.contains("function two"), "{bundle}");
        for dropped in ["short:", "function one", "other:", "function three", "format:", "function formatted"] {
            assert!(!bundle.contains(dropped), "`{dropped}` is unused:\n{bundle}");
        }
    }

    #[test]
    fn keeps_a_method_the_runtime_calls_by_name_and_a_hook_its_function_needs() {
        let bundle = library_bundle(
            "function App() { const v = __rt.pyDtMake(); return [__rt.pySplit(v), __rt.pyFormat(v, \"x\")]; }\n",
        );
        for kept in ["other:", "function three", "format:", "function formatted"] {
            assert!(bundle.contains(kept), "`{kept}` is needed:\n{bundle}");
        }
        assert!(!bundle.contains("short:") && !bundle.contains("long:"), "{bundle}");
    }

    #[test]
    fn exports_the_entry_and_the_public_api() {
        let bundle = release(RUNTIME, &[module("function App() {}\n")]);
        assert!(bundle.contains("const __x_App=__m_app.App;"), "{bundle}");
        assert!(bundle.contains("const __x_mount=__rt.mount;"), "{bundle}");
        assert!(bundle.contains("export{__x_App as App,"), "{bundle}");
        assert!(bundle.contains("__x_mount as mount"), "{bundle}");
        assert!(!bundle.contains("export function"), "the runtime's exports are scoped:\n{bundle}");
    }

    #[test]
    fn a_component_named_like_a_javascript_builtin_hides_nothing() {
        // The runtime calls `Number()`: a component called `Number` must not
        // be a name at the bundle's top level.
        let app = Module {
            scripts: vec![],
            id: "app".into(),
            code: "function Number() {}\n".into(),
            exports: vec!["Number".into()],
            imports: vec![],
        };
        let bundle = release(RUNTIME, &[app]);
        assert!(!bundle.contains("const Number"), "{bundle}");
        assert!(bundle.contains("__x_Number as Number"), "{bundle}");
    }

    #[test]
    fn modules_import_from_earlier_modules() {
        let ui = Module {
            scripts: vec![],
            id: "ui".into(),
            code: "function Badge() {}\n".into(),
            exports: vec!["Badge".into()],
            imports: vec![],
        };
        let app = Module {
            scripts: vec![],
            id: "app".into(),
            code: "function App() { return Badge(); }\n".into(),
            exports: vec!["App".into()],
            imports: vec![("ui".into(), "Badge".into(), "Badge".into())],
        };
        let bundle = release(RUNTIME, &[ui, app]);
        assert!(bundle.contains("const __m_ui=(()=>{"), "{bundle}");
        assert!(bundle.contains("const Badge=__m_ui.Badge;"), "{bundle}");
        assert!(!bundle.contains("as Badge"), "only the entry is exported:\n{bundle}");
    }
}
