//! The JavaScript files `@js` functions name.
//!
//! `@js("./chart.js")` names a file beside the Python file. It is copied
//! into the output at the same place relative to the compiled module, so
//! the module's `import ... from "./chart.js"` finds it, and so are the
//! files of the app it imports in turn (`import { x } from "./util.js"`).
//! A URL is imported as it is, by the browser.

use std::path::{Component, Path, PathBuf};

use crate::check::Problem;
use crate::error::{CompileError, ErrorKind};
use crate::ir::Definition;

use super::Module;

/// One JavaScript file of the app, to copy into the output.
pub struct Script {
    /// Where it is read from.
    pub source: PathBuf,
    /// Where it goes, relative to the output folder.
    pub out: PathBuf,
    pub contents: String,
}

/// Whether a `@js` module is a file of the app rather than a URL.
pub fn is_local(module: &str) -> bool {
    module.starts_with("./") || module.starts_with("../")
}

/// Every JavaScript file the modules' `@js` functions name, and the files of
/// the app those import, each once.
pub(super) fn collect(modules: &[Module]) -> Result<Vec<Script>, Box<Problem>> {
    let mut scripts: Vec<Script> = Vec::new();
    for module in modules.iter().filter(|module| !module.library) {
        for definition in &module.analysis.ir.definitions {
            let Definition::Js { module: name, at, .. } = definition else { continue };
            if !is_local(name) {
                continue;
            }
            let fail = |problem: String| {
                let error = CompileError::new(ErrorKind::JsFile { module: name.clone(), problem }, (*at).into());
                Box::new(Problem::error(&error, &module.source, &module.path.display().to_string()))
            };
            let here = module.path.parent().unwrap_or(Path::new(""));
            let out_here = module.out.parent().unwrap_or(Path::new(""));
            add(&here.join(name), &out_here.join(name), &mut scripts, &fail, None)?;
        }
    }
    Ok(scripts)
}

/// Add the file at `source`, going to `out`, and the app's files it imports.
fn add(
    source: &Path,
    out: &Path,
    scripts: &mut Vec<Script>,
    fail: &dyn Fn(String) -> Box<Problem>,
    imported_by: Option<&Path>,
) -> Result<(), Box<Problem>> {
    let Some(out) = normalize(out) else {
        return Err(fail(match imported_by {
            None => "is outside the app's folder: put it in the folder of the file you compile, or below".into(),
            Some(by) => format!("imports a file outside the app's folder, from {}", by.display()),
        }));
    };
    if scripts.iter().any(|script| script.out == out) {
        return Ok(());
    }
    let contents = std::fs::read_to_string(source).map_err(|err| {
        let why = if err.kind() == std::io::ErrorKind::NotFound { "does not exist".to_string() } else { err.to_string() };
        fail(match imported_by {
            None => format!("cannot be read: {} {why}", source.display()),
            Some(by) => format!("imports {}, which {why} (imported from {})", source.display(), by.display()),
        })
    })?;
    let imports = local_imports(&contents);
    scripts.push(Script { source: source.to_path_buf(), out: out.clone(), contents });
    let here = source.parent().unwrap_or(Path::new(""));
    let out_here = out.parent().unwrap_or(Path::new(""));
    for spec in imports {
        add(&here.join(&spec), &out_here.join(&spec), scripts, fail, Some(source))?;
    }
    Ok(())
}

/// The app's own files a JavaScript file imports: the `./` and `../`
/// strings after `from` or `import`, as in `import { x } from "./util.js"`,
/// `export * from "../lib.js"`, `import "./setup.js"` and `import("./x.js")`.
pub fn local_imports(code: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes = code.as_bytes();
    for keyword in ["from", "import"] {
        let mut start = 0;
        while let Some(at) = code[start..].find(keyword) {
            let begin = start + at;
            start = begin + keyword.len();
            // A whole word: not `imports` or `fromage`.
            let before = begin.checked_sub(1).map(|i| bytes[i]);
            if before.is_some_and(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'$' || b == b'.') {
                continue;
            }
            let rest = code[start..].trim_start();
            let rest = rest.strip_prefix('(').map_or(rest, str::trim_start);
            let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else { continue };
            let Some(end) = rest[1..].find(quote) else { continue };
            let spec = &rest[1..1 + end];
            if is_local(spec) && !found.iter().any(|known| known == spec) {
                found.push(spec.to_string());
            }
        }
    }
    found
}

/// `a/./b/../c.js` as `a/c.js`; `None` if it climbs above where it starts.
pub fn normalize(path: &Path) -> Option<PathBuf> {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                if !out.pop() {
                    return None;
                }
            }
            Component::Normal(name) => out.push(name),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_apps_own_imports() {
        let code = r#"
import Chart from "https://cdn.jsdelivr.net/npm/chart.js@4.4.1/+esm";
import { scale } from "./scale.js";
export * from '../shared/colors.js';
import "./setup.js";
const later = await import( "./later.js" );
// reimports and imported_from are not imports
const reimports = 1;
"#;
        assert_eq!(local_imports(code), ["./scale.js", "../shared/colors.js", "./setup.js", "./later.js"]);
    }

    #[test]
    fn normalizes_within_the_folder() {
        assert_eq!(normalize(Path::new("parts/./x/../chart.js")), Some(PathBuf::from("parts/chart.js")));
        assert_eq!(normalize(Path::new("../chart.js")), None);
        assert_eq!(normalize(Path::new("parts/../../chart.js")), None);
    }
}
