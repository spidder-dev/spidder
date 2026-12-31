//! Loading a project: read the entry file, follow its imports to other
//! files and to spidder.ui, and analyse each file once.

use super::*;

pub(super) struct Loader<'a> {
    pub(super) root: PathBuf,
    /// Where `from x import Y` looks for `x.py`, first to last: the root,
    /// then the app's `paths`, and for a test, the test's own folder
    /// first, as pytest does.
    pub(super) search: Vec<PathBuf>,
    /// The folders outside the root that `[tool.spidder] paths` names,
    /// canonical, each with the folder its JavaScript goes to.
    pub(super) paths: Vec<(PathBuf, PathBuf)>,
    pub(super) modules: Vec<Module>,
    /// Canonical path to module index, so a shared file loads once.
    pub(super) by_path: HashMap<PathBuf, usize>,
    /// Files being loaded, outermost first, to report circular imports.
    pub(super) stack: Vec<(PathBuf, PathBuf)>,
    /// What `spidder.ui` and `spidder_ui` compile from.
    pub(super) library: Library,
    /// Every project file read, as shown, whether or not it compiled.
    pub(super) read: Vec<PathBuf>,
    /// Errors in component and helper bodies. A file with them is still
    /// loaded, with every signature, so the files importing it are checked.
    pub(super) problems: Vec<Problem>,
    /// Files open in an editor, read instead of what is saved.
    unsaved: &'a Unsaved,
}

