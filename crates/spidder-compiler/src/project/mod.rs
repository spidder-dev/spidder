//! Loading a component file together with every file it imports components
//! from, the way Python finds modules.
//!
//! The entry file's folder is the project root:
//!
//! | Import line | File |
//! |---|---|
//! | `from ui import Badge` | `<root>/ui.py` |
//! | `from components.ui import Badge` | `<root>/components/ui.py` |
//! | `from .ui import Badge` | `ui.py` beside the importing file |
//! | `from ..ui import Badge` | `ui.py` one folder up |
//!
//! `spidder.ui` (or `spidder_ui`), the component library, is spidder Python
//! like any other file, compiled and checked with the app. It comes from the
//! `spidder-ui` package installed beside the compiler, or from the compiler's
//! built-in copy: see `library.rs`.
//!
//! A module with no such file (`typing`, `spidder`) is not ours, and is left
//! alone: calling one of its names as a component is reported by the
//! analyser. Files are analysed dependencies first, so each file is checked
//! against the real signatures of what it imports.

use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

use crate::analyse::{self, Analysis, Imported};
use crate::error::{CompileError, ErrorKind};
use crate::ir::{Arg, ComponentIR, Expr, ModuleIR, Node};
use crate::{bundle, codegen};

use crate::library::Library;

/// Where the component library's JavaScript goes in a development build.
const LIBRARY_OUT: &str = "spidder/ui.js";

/// An entry file and everything it imports, dependencies first.
pub struct Project {
    pub modules: Vec<Module>,
}

/// One loaded and analysed file.
pub struct Module {
    /// The source path, as given or joined from the entry's folder.
    pub path: PathBuf,
    pub source: String,
    /// Where its JavaScript goes, relative to the output folder:
    /// `components/ui.py` becomes `components/ui.js`.
    pub out: PathBuf,
    pub analysis: Analysis,
    /// The components it imports, as the analyser saw them.
    pub imported: Vec<Imported>,
    /// Each imported module name, and the index of its module.
    pub deps: Vec<(String, usize)>,
    /// Shipped with spidder, not a file in the project.
    pub library: bool,
}

impl Project {
    /// Load `entry` and, recursively, every file it imports components from.
    /// An error is returned as a report naming the file and line.
    /// `spidder.ui` is the copy built into the compiler.
    pub fn load(entry: &Path) -> Result<Project, String> {
        Project::load_with(entry, &Library::built_in())
    }

    /// Load `entry`, compiling `spidder.ui` from `library`.
    pub fn load_with(entry: &Path, library: &Library) -> Result<Project, String> {
        let root = entry.parent().map(Path::to_path_buf).unwrap_or_default();
        let mut loader = Loader {
            root,
            modules: Vec::new(),
            by_path: HashMap::new(),
            stack: Vec::new(),
            library: library.clone(),
        };
        loader.load(entry)?;
        // Imported files may hold only helpers and constants; the file that
        // is compiled must have a component to mount.
        let entry_module = loader.modules.last().expect("the entry is always loaded");
        if entry_module.analysis.ir.components.is_empty() {
            return Err(CompileError::new(ErrorKind::NoComponent, 0.into())
                .report(&entry_module.source, &entry.display().to_string()));
        }
        Ok(Project { modules: loader.modules })
    }

    /// The file that was asked for.
    pub fn entry(&self) -> &Module {
        self.modules.last().expect("the entry is always loaded")
    }

    /// Every source file in the project, for a watcher. Library modules are
    /// part of the compiler, not files to watch.
    pub fn sources(&self) -> Vec<PathBuf> {
        self.modules.iter().filter(|m| !m.library).map(|m| m.path.clone()).collect()
    }

    /// A development build: one module per file, importing each other and
    /// the shared runtime at `runtime.js` in the output folder.
    pub fn emit(&self) -> Vec<(PathBuf, String)> {
        self.modules
            .iter()
            .map(|module| {
                let here = module.out.parent().unwrap_or(Path::new(""));
                let runtime = relative(here, Path::new("runtime.js"));
                let path_of = |spec: &str| {
                    let (_, index) = module.deps.iter().find(|(dep, _)| dep == spec).expect("resolved");
                    relative(here, &self.modules[*index].out)
                };
                (module.out.clone(), codegen::emit_with(&module.analysis.ir, &runtime, &path_of))
            })
            .collect()
    }

