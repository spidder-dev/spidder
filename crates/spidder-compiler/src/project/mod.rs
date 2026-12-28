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
//! Then the folders `[tool.spidder] paths` names in the app's
//! `pyproject.toml`, for files shared between apps. Their JavaScript goes
//! under `_paths/<folder name>/` in a development build.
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

use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};

use crate::analyse::{self, Analysis, Imported};
use crate::check::Problem;
use crate::error::{CompileError, ErrorKind};
use crate::ir::{Arg, ComponentIR, Expr, ModuleIR, Node};
use crate::sourcemap::{self, Source};
use crate::{bundle, codegen};

use crate::library::Library;

mod class_merging;
mod loader;
pub mod scripts;
mod start;

use class_merging::*;
use loader::*;
pub use scripts::Script;

/// Where the component library's JavaScript goes in a development build.
const LIBRARY_OUT: &str = "spidder/ui.js";

/// An entry file and everything it imports, dependencies first.
pub struct Project {
    pub modules: Vec<Module>,
    /// The app's JavaScript files that `@js` functions name, to copy into
    /// the output beside the compiled modules.
    pub scripts: Vec<Script>,
}

/// What the file given to `Project::check` is to its app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The file the app starts from, which must have a component.
    Entry,
    /// Another of its files. It need not have a component: it can be a file
    /// of helpers that the app imports.
    Part,
    /// A file in no known app: it may be all of one, or a part.
    Alone,
}

/// What `Project::check` found.
pub struct Checked {
    /// The project files it read, as shown in problems.
    pub files: Vec<PathBuf>,
    /// Every error and warning, in the order found.
    pub problems: Vec<Problem>,
}

/// The text of files open in an editor, which may differ from what is
/// saved. `spidder lsp` checks what the developer sees, not the disk: a
/// file here is read from here, and every other file from the disk. A file
/// here need not be saved at all, if its folder is.
#[derive(Clone, Debug, Default)]
pub struct Unsaved {
    /// Canonical path to text: see `unsaved_key`.
    files: HashMap<PathBuf, String>,
}

impl Unsaved {
    /// Read `path` as `text`, until it is removed.
    pub fn set(&mut self, path: &Path, text: String) {
        self.files.insert(unsaved_key(path).unwrap_or_else(|| path.to_path_buf()), text);
    }