impl<'a> Loader<'a> {
    pub(super) fn new(root: PathBuf, library: &Library, unsaved: &'a Unsaved) -> Loader<'a> {
        let (paths, problems) = configured_paths(&root);
        let search = std::iter::once(root.clone()).chain(paths.iter().map(|(path, _)| path.clone())).collect();
        Loader {
            search,
            paths,
            root,
            modules: Vec::new(),
            by_path: HashMap::new(),
            stack: Vec::new(),
            library: library.clone(),
            read: Vec::new(),
            problems,
            unsaved,
        }
    }

    /// `path` with links and `..` resolved. A file open in an editor but
    /// not saved yet has no path on disk, so its folder is resolved instead.
    fn canonical(&self, path: &Path) -> std::io::Result<PathBuf> {
        std::fs::canonicalize(path).or_else(|err| match unsaved_key(path) {
            Some(key) if self.unsaved.files.contains_key(&key) => Ok(key),
            _ => Err(err),
        })
    }

    /// Whether `file` is saved, or open in an editor.
    fn exists(&self, file: &Path) -> bool {
        file.is_file() || (!self.unsaved.files.is_empty() && self.canonical(file).is_ok())
    }

    /// Look for `from x import Y` beside `test` first, then in the root,
    /// as pytest does for a test file.
    pub(super) fn search_beside(&mut self, test: &Path) {
        let folder = test.parent().map(Path::to_path_buf).unwrap_or_default();
        if folder != self.root {
            self.search.insert(0, folder);
        }
    }

    /// Load `path` and what it imports. An `Err` is an error that stops
    /// it, and the files loaded before it stay in `modules`; an error in a
    /// component or helper body goes in `problems` and the load goes on.
    pub(super) fn load(&mut self, path: &Path) -> Result<usize, Vec<Problem>> {
        let display = path.display().to_string();
        let unreadable = |err: std::io::Error| {
            vec![Problem::general("unreadable-file", Some(&display), format!("error: cannot read {display}: {err}"))]
        };
        let canonical = self.canonical(path).map_err(unreadable)?;
        if let Some(index) = self.by_path.get(&canonical) {
            return Ok(*index);
        }
        if let Some(start) = self.stack.iter().position(|(seen, _)| *seen == canonical) {
            let mut chain: Vec<String> =
                self.stack[start..].iter().map(|(_, shown)| shown.display().to_string()).collect();
            chain.push(display.clone());
            // Reported in the file whose import closes the circle.
            let importer = self.stack.last().map(|(_, shown)| shown.display().to_string());
            return Err(vec![Problem::general(
                "circular-import",
                importer.as_deref(),
                format!(
                    "error: circular import: {}. Components can use each other within one file, \
                     but two files cannot import from each other",
                    chain.join(" → ")
                ),
            )]);
        }

        let source = match self.unsaved.files.get(&canonical) {
            Some(text) => text.clone(),
            None => std::fs::read_to_string(path).map_err(unreadable)?,
        };
        self.read.push(path.to_path_buf());
        let report = |err: CompileError| vec![Problem::error(&err, &source, &display)];
        let lines = analyse::import_lines(&source).map_err(report)?;

        self.stack.push((canonical.clone(), path.to_path_buf()));
        let mut imported = Vec::new();
        let mut deps: Vec<(String, usize)> = Vec::new();
        for line in &lines {
            // spidder's own names, and Python's: nothing to load.
            if line.module == "spidder" || line.module == "spidder.testing" || analyse::is_library_module(&line.module) {
                continue;
            }
            let loaded = if crate::library::MODULES.contains(&line.module.as_str()) {
                Some(self.load_library())
            } else {
                self.resolve(&line.module, path).map(|file| self.load(&file))
            };
            // `from . import stat`: a module, beside this file.
            if loaded.is_none()
                && line.module.chars().all(|c| c == '.')
                && let Some(name) =
                    line.names.iter().find(|name| self.resolve(&format!("{}{}", line.module, name.name), path).is_some())
            {
                self.stack.pop();
                let problem = format!(
                    "`{}` is a module, and spidder imports names, not whole modules: import what \
                     it defines by name, `from {}{} import ...`",
                    name.name, line.module, name.name
                );
                return Err(report(CompileError::new(ErrorKind::ModuleImport { problem }, name.at.into())));
            }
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
                // A name the file imports itself, as a package's
                // `__init__.py` does, is imported from where it is defined.
                if let Some(again) = dep.imported.iter().find(|import| import.local == name.name) {
                    let (_, target) = dep.deps.iter().find(|(spec, _)| *spec == again.module).expect("resolved");
                    let target = *target;
                    // Keyed by where its JavaScript goes, which no module
                    // name written in Python can be.
                    let key = self.modules[target].out.to_string_lossy().replace('\\', "/");
                    if !deps.iter().any(|(dep, _)| *dep == key) {
                        deps.push((key.clone(), target));
                    }
                    imported.push(Imported {
                        module: key,
                        name: again.name.clone(),
                        local: name.local.clone(),
                        signature: again.signature.clone(),
                    });
                    continue;
                }
                let Some(signature) =
                    dep.analysis.signatures.iter().find(|signature| signature.name() == name.name)
                else {
                    // `from widgets import stat`, naming a module of a package.
                    let submodule = format!("{}{}{}", line.module, if line.module.ends_with('.') { "" } else { "." }, name.name);
                    if let Some(file) = self.resolve(&submodule, path) {
                        let defined = self.load(&file).ok().and_then(|index| {
                            self.modules[index].analysis.signatures.first().map(|signature| signature.name().to_string())
                        });
                        self.stack.pop();
                        let problem = format!(
                            "`{}` is a module of `{}`, and spidder imports names, not whole modules: \
                             import what it defines by name, `from {submodule} import {}`",
                            name.name,
                            line.module,
                            defined.as_deref().unwrap_or("...")
                        );
                        return Err(report(CompileError::new(ErrorKind::ModuleImport { problem }, name.at.into())));
                    }
                    let dep = &self.modules[index];
                    self.stack.pop();
                    let found: Vec<&str> = dep
                        .analysis
                        .signatures
                        .iter()
                        .map(|signature| signature.name())
                        .chain(dep.imported.iter().map(|import| import.local.as_str()))
                        // A private name is only for who asks for one.
                        .filter(|found| name.name.starts_with('_') || !found.starts_with('_'))
                        .collect();
                    let suggestion = crate::error::closest(&name.name, found.iter().copied());
                    return Err(report(
                        CompileError::new(
                            ErrorKind::NoSuchComponent {
                                module: line.module.clone(),
                                name: name.name.clone(),
                                found: if suggestion.is_some() {
                                    String::new()
                                } else if found.is_empty() && !dep.analysis.signatures.is_empty() {
                                    " (it defines only private names)".to_string()
                                } else if found.is_empty() {
                                    " (it defines nothing)".to_string()
                                } else {
                                    format!(" (it defines: {})", crate::error::a_few(&found))
                                },
                            },
                            name.at.into(),
                        )
                        .suggest(suggestion),
                    ));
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
        // `import widgets`: the whole module, which a file of the project
        // cannot be imported as.
        for (module, at) in analyse::whole_module_imports(&source).map_err(report)? {
            if self.resolve(&module, path).is_some() {
                let problem = format!(
                    "`import {module}` imports the whole module, and spidder imports names, not whole \
                     modules: import what this file uses by name, `from {module} import ...`"
                );
                return Err(report(CompileError::new(ErrorKind::ModuleImport { problem }, at.into())));
            }
        }

        // A test file's `def test_...()` functions are tests.
        let tests = path.file_name().is_some_and(|name| analyse::is_test_file(&name.to_string_lossy()));
        let analysed = if tests {
            analyse::analyse_test_module_partly(&source, &imported)
        } else {
            analyse::analyse_module_partly(&source, &imported)
        };
        let (analysis, errors) = analysed.map_err(report)?;
        self.problems.extend(errors.iter().map(|err| Problem::error(err, &source, &display)));
        let out = self.output_path(path).map_err(|report| vec![Problem::general("outside-project", Some(&display), report)])?;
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
    pub(super) fn load_library(&mut self) -> Result<usize, Vec<Problem>> {
        let key = PathBuf::from("<spidder>/spidder/ui.py");
        if let Some(index) = self.by_path.get(&key) {
            return Ok(*index);
        }
        let Library { source, shown, .. } = &self.library;
        // An error here is a bug in the components, but report it like any other.
        let analysis = analyse::analyse_module_all(source, &[])
            .map_err(|errors| errors.iter().map(|err| Problem::error(err, source, shown)).collect::<Vec<_>>())?;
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
    pub(super) fn resolve(&self, module: &str, importer: &Path) -> Option<PathBuf> {
        let level = module.chars().take_while(|c| *c == '.').count();
        let name = &module[level..];
        if name.is_empty() {
            // `from . import ui` names modules, not components.
            return None;
        }
        // A package's `__init__.py` comes before a file of the same name, as
        // in Python.
        let folder = name.replace('.', "/");
        let files = [format!("{folder}/__init__.py"), format!("{folder}.py")];
        let find = |base: &Path| files.iter().map(|file| base.join(file)).find(|file| self.exists(file));
        if level == 0 {
            return self.search.iter().find_map(|base| find(base));
        }
        let mut base = importer.parent().map(Path::to_path_buf).unwrap_or_default();
        for _ in 1..level {
            base = base.parent().map(Path::to_path_buf).unwrap_or_default();
        }
        find(&base)
    }

    /// Where a file's JavaScript goes, mirroring its place under the root.
    pub(super) fn output_path(&self, path: &Path) -> Result<PathBuf, String> {
        let root = std::fs::canonicalize(if self.root.as_os_str().is_empty() {
            Path::new(".")
        } else {
            &self.root
        })
        .map_err(|err| format!("error: cannot read {}: {err}", self.root.display()))?;
        let file = self
            .canonical(path)
            .map_err(|err| format!("error: cannot read {}: {err}", path.display()))?;
        if let Ok(inside) = file.strip_prefix(&root) {
            return Ok(inside.with_extension("js"));
        }
        // A folder `paths` names: its files go under their own folder.
        let shared = self.paths.iter().find_map(|(path, out)| Some(out.join(file.strip_prefix(path).ok()?)));
        shared.map(|out| out.with_extension("js")).ok_or_else(|| {
            format!(
                "error: {} is outside {}, the entry file's folder. To import from \
                 another folder, name it in pyproject.toml: [tool.spidder] paths = [\"../shared\"]",
                path.display(),
                root.display()
            )
        })
    }
}

/// Where the JavaScript of files outside the root goes, under the output
/// folder: `_paths/<folder name>/`.
pub(super) const PATHS_OUT: &str = "_paths";

/// The folders `[tool.spidder] paths` names in the app's `pyproject.toml`,
/// the nearest above `root` with a `[tool.spidder]` section, as `app_of`
/// finds it: each canonical, with where its JavaScript goes. A path that is
/// not a folder is a problem.
fn configured_paths(root: &Path) -> (Vec<(PathBuf, PathBuf)>, Vec<Problem>) {
    let root = if root.as_os_str().is_empty() { Path::new(".") } else { root };
    let Ok(root) = std::fs::canonicalize(root) else { return Default::default() };
    let mut above = root.ancestors().map(|folder| folder.join("pyproject.toml"));
    let Some(pyproject) = above.find(|pyproject| crate::cli::has_settings(pyproject)) else { return Default::default() };
    let folder = pyproject.parent().unwrap_or(Path::new("/"));
    let shown = pyproject.display().to_string();
    let mut paths: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut problems = Vec::new();
    for path in crate::cli::setting_list_in(&pyproject, "paths").unwrap_or_default() {
        let Some(canonical) = std::fs::canonicalize(folder.join(&path)).ok().filter(|found| found.is_dir()) else {
            problems.push(Problem::general(
                "unknown-path",
                Some(&shown),
                format!("error: [tool.spidder] paths names {path:?}, which is not a folder beside {shown}"),
            ));
            continue;
        };
        if paths.iter().any(|(seen, _)| *seen == canonical) {
            continue;
        }
        // Named after the folder, and numbered if another has its name.
        let name = canonical.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_else(|| "root".into());
        let taken = |name: &str| paths.iter().any(|(_, out)| out.file_name().is_some_and(|out| out == name));
        let name = (1..).map(|n| if n == 1 { name.clone() } else { format!("{name}-{n}") }).find(|name| !taken(name));
        paths.push((canonical, Path::new(PATHS_OUT).join(name.expect("some name is free"))));
    }
    (paths, problems)
}

/// The `file://` URL of `path`, for a source map naming a file outside the
/// folder the app is served from.
pub(super) fn file_url(path: &Path) -> Option<String> {
    let path = std::fs::canonicalize(path).ok()?;
    let path = path.to_string_lossy().replace('\\', "/");
    let path = path.strip_prefix(r"//?/").unwrap_or(&path);
    let mut url = String::from(if path.starts_with('/') { "file://" } else { "file:///" });
    for byte in path.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' | b':' => url.push(byte as char),
            _ => url.push_str(&format!("%{byte:02X}")),
        }
    }
    Some(url)
}

/// The import path from a module in folder `from` to the file `to`, both
/// relative to the output folder: always starting with `./` or `../`.
pub(super) fn relative(from: &Path, to: &Path) -> String {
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