    /// A release build: every file in one minified bundle, holding only the
    /// components the entry file's components use, directly or not. Using
    /// one component from a library does not ship the rest of it.
    pub fn release(&self) -> String {
        let used = self.used_components();
        let is_used = |index: usize, name: &str| used.contains(&(index, name.to_string()));
        let defines = |index: usize, name: &str| {
            self.modules[index].analysis.ir.definitions.iter().any(|d| d.name() == name)
        };
        // Files whose helpers and constants a shipped file imports. A file
        // ships all its helpers and constants: they are small, and helpers
        // call one another.
        let mut needed: std::collections::HashSet<usize> = (0..self.modules.len())
            .filter(|index| self.modules[*index].analysis.ir.components.iter().any(|c| is_used(*index, &c.name)))
            .collect();
        loop {
            let more: Vec<usize> = needed
                .iter()
                .flat_map(|index| {
                    let module = &self.modules[*index];
                    module.imported.iter().filter_map(|import| {
                        let (_, dep) =
                            module.deps.iter().find(|(spec, _)| *spec == import.module).expect("resolved");
                        defines(*dep, &import.name).then_some(*dep)
                    })
                })
                .filter(|dep| !needed.contains(dep))
                .collect();
            if more.is_empty() {
                break;
            }
            needed.extend(more);
        }
        let id = |module: &Module| module.out.with_extension("").to_string_lossy().replace('\\', "/");
        let mut shipped: Vec<(&Module, ModuleIR)> = self
            .modules
            .iter()
            .enumerate()
            .filter(|(index, _)| needed.contains(index))
            .map(|(index, module)| {
                let mut ir = module.analysis.ir.clone();
                ir.components.retain(|component| is_used(index, &component.name));
                (module, ir)
            })
            .collect();
        let entry = shipped.len() - 1;
        if class_names_always_empty(&shipped.iter().map(|(_, ir)| ir).collect::<Vec<_>>(), entry) {
            for (_, ir) in &mut shipped {
                drop_class_merging(ir);
            }
        }
        let modules: Vec<bundle::Module> = shipped
            .into_iter()
            .map(|(module, ir)| bundle::Module {
                id: id(module),
                code: codegen::emit_bundled(&ir),
                exports: ir
                    .definitions
                    .iter()
                    .map(|definition| definition.name())
                    .chain(ir.components.iter().map(|component| component.name.as_str()))
                    .map(codegen::js_name)
                    .collect(),
                imports: module
                    .imported
                    .iter()
                    .filter(|import| {
                        let (_, dep) =
                            module.deps.iter().find(|(spec, _)| *spec == import.module).expect("resolved");
                        is_used(*dep, &import.name) || defines(*dep, &import.name)
                    })
                    .map(|import| {
                        let (_, index) =
                            module.deps.iter().find(|(dep, _)| *dep == import.module).expect("resolved");
                        (
                            id(&self.modules[*index]),
                            codegen::js_name(&import.name),
                            codegen::js_name(&import.local),
                        )
                    })
                    .collect(),
            })
            .collect();
        bundle::release(crate::RUNTIME_JS, &modules)
    }
}

impl Project {
    /// Every (module index, component name) reachable from the entry
    /// file's components by following component calls, across files.
    fn used_components(&self) -> std::collections::HashSet<(usize, String)> {
        let entry = self.modules.len() - 1;
        let mut used = std::collections::HashSet::new();
        let mut pending: Vec<(usize, String)> = self.modules[entry]
            .analysis
            .ir
            .components
            .iter()
            .map(|component| (entry, component.name.clone()))
            .collect();
        while let Some((index, name)) = pending.pop() {
            if !used.insert((index, name.clone())) {
                continue;
            }
            let module = &self.modules[index];
            let Some(component) = module.analysis.ir.components.iter().find(|c| c.name == name) else {
                continue;
            };
            let mut called = Vec::new();
            calls(&component.root, &mut called);
            for callee in called {
                if module.analysis.ir.components.iter().any(|c| c.name == callee) {
                    pending.push((index, callee));
                } else if let Some(import) = module.imported.iter().find(|i| i.local == callee) {
                    let (_, dep) =
                        module.deps.iter().find(|(spec, _)| *spec == import.module).expect("resolved");
                    pending.push((*dep, import.name.clone()));
                }
            }
        }
        used
    }
}

