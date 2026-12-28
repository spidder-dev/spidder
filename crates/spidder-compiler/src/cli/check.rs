//! `spidder check`: every error and warning, without building.
//!
//! With no file, it checks the app's entry file and every file it imports,
//! as `spidder build` would compile them. Named files are checked the same
//! way, each with what it imports, so a file of helpers can be checked on
//! its own. Nothing is written, and Tailwind is asked only about class
//! names that look wrong, so it is quick enough for a pre-commit hook or an
//! editor.
//!
//! Unlike a build, which stops at the first error, it reports an error in
//! every component and helper function of a file. What comes before them
//! (syntax, imports, signatures, constants) still stops at the first error,
//! since the rest would be checked against something wrong.
//!
//! `--json` prints one JSON object for editors and scripts:
//!
//! ```text
//! {"version":1,"files":["app.py"],"problems":[{"severity":"error",
//!  "file":"app.py","line":3,"column":12,"end_line":3,"end_column":17,
//!  "code":"unknown-name","message":"`count` is not defined ..."}]}
//! ```
//!
//! Lines are 1-based and columns count characters, also 1-based. The exit
//! status is 1 if there is an error, 0 if there are only warnings or none,
//! and 2 for a mistake in the command.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::check::{json_string, Problem, Severity};
use crate::project::{Project, Role};