    /// Read `path` from the disk again.
    pub fn remove(&mut self, path: &Path) {
        self.files.remove(&unsaved_key(path).unwrap_or_else(|| path.to_path_buf()));
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

/// The key a file is known by in `Unsaved`, the same however its path is
/// written: canonical if it is saved, else its canonical folder and its name.
pub(crate) fn unsaved_key(path: &Path) -> Option<PathBuf> {
    if let Ok(canonical) = std::fs::canonicalize(path) {
        return Some(canonical);
    }
    let folder = path.parent().filter(|folder| !folder.as_os_str().is_empty()).unwrap_or(Path::new("."));
    Some(std::fs::canonicalize(folder).ok()?.join(path.file_name()?))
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

impl Module {
    /// Its name among the project's files, the same on every system:
    /// `components/ui.py`.
    pub fn file(&self) -> String {
        self.out.with_extension("py").to_string_lossy().replace('\\', "/")
    }
}

/// Every warning in the project's own files (not the library's), with the
/// file it is in, in the order of the files and then of their lines.
pub fn warnings(modules: &[Module]) -> Vec<(&Module, crate::lint::Warning)> {
    let sources = sources(modules);
    let read_again = crate::fields::warnings(&sources)
        .into_iter()
        .zip(crate::deprecated::warnings(&sources))
        .zip(crate::class_names::warnings(&sources));
    let mut found = Vec::new();
    for (module, ((fields, deprecated), classes)) in modules.iter().zip(read_again).filter(|(module, _)| !module.library) {
        let mut all = crate::lint::warnings(&module.analysis.ir);
        all.extend(module.analysis.warnings.iter().cloned());
        all.extend(fields);
        all.extend(deprecated);
        all.extend(classes);
        all.sort_by_key(|warning| warning.at);
        found.extend(all.into_iter().map(|warning| (module, warning)));
    }
    found
}

/// Only the warnings for what a later version of spidder will take away.
pub fn deprecated(modules: &[Module]) -> Vec<(&Module, crate::lint::Warning)> {
    let found = crate::deprecated::warnings(&sources(modules));
    modules.iter().zip(found).flat_map(|(module, found)| found.into_iter().map(move |warning| (module, warning))).collect()
}

fn sources(modules: &[Module]) -> Vec<crate::fields::Source<'_>> {
    modules
        .iter()
        .map(|module| crate::fields::Source { text: &module.source, deps: &module.deps, library: module.library })
        .collect()
}

impl Project {
    /// Load `entry` and, recursively, every file it imports components from.
    /// An error is returned as a report naming the file and line.
    /// `spidder.ui` is the copy built into the compiler.
    pub fn load(entry: &Path) -> Result<Project, String> {
        Project::load_with(entry, &Library::built_in())
    }

    /// Load the test file `file` in the project at `root`, for `spidder
    /// test`. `from x import Y` finds `x.py` beside the test, else in the
    /// root, as pytest does; each file's JavaScript goes where it sits
    /// under the root.
    pub fn load_test(file: &Path, root: &Path, library: &Library) -> Result<Project, String> {
        let saved = Unsaved::default();
        let mut loader = Loader::new(root.to_path_buf(), library, &saved);
        loader.search_beside(file);
        let result = loader.load(file);
        if let Some(problem) = loader.problems.first().or(result.as_ref().err().and_then(|problems| problems.first())) {
            return Err(problem.report().to_string());
        }
        let scripts = scripts::collect(&loader.modules).map_err(|problem| problem.report().to_string())?;
        Ok(Project { modules: loader.modules, scripts })
    }

    /// Load `entry`, compiling `spidder.ui` from `library`.
    pub fn load_with(entry: &Path, library: &Library) -> Result<Project, String> {
        let root = entry.parent().map(Path::to_path_buf).unwrap_or_default();
        let saved = Unsaved::default();
        let mut loader = Loader::new(root, library, &saved);
        // The first error, as it was found: in a file it imports before
        // the file itself.
        let result = loader.load(entry);
        if let Some(problem) = loader.problems.first().or(result.as_ref().err().and_then(|problems| problems.first())) {
            return Err(problem.report().to_string());
        }
        // Imported files may hold only helpers and constants; the file that
        // is compiled must have a component to mount, or tests to run.
        let entry_module = loader.modules.last().expect("the entry is always loaded");
        if entry_module.analysis.ir.components.is_empty() && entry_module.analysis.ir.tests().is_empty() {
            return Err(CompileError::new(ErrorKind::NoComponent, 0.into())
                .report(&entry_module.source, &entry.display().to_string()));
        }
        let scripts = scripts::collect(&loader.modules).map_err(|problem| problem.report().to_string())?;
        Ok(Project { modules: loader.modules, scripts })
    }

    /// Check `file` and what it imports, as `spidder check` does: every
    /// error found, not just the first, and the warnings for every file
    /// that compiled. `root` is the folder imports start from, the folder
    /// of the app's entry file, and `role` is what `file` is to that app.
    pub fn check(file: &Path, root: &Path, library: &Library, role: Role) -> Checked {
        Project::check_unsaved(file, root, library, role, &Unsaved::default())
    }

    /// Check as `check` does, reading the files in `unsaved` from there
    /// rather than from the disk, for an editor checking as you type.
    pub fn check_unsaved(file: &Path, root: &Path, library: &Library, role: Role, unsaved: &Unsaved) -> Checked {
        let mut loader = Loader::new(root.to_path_buf(), library, unsaved);
        let is_test = file.file_name().is_some_and(|name| analyse::is_test_file(&name.to_string_lossy()));
        // A test finds what it imports as `spidder test` finds it.
        if is_test {
            loader.search_beside(file);
        }
        let loaded = loader.load(file);
        let mut problems = std::mem::take(&mut loader.problems);
        // A component with an error isn't among a file's components, so which
        // one is last is known only without errors. A file that may be a
        // part is taken for the app if it has an `App`.
        let loaded_whole = loaded.as_ref().ok().filter(|_| problems.is_empty()).map(|index| &loader.modules[*index]);
        let started = loaded_whole.filter(|module| match role {
            Role::Entry => true,
            Role::Part => false,
            Role::Alone => !is_test && module.analysis.ir.components.iter().any(|component| component.name == "App"),
        });
        let start = started.and_then(|module| Some((module, start::warning(&module.analysis.ir, None)?)));
        problems.extend(match loaded {
            Ok(_) if !problems.is_empty() => Vec::new(),
            Ok(index) => {
                let module = &loader.modules[index];
                let unmountable = (role == Role::Entry && module.analysis.ir.components.is_empty()).then(|| {
                    let error = CompileError::new(ErrorKind::NoComponent, 0.into());
                    Problem::error(&error, &module.source, &file.display().to_string())
                });
                unmountable.into_iter().chain(scripts::collect(&loader.modules).err().map(|problem| *problem)).collect()
            }
            Err(stopped) => stopped,
        });
        for (module, warning) in warnings(&loader.modules).into_iter().chain(start) {
            problems.push(Problem::warning(&warning, &module.source, &module.path.display().to_string()));
        }
        Checked { files: loader.read, problems }
    }

    /// Every warning in the project's own files, and the one for a page that
    /// starts with `component`, or with the entry's last if none is asked
    /// for, when that is probably not what was meant.
    pub fn warnings(&self, component: Option<&str>) -> Vec<(&Module, crate::lint::Warning)> {
        let entry = self.entry();
        let start = start::warning(&entry.analysis.ir, component);
        warnings(&self.modules).into_iter().chain(start.map(|warning| (entry, warning))).collect()
    }

    /// The file that was asked for.
    pub fn entry(&self) -> &Module {
        self.modules.last().expect("the entry is always loaded")
    }

    /// Whether any file holds tests, so a build needs the test runtime.
    pub fn has_tests(&self) -> bool {
        self.modules.iter().any(|module| !module.analysis.ir.tests().is_empty())
    }

    /// Whether any file shows pages with a `Router`, so the app answers at
    /// paths other than `/`.
    pub fn has_router(&self) -> bool {
        self.modules
            .iter()
            .flat_map(|module| &module.analysis.ir.components)
            .any(|component| has_router(&component.root))
    }

    /// Whether any value is a `saved_state()`, which the browser keeps under
    /// the app's name.
    pub fn saves_state(&self) -> bool {
        self.modules.iter().map(|module| &module.analysis.ir).any(|ir| {
            ir.components.iter().flat_map(|component| &component.signals).any(|signal| signal.saved.is_some())
                || ir.definitions.iter().any(|definition| matches!(definition, crate::ir::Definition::SharedValue { saved: Some(_), .. }))
        })
    }

    /// The paths of the pages `Router`s show that take no `<param>`, each
    /// once, in the order written: `/`, `/about`. An app without a
    /// `Router` has one page, `/`.
    pub fn static_routes(&self) -> Vec<String> {
        let mut found = Vec::new();
        for component in self.modules.iter().flat_map(|module| &module.analysis.ir.components) {
            static_routes(&component.root, &mut found);
        }
        if !self.has_router() {
            found.push("/".to_string());
        }
        found
    }

    /// Every source file in the project, for a watcher. Library modules are
    /// part of the compiler, not files to watch.
    pub fn sources(&self) -> Vec<PathBuf> {
        let python = self.modules.iter().filter(|m| !m.library).map(|m| m.path.clone());
        python.chain(self.scripts.iter().map(|script| script.source.clone())).collect()
    }

    /// A development build: one module per file, importing each other and
    /// the shared runtime at `runtime.js` in the output folder.
    pub fn emit(&self) -> Vec<(PathBuf, String)> {
        self.emit_modules(false)
    }

    /// A development build, as `emit` writes, for the page `spidder dev`
    /// serves: each element on it also knows its place in the Python, which
    /// `inspect::inspect` describes.
    pub fn emit_inspected(&self) -> Vec<(PathBuf, String)> {
        self.emit_modules(true)
    }

    fn emit_modules(&self, inspected: bool) -> Vec<(PathBuf, String)> {
        self.modules
            .iter()
            .flat_map(|module| {
                let here = module.out.parent().unwrap_or(Path::new(""));
                let runtime = relative(here, Path::new("runtime.js"));
                let path_of = |spec: &str| {
                    let (_, index) = module.deps.iter().find(|(dep, _)| dep == spec).expect("resolved");
                    relative(here, &self.modules[*index].out)
                };
                let file = inspected.then(|| module.file());
                let marked = codegen::emit_dev(&module.analysis.ir, &runtime, &path_of, file.as_deref());
                // A source map beside each module, back to its own Python.
                let name = |extension: &str| {
                    module.out.with_extension(extension).file_name().unwrap_or_default().to_string_lossy().to_string()
                };
                // A file from a folder `paths` names is not served with the
                // app, so its map names it where it is on disk.
                let shared = module.out.starts_with(PATHS_OUT).then(|| file_url(&module.path)).flatten();
                let source = Source { name: shared.unwrap_or_else(|| name("py")), text: &module.source };
                let (code, map) = sourcemap::extract(&marked, &name("js"), &[source]);
                let map_name = format!("{}.map", name("js"));
                let code = format!("{code}//# sourceMappingURL={map_name}\n");
                [(module.out.clone(), code), (module.out.with_extension("js.map"), map)]
            })
            // The app's JavaScript files, beside the modules that import them.
            .chain(self.scripts.iter().map(|script| (script.out.clone(), script.contents.clone())))
            .collect()
    }

    /// A release build: every file in one minified bundle, holding only the
    /// components the entry file's components use, directly or not, and the
    /// helpers and constants that what ships uses. Using one component from
    /// a library does not ship the rest of it.
    pub fn release(&self) -> String {
        sourcemap::strip(&self.release_marked())
    }

    /// A release build, as `release`, and its source map back to every
    /// Python file: (the bundle, the map). `file` is the bundle's name.
    pub fn release_with_map(&self, file: &str) -> (String, String) {
        let sources: Vec<Source> = self
            .modules
            .iter()
            .map(|module| Source { name: module.file(), text: &module.source })
            .collect();
        sourcemap::extract(&self.release_marked(), file, &sources)
    }

    /// A release split by page (`spidder build --split`): the main bundle,
    /// named `main_file`, and each page a `Router` shows in a file of its own
    /// (its path from the output folder, and its code), loaded the first
    /// time the page shows. None when no page can go in a file of its own.
    pub fn release_split(&self, main_file: &str) -> Option<(String, Vec<(String, String)>)> {
        let (main, pages) = self.release_split_marked(main_file)?;
        Some((sourcemap::strip(&main), pages.into_iter().map(|(file, code)| (file, sourcemap::strip(&code))).collect()))
    }

    /// A release split by page, as `release_split`, with a source map for
    /// each file: ((main, its map), [(page's path, its code, its map)]).
    #[allow(clippy::type_complexity)]
    pub fn release_split_with_map(&self, main_file: &str) -> Option<((String, String), Vec<(String, String, String)>)> {
        let sources: Vec<Source> = self
            .modules
            .iter()
            .map(|module| Source { name: module.file(), text: &module.source })
            .collect();
        let (main, pages) = self.release_split_marked(main_file)?;
        let main = sourcemap::extract(&main, main_file, &sources);
        let pages = pages
            .into_iter()
            .map(|(file, code)| {
                // A page's map names the Python from beside the page's file.
                let up = "../".repeat(file.matches('/').count());
                let named: Vec<Source> =
                    sources.iter().map(|source| Source { name: format!("{up}{}", source.name), text: source.text }).collect();
                let name = file.rsplit('/').next().unwrap_or(&file).to_string();
                let (code, map) = sourcemap::extract(&code, &name, &named);
                (file, code, map)
            })
            .collect();
        Some((main, pages))
    }

    /// `release_split`, with source map markers.
    fn release_split_marked(&self, main_file: &str) -> Option<(String, Vec<(String, String)>)> {
        // What the entry file's components reach without going through a
        // `Router` to a page, and the pages its `Router`s show.
        let entry = self.modules.len() - 1;
        let roots: Vec<Key> =
            self.modules[entry].analysis.ir.components.iter().map(|component| (entry, component.name.clone())).collect();
        let (main_reach, pages) = self.reach(roots, false);
        // Each page not in that: what it reaches. A component two pages
        // reach goes in the main bundle, as does a page another page uses.
        let candidates: Vec<(Key, HashSet<Key>)> = pages
            .into_iter()
            .filter(|page| !main_reach.contains(page))
            .map(|page| {
                let (reached, _) = self.reach(vec![page.clone()], true);
                (page, reached.into_iter().filter(|key| !main_reach.contains(key)).collect())
            })
            .collect();
        let mut times: HashMap<&Key, usize> = HashMap::new();
        for (_, reached) in &candidates {
            for key in reached {
                *times.entry(key).or_default() += 1;
            }
        }
        let shared: HashSet<Key> = times.into_iter().filter(|(_, n)| *n > 1).map(|(key, _)| key.clone()).collect();
        let chunks: Vec<(Key, HashSet<Key>)> = candidates
            .iter()
            .filter(|(page, _)| !shared.contains(page))
            .map(|(page, reached)| (page.clone(), reached.iter().filter(|key| !shared.contains(*key)).cloned().collect()))
            .collect();
        if chunks.is_empty() {
            return None;
        }

        // Each page's file, named after it.
        let mut files: Vec<String> = Vec::new();
        for ((_, name), _) in &chunks {
            let base = codegen::js_name(name);
            let file = (1..)
                .map(|n| if n == 1 { format!("_pages/{base}.js") } else { format!("_pages/{base}-{n}.js") })
                .find(|file| !files.contains(file))
                .expect("a free name");
            files.push(file);
        }
        let in_chunk = |key: &Key| chunks.iter().position(|(_, members)| members.contains(key));

        let shipped = self.shipped();
        let main: Vec<(usize, ModuleIR)> = shipped
            .iter()
            .map(|(index, ir)| {
                let mut ir = ir.clone();
                ir.components.retain(|component| in_chunk(&(*index, component.name.clone())).is_none());
                (*index, ir)
            })
            .collect();
        // The name each file knows a page by: its own, or the one it imports it as.
        let mut lazy: HashMap<usize, HashMap<String, (String, String)>> = HashMap::new();
        for (((file, name), _), url) in chunks.iter().zip(&files) {
            let target = (format!("./{}", url.trim_start_matches("./")), codegen::js_name(name));
            lazy.entry(*file).or_default().insert(name.clone(), target.clone());
            for (index, _) in &main {
                for import in &self.modules[*index].imported {
                    let (_, dep) = self.modules[*index].deps.iter().find(|(spec, _)| *spec == import.module).expect("resolved");
                    if dep == file && import.name == *name {
                        lazy.entry(*index).or_default().insert(import.local.clone(), target.clone());
                    }
                }
            }
        }
        let main_ships = |index: usize, name: &str| {
            main.iter().any(|(at, ir)| {
                *at == index
                    && (ir.definitions.iter().any(|d| d.name() == name) || ir.components.iter().any(|c| c.name == name))
            })
        };
        let pages: Vec<bundle::Page> = chunks
            .iter()
            .zip(&files)
            .enumerate()
            .map(|(at, (((page_file, page_name), _), file))| {
                let modules = shipped
                    .iter()
                    .filter_map(|(index, ir)| {
                        let mut ir = ir.clone();
                        ir.definitions.clear();
                        ir.components.retain(|component| in_chunk(&(*index, component.name.clone())) == Some(at));
                        if ir.components.is_empty() {
                            return None;
                        }
                        let module = &self.modules[*index];
                        let mut imports: Vec<(String, String, String)> = Vec::new();
                        for import in &module.imported {
                            let (_, dep) = module.deps.iter().find(|(spec, _)| *spec == import.module).expect("resolved");
                            let names = (codegen::js_name(&import.name), codegen::js_name(&import.local));
                            if in_chunk(&(*dep, import.name.clone())) == Some(at) {
                                imports.push((format!("page:{}", module_id(&self.modules[*dep])), names.0, names.1));
                            } else if main_ships(*dep, &import.name) {
                                imports.push((module_id(&self.modules[*dep]), names.0, names.1));
                            }
                        }
                        // The file's own names that the main bundle holds.
                        if let Some((_, own)) = main.iter().find(|(other, _)| other == index) {
                            let names = own.definitions.iter().map(|d| d.name()).chain(own.components.iter().map(|c| c.name.as_str()));
                            for name in names {
                                imports.push((module_id(module), codegen::js_name(name), codegen::js_name(name)));
                            }
                        }
                        Some(bundle::Module {
                            id: module_id(module),
                            scripts: Vec::new(),
                            code: sourcemap::tag_file(&codegen::emit_bundled(&ir), *index),
                            exports: ir.components.iter().map(|component| codegen::js_name(&component.name)).collect(),
                            imports,
                        })
                    })
                    .collect();
                bundle::Page {
                    file: file.clone(),
                    modules,
                    export: (module_id(&self.modules[*page_file]), codegen::js_name(page_name)),
                }
            })
            .collect();
        let (main_code, page_codes) =
            bundle::release_split(crate::RUNTIME_JS, &self.bundle_modules(&main, &lazy), &pages, main_file);
        Some((main_code, files.into_iter().zip(page_codes).collect()))
    }

    /// The components reached from `starts`, following component calls
    /// across files, and the pages the `Router`s on the way show, in the
    /// order found. With `routes`, a `Router`'s pages are followed too.
    fn reach(&self, starts: Vec<Key>, routes: bool) -> (HashSet<Key>, Vec<Key>) {
        let mut reached = HashSet::new();
        let mut pages = Vec::new();
        let mut pending = starts;
        while let Some((index, name)) = pending.pop() {
            if !reached.insert((index, name.clone())) {
                continue;
            }
            let module = &self.modules[index];
            let Some(component) = module.analysis.ir.components.iter().find(|c| c.name == name) else {
                continue;
            };
            let (mut direct, mut routed) = (Vec::new(), Vec::new());
            calls_apart(&component.root, &mut direct, &mut routed);
            let resolve = |local: &str| -> Option<(usize, String)> {
                if module.analysis.ir.components.iter().any(|c| c.name == local) {
                    return Some((index, local.to_string()));
                }
                let import = module.imported.iter().find(|i| i.local == local)?;
                let (_, dep) = module.deps.iter().find(|(spec, _)| *spec == import.module).expect("resolved");
                Some((*dep, import.name.clone()))
            };
            pending.extend(direct.iter().filter_map(|local| resolve(local)));
            for page in routed.iter().filter_map(|local| resolve(local)) {
                if routes {
                    pending.push(page);
                } else if !pages.contains(&page) {
                    pages.push(page);
                }
            }
        }
        (reached, pages)
    }

    /// The release bundle with its source map markers, each naming its file
    /// by its place in `modules`.
    fn release_marked(&self) -> String {
        let shipped = self.shipped();
        bundle::release(crate::RUNTIME_JS, &self.bundle_modules(&shipped, &HashMap::new()))
    }

    /// What a release ships: each file with something to ship, by its place
    /// in `modules`, holding the components the entry file's components
    /// use and the definitions that what ships uses.
    fn shipped(&self) -> Vec<(usize, ModuleIR)> {
        let used = self.used_components();
        let is_used = |index: usize, name: &str| used.contains(&(index, name.to_string()));
        let defines = |index: usize, name: &str| {
            self.modules[index].analysis.ir.definitions.iter().any(|d| d.name() == name)
        };
        // Files whose helpers and constants a shipped file imports.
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
        let mut shipped: Vec<(usize, ModuleIR)> = (0..self.modules.len())
            .filter(|index| needed.contains(index))
            .map(|index| {
                let mut ir = self.modules[index].analysis.ir.clone();
                ir.components.retain(|component| is_used(index, &component.name));
                (index, ir)
            })
            .collect();
        let entry = shipped.len() - 1;
        if class_names_always_empty(&shipped.iter().map(|(_, ir)| ir).collect::<Vec<_>>(), entry) {
            for (_, ir) in &mut shipped {
                drop_class_merging(ir);
            }
        }
        self.drop_unused_definitions(&mut shipped);
        shipped
    }

    /// The bundler's modules for `shipped`. `lazy`: by file, the pages its
    /// `Router`s load from a file of their own (see `codegen::emit_bundled_split`).
    fn bundle_modules(
        &self,
        shipped: &[(usize, ModuleIR)],
        lazy: &HashMap<usize, HashMap<String, (String, String)>>,
    ) -> Vec<bundle::Module> {
        let id = |module: &Module| module_id(module);
        // Whether the file at `index` ships `name`, a component or a definition.
        let ships = |index: usize, name: &str| {
            shipped.iter().any(|(at, ir)| {
                *at == index
                    && (ir.definitions.iter().any(|d| d.name() == name)
                        || ir.components.iter().any(|c| c.name == name))
            })
        };
        shipped
            .iter()
            .map(|(index, ir)| {
                let module = &self.modules[*index];
                // `@js` functions: imported at the bundle's top, from where
                // the bundle is (the output folder) to the copied file.
                let scripts = ir
                    .definitions
                    .iter()
                    .filter_map(|definition| match definition {
                        crate::ir::Definition::Js { name, module: from, export, .. } => {
                            let from = if scripts::is_local(from) {
                                let here = module.out.parent().unwrap_or(Path::new(""));
                                let out = scripts::normalize(&here.join(from)).expect("checked when loaded");
                                relative(Path::new(""), &out)
                            } else {
                                from.clone()
                            };
                            Some((from, export.clone(), codegen::js_name(name)))
                        }
                        _ => None,
                    })
                    .collect();
                let code = match lazy.get(index) {
                    Some(pages) => codegen::emit_bundled_split(ir, pages),
                    None => codegen::emit_bundled(ir),
                };
                bundle::Module {
                    id: id(module),
                    scripts,
                    code: sourcemap::tag_file(&code, *index),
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
                        .filter_map(|import| {
                            let (_, dep) =
                                module.deps.iter().find(|(spec, _)| *spec == import.module).expect("resolved");
                            ships(*dep, &import.name).then(|| {
                                (
                                    id(&self.modules[*dep]),
                                    codegen::js_name(&import.name),
                                    codegen::js_name(&import.local),
                                )
                            })
                        })
                        .collect(),
                }
            })
            .collect()
    }

    /// Leave out the helpers and constants that nothing shipped uses, so a
    /// library's helpers ship only with the components that call them. The
    /// entry file keeps all of its own: the bundle exports them.
    ///
    /// What ships starts as the kept components and the entry's definitions;
    /// a definition, here or in a file imported from, is kept once a name in
    /// what ships refers to it, until nothing more is reached. Names are read
    /// from the generated code, not comments or strings, so a word that only
    /// looks like a helper keeps nothing; a local variable with a helper's
    /// name can only keep too much.
    fn drop_unused_definitions(&self, shipped: &mut Vec<(usize, ModuleIR)>) {
        use std::collections::BTreeSet;
        let entry = shipped.len() - 1;
        let mut keep: Vec<BTreeSet<String>> = shipped
            .iter()
            .enumerate()
            .map(|(at, (_, ir))| {
                if at == entry {
                    ir.definitions.iter().map(|d| d.name().to_string()).collect()
                } else {
                    BTreeSet::new()
                }
            })
            .collect();
        loop {
            let mut reached: Vec<(usize, String)> = Vec::new();
            for (at, (index, ir)) in shipped.iter().enumerate() {
                let mut ships = ir.clone();
                ships.definitions.retain(|d| keep[at].contains(d.name()));
                let code = codegen::emit_bundled(&ships);
                let words = crate::minify::identifiers(&code);
                for definition in &ir.definitions {
                    if words.contains(codegen::js_name(definition.name()).as_str()) {
                        reached.push((at, definition.name().to_string()));
                    }
                }
                let module = &self.modules[*index];
                for import in &module.imported {
                    if !words.contains(codegen::js_name(&import.local).as_str()) {
                        continue;
                    }
                    let (_, dep) = module.deps.iter().find(|(spec, _)| *spec == import.module).expect("resolved");
                    if let Some(from) = shipped.iter().position(|(other, _)| other == dep) {
                        reached.push((from, import.name.clone()));
                    }
                }
            }
            let mut grew = false;
            for (at, name) in reached {
                let defined = shipped[at].1.definitions.iter().any(|d| d.name() == name);
                if defined && keep[at].insert(name) {
                    grew = true;
                }
            }
            if !grew {
                break;
            }
        }
        for (at, (_, ir)) in shipped.iter_mut().enumerate() {
            ir.definitions.retain(|d| keep[at].contains(d.name()));
        }
        // A file left with nothing to ship isn't written at all.
        let mut at = 0;
        shipped.retain(|(_, ir)| {
            at += 1;
            at == entry + 1 || !ir.definitions.is_empty() || !ir.components.is_empty()
        });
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

/// A component, by the place of its file in `modules` and its name.
type Key = (usize, String);

/// A module's name in a release bundle: its output path without `.js`.
fn module_id(module: &Module) -> String {
    module.out.with_extension("").to_string_lossy().replace('\\', "/")
}

/// Whether a view holds a `Router`, anywhere inside it.
fn has_router(node: &Node) -> bool {
    match node {
        Node::Router { .. } => true,
        Node::Element { children, .. } => children.iter().any(has_router),
        Node::Show { then, otherwise, .. } => then.iter().chain(otherwise.iter()).any(|branch| has_router(branch)),
        Node::Each { row, .. } => has_router(row),
        Node::Component { args, .. } => args.iter().any(|(_, arg)| arg.nodes().into_iter().any(has_router)),
        Node::Pick { fallback, .. } => fallback.iter().any(|node| has_router(node)),
        Node::Text(_) | Node::Slot(_) => false,
    }
}

/// The components a view calls, as `calls` finds them, with the pages its
/// `Router`s show apart: a page loads from its own file in a release split
/// by page. A `Router`'s not-found and error pages count as calls.
fn calls_apart(node: &Node, direct: &mut Vec<String>, routed: &mut Vec<String>) {
    match node {
        Node::Element { children, .. } => children.iter().for_each(|child| calls_apart(child, direct, routed)),
        Node::Show { then, otherwise, .. } => {
            then.iter().chain(otherwise.iter()).for_each(|branch| calls_apart(branch, direct, routed));
        }
        Node::Each { row, .. } => calls_apart(row, direct, routed),
        Node::Component { name, args, .. } => {
            direct.push(name.clone());
            for (_, arg) in args {
                arg.nodes().into_iter().for_each(|child| calls_apart(child, direct, routed));
            }
        }
        Node::Pick { fallback, .. } => fallback.iter().for_each(|node| calls_apart(node, direct, routed)),
        Node::Router { routes, not_found, error, .. } => {
            routed.extend(routes.iter().map(|route| route.page.clone()));
            direct.extend(not_found.iter().cloned());
            direct.extend(error.iter().map(|(name, _)| name.clone()));
        }
        Node::Text(_) | Node::Slot(_) => {}
    }
}

/// The patterns of `Router` routes in `node` without a `<param>`, as
/// `/about`, added to `found` once each.
fn static_routes(node: &Node, found: &mut Vec<String>) {
    match node {
        Node::Router { routes, .. } => {
            for route in routes.iter().filter(|route| route.params().next().is_none()) {
                let parts: Vec<&str> = route
                    .segments
                    .iter()
                    .filter_map(|segment| match segment {
                        crate::ir::Segment::Fixed(part) => Some(part.as_str()),
                        crate::ir::Segment::Param(_) => None,
                    })
                    .collect();
                let path = format!("/{}", parts.join("/"));
                if !found.contains(&path) {
                    found.push(path);
                }
            }
        }
        Node::Element { children, .. } => children.iter().for_each(|child| static_routes(child, found)),
        Node::Show { then, otherwise, .. } => {
            then.iter().chain(otherwise.iter()).for_each(|branch| static_routes(branch, found));
        }
        Node::Each { row, .. } => static_routes(row, found),
        Node::Component { args, .. } => {
            args.iter().flat_map(|(_, arg)| arg.nodes()).for_each(|node| static_routes(node, found));
        }
        Node::Pick { fallback, .. } => fallback.iter().for_each(|node| static_routes(node, found)),
        Node::Text(_) | Node::Slot(_) => {}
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
                arg.nodes().into_iter().for_each(|child| calls(child, found));
            }
        }
        Node::Pick { fallback, .. } => fallback.iter().for_each(|node| calls(node, found)),
        Node::Router { routes, not_found, error, .. } => {
            found.extend(routes.iter().map(|route| route.page.clone()));
            found.extend(not_found.iter().cloned());
            found.extend(error.iter().map(|(name, _)| name.clone()));
        }
        Node::Text(_) | Node::Slot(_) => {}
    }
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