/// Whether `className` is `""` in every component a release bundle ships:
/// no call passes `className=` other than `""` or the caller's own
/// `className` (`Menu` hands its own to its `Button`), every `className`
/// parameter defaults to `""`, and no component the entry file exports takes
/// one, since a page can mount those from JavaScript with any props it
/// likes. Passing on a `className` that is always `""` passes `""`, so these
/// together make every one of them `""`. `modules` lists the shipped files,
/// the entry at `entry`.
///
/// Then `merge_classes(ours, className)` is always `ours`, and the bundle
/// can leave out the runtime's class merging, about 2 KB gzipped, in an app
/// that uses `spidder.ui` without restyling it.
fn class_names_always_empty(modules: &[&ModuleIR], entry: usize) -> bool {
    let components = || modules.iter().flat_map(|module| module.components.iter());
    let takes_class_name = |component: &ComponentIR| component.props.iter().any(|prop| prop.name == "className");
    let defaults_empty = components()
        .flat_map(|component| component.props.iter())
        .filter(|prop| prop.name == "className")
        .all(|prop| prop.default == Some(Expr::Str(String::new())));
    defaults_empty
        && !modules[entry].components.iter().any(takes_class_name)
        && !components().any(|component| passes_class_name(&component.root))
}

/// Whether a view passes a component a `className` that may not be `""`,
/// anywhere inside it.
fn passes_class_name(node: &Node) -> bool {
    match node {
        Node::Element { children, .. } => children.iter().any(passes_class_name),
        Node::Show { then, otherwise, .. } => then.iter().chain(otherwise.iter()).any(|branch| passes_class_name(branch)),
        Node::Each { row, .. } => passes_class_name(row),
        Node::Component { args, .. } => args.iter().any(|(name, arg)| match arg {
            Arg::Value(Expr::PropRead(prop)) if prop == "className" => false,
            Arg::Value(Expr::Str(text)) if text.is_empty() => false,
            Arg::Children(nodes) => nodes.iter().any(passes_class_name),
            _ => name == "className",
        }),
        Node::Text(_) | Node::Slot(_) => false,
    }
}

/// Compile `merge_classes(ours, className)` as `ours`, for a bundle where
/// `className` is always `""` (see `class_names_always_empty`). Calls left
/// anywhere this does not look, such as in a handler, keep the runtime's
/// merging: that costs size, never correctness.
fn drop_class_merging(module: &mut ModuleIR) {
    for component in &mut module.components {
        for signal in &mut component.signals {
            plain_classes(&mut signal.initial);
        }
        plain_classes_in(&mut component.root);
    }
}

fn plain_classes_in(node: &mut Node) {
    match node {
        Node::Element { class_name, attrs, children, .. } => {
            class_name.iter_mut().for_each(plain_classes);
            attrs.iter_mut().for_each(|(_, value)| plain_classes(value));
            children.iter_mut().for_each(plain_classes_in);
        }
        Node::Text(value) => plain_classes(value),
        Node::Show { test, then, otherwise, .. } => {
            plain_classes(test);
            then.iter_mut().chain(otherwise.iter_mut()).for_each(|branch| plain_classes_in(branch));
        }
        Node::Each { source, key, row, .. } => {
            plain_classes(source);
            key.iter_mut().for_each(plain_classes);
            plain_classes_in(row);
        }
        Node::Component { args, .. } => {
            for (_, arg) in args {
                match arg {
                    Arg::Value(value) => plain_classes(value),
                    Arg::Children(nodes) => nodes.iter_mut().for_each(plain_classes_in),
                    Arg::Callback(_) => {}
                }
            }
        }
        Node::Slot(_) => {}
    }
}

