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
//!    list-update code.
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
    let declarations = declarations(runtime);
    let used = runtime_calls(modules);
    let kept = keep(&declarations, &used);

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
            out.push_str(&format!("const {local} = {};\n", script_name(from, export)));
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
    let aliases: Vec<String> = exported.iter().map(|name| format!("__x_{name} as {name}")).collect();
    out.push_str(&format!("export {{ {} }};\n", aliases.join(", ")));
    minify(&out)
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
fn runtime_calls(modules: &[Module]) -> Vec<String> {
    let mut used = Vec::new();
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