pub fn command(args: &[String]) -> ExitCode {
    let mut json = false;
    let mut given = Vec::new();
    for arg in args {
        match arg.as_str() {
            "--json" => json = true,
            other if other.starts_with("--") => {
                return super::usage_error(&format!("unknown argument `{other}`"));
            }
            other => given.push(PathBuf::from(other)),
        }
    }
    let files = if given.is_empty() {
        match super::entry_or_default(None) {
            Ok(entry) => vec![entry],
            Err(code) => return code,
        }
    } else {
        if let Some(missing) = given.iter().find(|file| !file.is_file()) {
            eprintln!("error: cannot find {}", missing.display());
            return ExitCode::FAILURE;
        }
        given
    };

    let mut read: Vec<(PathBuf, PathBuf)> = Vec::new();
    let mut problems: Vec<Problem> = Vec::new();
    for file in &files {
        let (root, entry) = project_of(file);
        let role = match &entry {
            Some(entry) if same_file(file, entry) => Role::Entry,
            Some(_) => Role::Part,
            None => Role::Alone,
        };
        let checked = Project::check(file, &root, super::library(), role);
        for path in checked.files {
            let key = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
            if !read.iter().any(|(known, _)| *known == key) {
                read.push((key, path));
            }
        }
        let settings = std::fs::canonicalize(file).map(|file| settings(&file, shown)).unwrap_or_default();
        // A file two of the named files import is reported once.
        for problem in checked.problems.into_iter().chain(settings) {
            if !problems.contains(&problem) {
                problems.push(problem);
            }
        }
    }
    problems.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    let files: Vec<PathBuf> = read.into_iter().map(|(_, shown)| shown).collect();

    if json {
        println!("{}", as_json(&files, &problems));
    } else {
        for problem in &problems {
            println!("{problem}\n");
        }
        println!("{}", summary(files.len(), &problems));
    }
    if problems.iter().any(|problem| problem.severity == Severity::Error) {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// `Checked 3 files: 1 error, 2 warnings.`
fn summary(files: usize, problems: &[Problem]) -> String {
    let count = |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    let errors = problems.iter().filter(|p| p.severity == Severity::Error).count();
    let warnings = problems.len() - errors;
    let found = match (errors, warnings) {
        (0, 0) => "no problems".to_string(),
        (_, 0) => count(errors, "error"),
        (0, _) => count(warnings, "warning"),
        _ => format!("{}, {}", count(errors, "error"), count(warnings, "warning")),
    };
    format!("Checked {}: {found}.", count(files, "file"))
}

fn as_json(files: &[PathBuf], problems: &[Problem]) -> String {
    let files: Vec<String> = files.iter().map(|file| json_string(&file.display().to_string())).collect();
    let problems: Vec<String> = problems.iter().map(Problem::to_json).collect();
    format!(r#"{{"version":1,"files":[{}],"problems":[{}]}}"#, files.join(","), problems.join(","))
}

/// Where `file`'s imports start from, and the app's entry file if `file`
/// belongs to an app. The app is found by the nearest `pyproject.toml`
/// above `file` with a `[tool.spidder]` section: its imports start from
/// the folder of its entry file, so `from components.card import Card`
/// means the same in every file. A file outside any app is checked as
/// `spidder build file.py` would compile it, from its own folder.
fn project_of(file: &Path) -> (PathBuf, Option<PathBuf>) {
    let own_folder = file.parent().map(Path::to_path_buf).unwrap_or_default();
    let Ok(absolute) = std::fs::canonicalize(file) else { return (own_folder, None) };
    match app_of(&absolute) {
        Some((root, entry)) => (shown(&root), Some(entry)),
        None => (own_folder, None),
    }
}

/// The app the file at the canonical path `file` belongs to, as
/// `project_of` finds it: the folder its imports start from and its entry
/// file, both absolute. `spidder lsp` uses it for a file that may not be
/// saved yet, so `file` need not exist.
pub(crate) fn app_of(file: &Path) -> Option<(PathBuf, PathBuf)> {
    let pyproject = pyproject_of(file)?;
    let folder = pyproject.parent()?;
    let entry = folder.join(super::setting_in(&pyproject, "entry").unwrap_or_else(|| "app.py".into()));
    let root = entry.parent().map(Path::to_path_buf).unwrap_or_else(|| folder.to_path_buf());
    let root = std::fs::canonicalize(&root).unwrap_or(root);
    file.starts_with(&root).then_some((root, entry))
}

/// The nearest `pyproject.toml` above `file` with settings for spidder.
fn pyproject_of(file: &Path) -> Option<PathBuf> {
    let mut above = file.ancestors().skip(1).map(|folder| folder.join("pyproject.toml"));
    above.find(|pyproject| super::has_settings(pyproject))
}

/// The warnings for the settings of the app that the file at the canonical
/// path `file` belongs to, in a file named as `shown` names it.
pub(crate) fn settings(file: &Path, shown: impl Fn(&Path) -> PathBuf) -> Vec<Problem> {
    let Some(pyproject) = app_of(file).and_then(|_| pyproject_of(file)) else { return Vec::new() };
    let Ok(text) = std::fs::read_to_string(&pyproject) else { return Vec::new() };
    let name = shown(&pyproject).display().to_string();
    crate::deprecated::settings(&text).iter().map(|warning| Problem::warning(warning, &text, &name)).collect()
}

/// `path` from the current folder, so problems name files as you would.
fn shown(path: &Path) -> PathBuf {
    std::env::current_dir()
        .ok()
        .and_then(|here| std::fs::canonicalize(here).ok())
        .and_then(|here| path.strip_prefix(here).ok().map(Path::to_path_buf))
        .unwrap_or_else(|| path.to_path_buf())
}

fn same_file(a: &Path, b: &Path) -> bool {
    let canonical = |path: &Path| std::fs::canonicalize(path).ok();
    canonical(a).is_some() && canonical(a) == canonical(b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::{CompileError, ErrorKind};
    use crate::lint::Warning;

    #[test]
    fn the_summary_counts_both_kinds() {
        let error = Problem::error(&CompileError::new(ErrorKind::NoComponent, 0.into()), "x = 1\n", "app.py");
        let warning = Problem::warning(&Warning { at: 0, len: None, code: "c", message: "m".into(), suggestion: None }, "x = 1\n", "app.py");
        assert_eq!(summary(1, &[]), "Checked 1 file: no problems.");
        assert_eq!(summary(2, std::slice::from_ref(&error)), "Checked 2 files: 1 error.");
        assert_eq!(summary(2, &[warning.clone(), warning.clone()]), "Checked 2 files: 2 warnings.");
        assert_eq!(summary(3, &[error, warning]), "Checked 3 files: 1 error, 1 warning.");
    }
}