fn plain_classes(expr: &mut Expr) {
    expr.children_mut().into_iter().for_each(plain_classes);
    if let Expr::Call { function, args } = expr {
        let merges_nothing = match args.as_slice() {
            [_] => true,
            [_, yours] => matches!(yours, Expr::PropRead(name) if name == "className")
                || *yours == Expr::Str(String::new()),
            _ => false,
        };
        if function == "mergeClasses" && merges_nothing {
            *expr = args.swap_remove(0);
        }
    }
}

/// The names of the components a view calls, including inside `children`.
fn calls(node: &Node, found: &mut Vec<String>) {
    match node {
        Node::Element { children, .. } => children.iter().for_each(|child| calls(child, found)),
        Node::Show { then, otherwise, .. } => {
            then.iter().chain(otherwise.iter()).for_each(|branch| calls(branch, found));
        }
        Node::Each { row, .. } => calls(row, found),
        Node::Component { name, args, .. } => {
            found.push(name.clone());
            for (_, arg) in args {
                if let Arg::Children(nodes) = arg {
                    nodes.iter().for_each(|child| calls(child, found));
                }
            }
        }
        Node::Text(_) | Node::Slot(_) => {}
    }
}

struct Loader {
    root: PathBuf,
    modules: Vec<Module>,
    /// Canonical path to module index, so a shared file loads once.
    by_path: HashMap<PathBuf, usize>,
    /// Files being loaded, outermost first, to report circular imports.
    stack: Vec<(PathBuf, PathBuf)>,
    /// What `spidder.ui` and `spidder_ui` compile from.
    library: Library,
}

impl Loader {
    fn load(&mut self, path: &Path) -> Result<usize, String> {
        let display = path.display().to_string();
        let canonical = std::fs::canonicalize(path)
            .map_err(|err| format!("error: cannot read {display}: {err}"))?;
        if let Some(index) = self.by_path.get(&canonical) {
            return Ok(*index);
        }
        if let Some(start) = self.stack.iter().position(|(seen, _)| *seen == canonical) {
            let mut chain: Vec<String> =
                self.stack[start..].iter().map(|(_, shown)| shown.display().to_string()).collect();
            chain.push(display);
            return Err(format!(
                "error: circular import: {}. Components can use each other within one file, \
                 but two files cannot import from each other",
                chain.join(" → ")
            ));
        }

        let source = std::fs::read_to_string(path)
            .map_err(|err| format!("error: cannot read {display}: {err}"))?;
        let report = |err: CompileError| err.report(&source, &display);
        let lines = analyse::import_lines(&source).map_err(report)?;

        self.stack.push((canonical.clone(), path.to_path_buf()));
        let mut imported = Vec::new();
        let mut deps: Vec<(String, usize)> = Vec::new();
        for line in &lines {
            if line.module == "spidder" {
                continue;
            }
            let loaded = if crate::library::MODULES.contains(&line.module.as_str()) {
                Some(self.load_library())
            } else {
                self.resolve(&line.module, path).map(|file| self.load(&file))
            };
            let Some(loaded) = loaded else { continue };
            let index = match loaded {
                Ok(index) => index,
                Err(err) => {
                    self.stack.pop();
                    return Err(err);
                }
            };
            if !deps.iter().any(|(dep, _)| *dep == line.module) {
                deps.push((line.module.clone(), index));
            }
            let dep = &self.modules[index];
            for name in &line.names {
                let Some(signature) =
                    dep.analysis.signatures.iter().find(|signature| signature.name() == name.name)
                else {
                    self.stack.pop();
                    let found: Vec<&str> =
                        dep.analysis.signatures.iter().map(|signature| signature.name()).collect();
                    return Err(report(CompileError::new(
                        ErrorKind::NoSuchComponent {
                            module: line.module.clone(),
                            name: name.name.clone(),
                            found: found.join(", "),
                        },
                        name.at.into(),
                    )));
                };
                imported.push(Imported {
                    module: line.module.clone(),
                    name: name.name.clone(),
                    local: name.local.clone(),
                    signature: signature.exported(),
                });
            }
        }
        self.stack.pop();

        let analysis = analyse::analyse_module(&source, &imported).map_err(report)?;
        let out = self.output_path(path)?;
        self.modules.push(Module {
            path: path.to_path_buf(),
            source,
            out,
            analysis,
            imported,
            deps,
            library: false,
        });
        let index = self.modules.len() - 1;
        self.by_path.insert(canonical, index);
        Ok(index)
    }

