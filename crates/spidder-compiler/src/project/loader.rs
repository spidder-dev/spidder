//! Loading a project: read the entry file, follow its imports to other
//! files and to spidder.ui, and analyse each file once.

use super::*;

pub(super) struct Loader<'a> {
    pub(super) root: PathBuf,
    /// Where `from x import Y` looks for `x.py`, first to last: the root,
    /// and for a test, the test's own folder first, as pytest does.
    pub(super) search: Vec<PathBuf>,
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
        Loader {
            search: vec![root.clone()],
            root,
            modules: Vec::new(),
            by_path: HashMap::new(),
            stack: Vec::new(),
            library: library.clone(),
            read: Vec::new(),
            problems: Vec::new(),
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
                    let suggestion = crate::error::closest(&name.name, found.iter().copied());
                    return Err(report(
                        CompileError::new(
                            ErrorKind::NoSuchComponent {
                                module: line.module.clone(),
                                name: name.name.clone(),
                                found: found.join(", "),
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
        let file_name = format!("{}.py", name.replace('.', "/"));
        if level == 0 {
            return self.search.iter().map(|base| base.join(&file_name)).find(|file| self.exists(file));
        }
        let mut base = importer.parent().map(Path::to_path_buf).unwrap_or_default();
        for _ in 1..level {
            base = base.parent().map(Path::to_path_buf).unwrap_or_default();
        }
        let file = base.join(file_name);
        self.exists(&file).then_some(file)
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
