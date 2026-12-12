//! Where `spidder.ui`, the component library, comes from.
//!
//! The components are the `spidder-ui` package on PyPI, developed at
//! github.com/spidder-dev/components. `pip install spidder` installs it too,
//! and `pip install -U spidder-ui` updates the components without a new
//! compiler. Its wheel holds the whole library as one module,
//! `spidder_ui/__init__.py`, which apps import as `spidder.ui` or `spidder_ui`.
//!
//! The compiler looks for that package in the Python environment it was
//! installed into: pip puts the `spidder` program in that environment's
//! `bin/` (`Scripts\` on Windows) and its packages in `site-packages/`
//! beside it. With no such package, as when the compiler runs from a cargo
//! build, it uses the copy built into it, `library/spidder_ui.py`, which
//! `tools/sync-components.sh` takes from that repository.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

/// The copy built into the compiler.
const BUILT_IN: &str = include_str!("../library/spidder_ui.py");

/// The names an app can import the components under.
pub const MODULES: [&str; 2] = ["spidder.ui", "spidder_ui"];

/// The component library a project compiles against.
#[derive(Clone, Debug)]
pub struct Library {
    pub source: Cow<'static, str>,
    /// The file named in errors: the installed `__init__.py`, or
    /// `spidder/ui.py` for the built-in copy.
    pub shown: String,
    /// The installed package's version; `None` for the built-in copy.
    pub version: Option<String>,
}

impl Library {
    /// The copy built into the compiler.
    pub fn built_in() -> Library {
        Library { source: Cow::Borrowed(BUILT_IN), shown: "spidder/ui.py".into(), version: None }
    }

    /// The `spidder-ui` package installed beside this compiler, else the
    /// built-in copy.
    pub fn find() -> Library {
        std::env::current_exe()
            .ok()
            .and_then(|exe| installed_beside(&exe))
            .unwrap_or_else(Library::built_in)
    }

    /// One line on where the components come from, for `spidder --version`.
    pub fn describe(&self) -> String {
        match &self.version {
            Some(version) => format!("spidder-ui {version}"),
            None => {
                let commit = BUILT_IN
                    .lines()
                    .next()
                    .and_then(|line| line.rsplit_once('(')?.1.split_once(')').map(|(commit, _)| commit.to_string()));
                match commit {
                    Some(commit) => format!("spidder-ui not installed: built-in copy of spidder-dev/components {commit}"),
                    None => "spidder-ui not installed: built-in copy".into(),
                }
            }
        }
    }
}

/// The package installed in the environment the program `exe` is in. The
/// program may be a link (pipx and `uv tool` link it into `~/.local/bin`),
/// so the place the link points to is tried too.
fn installed_beside(exe: &Path) -> Option<Library> {
    let mut programs = vec![exe.to_path_buf()];
    if let Ok(real) = std::fs::canonicalize(exe) {
        if real != exe {
            programs.push(real);
        }
    }
    programs.iter().find_map(|program| {
        let prefix = program.parent()?.parent()?;
        site_packages(prefix).into_iter().find_map(|dir| read_installed(&dir))
    })
}

/// The folders a Python environment at `prefix` keeps its packages in, in the
/// layouts pip uses: `lib/python3.X/site-packages` (Linux and macOS, newest
/// Python first), `dist-packages` (Debian), `Lib/site-packages` (Windows),
/// `lib/python/site-packages` (macOS user installs) and `site-packages`
/// (Windows user installs).
fn site_packages(prefix: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for lib in ["lib", "lib64"] {
        let Ok(entries) = std::fs::read_dir(prefix.join(lib)) else { continue };
        let mut pythons: Vec<(Vec<u32>, PathBuf)> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().to_string_lossy().to_string();
                let version = name.strip_prefix("python3")?;
                let key = std::iter::once(3)
                    .chain(version.split('.').filter(|part| !part.is_empty()).map(|part| part.parse().unwrap_or(0)))
                    .collect();
                Some((key, entry.path()))
            })
            .collect();
        pythons.sort_by(|a, b| b.0.cmp(&a.0));
        for (_, python) in pythons {
            dirs.push(python.join("site-packages"));
            dirs.push(python.join("dist-packages"));
        }
    }
    dirs.push(prefix.join("Lib").join("site-packages"));
    dirs.push(prefix.join("lib").join("python").join("site-packages"));
    dirs.push(prefix.join("site-packages"));
    dirs
}

/// The package in one `site-packages` folder, with its version from pip's
/// record of it (`spidder_ui-0.1.0.dist-info`).
fn read_installed(site: &Path) -> Option<Library> {
    let init = site.join("spidder_ui").join("__init__.py");
    let source = std::fs::read_to_string(&init).ok()?;
    let version = std::fs::read_dir(site).ok().and_then(|entries| {
        entries.filter_map(Result::ok).find_map(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            name.strip_prefix("spidder_ui-")?.strip_suffix(".dist-info").map(str::to_string)
        })
    });
    Some(Library {
        source: Cow::Owned(source),
        shown: init.display().to_string(),
        version: Some(version.unwrap_or_else(|| "(version unknown)".into())),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder for one test.
    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("spidder-library-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn install(site: &Path, version: &str, source: &str) {
        std::fs::create_dir_all(site.join("spidder_ui")).unwrap();
        std::fs::write(site.join("spidder_ui").join("__init__.py"), source).unwrap();
        std::fs::create_dir_all(site.join(format!("spidder_ui-{version}.dist-info"))).unwrap();
    }

    #[test]
    fn finds_the_package_in_a_virtual_environment() {
        let env = folder("venv");
        std::fs::create_dir_all(env.join("bin")).unwrap();
        install(&env.join("lib/python3.12/site-packages"), "0.1.0", "# installed\n");
        let found = installed_beside(&env.join("bin").join("spidder")).expect("found");
        assert_eq!(found.version.as_deref(), Some("0.1.0"));
        assert_eq!(found.source, "# installed\n");
        assert!(found.shown.ends_with("__init__.py"), "{}", found.shown);
    }

    #[test]
    fn finds_the_package_in_the_windows_layout() {
        let env = folder("windows");
        install(&env.join("Lib").join("site-packages"), "0.2.0", "# windows\n");
        let found = installed_beside(&env.join("Scripts").join("spidder.exe")).expect("found");
        assert_eq!(found.version.as_deref(), Some("0.2.0"));
    }

    #[test]
    fn prefers_the_newest_python() {
        let env = folder("pythons");
        install(&env.join("lib/python3.9/site-packages"), "0.1.0", "# old\n");
        install(&env.join("lib/python3.12/site-packages"), "0.3.0", "# new\n");
        let found = installed_beside(&env.join("bin").join("spidder")).expect("found");
        assert_eq!(found.source, "# new\n");
    }

    #[test]
    fn nothing_installed_means_none() {
        let env = folder("empty");
        std::fs::create_dir_all(env.join("lib/python3.12/site-packages")).unwrap();
        assert!(installed_beside(&env.join("bin").join("spidder")).is_none());
    }

    #[test]
    fn the_built_in_copy_names_its_commit() {
        let built_in = Library::built_in();
        assert!(built_in.version.is_none());
        assert!(built_in.describe().starts_with("spidder-ui not installed: built-in copy"), "{}", built_in.describe());
    }
}