    /// Load the component library, once, whichever name imports it.
    fn load_library(&mut self) -> Result<usize, String> {
        let key = PathBuf::from("<spidder>/spidder/ui.py");
        if let Some(index) = self.by_path.get(&key) {
            return Ok(*index);
        }
        let Library { source, shown, .. } = &self.library;
        // An error here is a bug in the components, but report it like any other.
        let analysis = analyse::analyse_module(source, &[]).map_err(|err| err.report(source, shown))?;
        self.modules.push(Module {
            path: PathBuf::from(shown),
            source: source.to_string(),
            out: PathBuf::from(LIBRARY_OUT),
            analysis,
            imported: Vec::new(),
            deps: Vec::new(),
            library: true,
        });
        let index = self.modules.len() - 1;
        self.by_path.insert(key, index);
        Ok(index)
    }

    /// The file a module name refers to, if it is one of ours.
    fn resolve(&self, module: &str, importer: &Path) -> Option<PathBuf> {
        let level = module.chars().take_while(|c| *c == '.').count();
        let name = &module[level..];
        if name.is_empty() {
            // `from . import ui` names modules, not components.
            return None;
        }
        let mut base = if level == 0 {
            self.root.clone()
        } else {
            importer.parent().map(Path::to_path_buf).unwrap_or_default()
        };
        for _ in 1..level {
            base = base.parent().map(Path::to_path_buf).unwrap_or_default();
        }
        let file = base.join(format!("{}.py", name.replace('.', "/")));
        file.is_file().then_some(file)
    }

    /// Where a file's JavaScript goes, mirroring its place under the root.
    fn output_path(&self, path: &Path) -> Result<PathBuf, String> {
        let root = std::fs::canonicalize(if self.root.as_os_str().is_empty() {
            Path::new(".")
        } else {
            &self.root
        })
        .map_err(|err| format!("error: cannot read {}: {err}", self.root.display()))?;
        let file = std::fs::canonicalize(path)
            .map_err(|err| format!("error: cannot read {}: {err}", path.display()))?;
        let inside = file.strip_prefix(&root).map_err(|_| {
            format!(
                "error: {} is outside {}, the entry file's folder. Importing from \
                 outside it is not supported yet",
                path.display(),
                root.display()
            )
        })?;
        Ok(inside.with_extension("js"))
    }
}

/// The import path from a module in folder `from` to the file `to`, both
/// relative to the output folder: always starting with `./` or `../`.
fn relative(from: &Path, to: &Path) -> String {
    let parts = |path: &Path| -> Vec<String> {
        path.components()
            .filter_map(|part| match part {
                Component::Normal(name) => Some(name.to_string_lossy().to_string()),
                _ => None,
            })
            .collect()
    };
    let (from, to) = (parts(from), parts(to));
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let ups = from.len() - common;
    let rest = to[common..].join("/");
    if ups == 0 { format!("./{rest}") } else { format!("{}{rest}", "../".repeat(ups)) }
}

#[cfg(test)]
mod tests {
    use super::relative;
    use std::path::Path;

    #[test]
    fn relative_paths() {
        assert_eq!(relative(Path::new(""), Path::new("ui.js")), "./ui.js");
        assert_eq!(relative(Path::new(""), Path::new("components/ui.js")), "./components/ui.js");
        assert_eq!(relative(Path::new("components"), Path::new("runtime.js")), "../runtime.js");
        assert_eq!(relative(Path::new("a/b"), Path::new("a/c/x.js")), "../c/x.js");
        assert_eq!(relative(Path::new("a"), Path::new("a/x.js")), "./x.js");
    }
}
