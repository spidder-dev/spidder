//! `spidder agents`: the guide for AI tools, in a project.
//!
//! `AGENTS.md` is the file AI coding tools read in a project. `spidder new`
//! writes it, and `spidder agents` adds it to a project made before, or
//! brings it up to date. It is short, and sends the tool to `spidder docs`,
//! whose pages are about the version installed.
//!
//! Claude Code reads `CLAUDE.md`, so that file gets one line, `@AGENTS.md`,
//! which reads the other in.
//!
//! What someone wrote in either file stays. spidder's part is between two
//! comments, and only what is between them is ever replaced.

use std::path::Path;
use std::process::ExitCode;

/// spidder's part of `AGENTS.md`.
const GUIDE: &str = include_str!("agents.md");
const START: &str = "<!-- spidder: start. `spidder agents` rewrites this part; write yours outside it -->";
const END: &str = "<!-- spidder: end -->";
/// How the line that opens spidder's part begins, whatever follows it.
const OPENS: &str = "<!-- spidder: start";
/// The line in `CLAUDE.md` that reads `AGENTS.md` in.
const IMPORT: &str = "@AGENTS.md";

pub fn command(args: &[String]) -> ExitCode {
    if let Some(extra) = args.first() {
        return super::usage_error(&format!("unexpected argument `{extra}`: agents writes AGENTS.md in this folder"));
    }
    if !Path::new("pyproject.toml").is_file() && !super::default_entry().is_file() {
        eprintln!("error: there is no app here: run `spidder agents` in the project's folder, the one with app.py");
        return ExitCode::FAILURE;
    }
    match write(Path::new(".")) {
        Ok(done) => {
            done.iter().for_each(|line| println!("{line}"));
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// `AGENTS.md` and `CLAUDE.md` in `dir`, and one line on each for the person.
pub fn write(dir: &Path) -> Result<Vec<String>, String> {
    let (agents, claude) = (dir.join("AGENTS.md"), dir.join("CLAUDE.md"));
    let mut done = vec![save(&agents, with_guide)?];
    // CLAUDE.md may be a link to AGENTS.md: then it has the guide already.
    let same = matches!((agents.canonicalize(), claude.canonicalize()), (Ok(a), Ok(b)) if a == b);
    if !same {
        done.push(save(&claude, with_import)?);
    }
    Ok(done)
}

/// Write what `change` makes of a file, if that is different.
fn save(path: &Path, change: fn(&str) -> Result<String, String>) -> Result<String, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let before = match std::fs::read_to_string(path) {
        Ok(text) => Some(text),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
        Err(err) => return Err(format!("cannot read {name}: {err}")),
    };
    let after = change(before.as_deref().unwrap_or_default()).map_err(|err| format!("{name}: {err}"))?;
    if before.as_deref() == Some(after.as_str()) {
        return Ok(format!("{name} is up to date"));
    }
    std::fs::write(path, after).map_err(|err| format!("cannot write {name}: {err}"))?;
    Ok(format!("{} {name}", if before.is_some() { "Updated" } else { "Wrote" }))
}

/// `text` with spidder's part in it: in place of the one it has, else at the
/// end.
fn with_guide(text: &str) -> Result<String, String> {
    let part = format!("{START}\n{}\n{END}\n", GUIDE.trim_end());
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let opens: Vec<usize> = (0..lines.len()).filter(|i| lines[*i].starts_with(OPENS)).collect();
    let ends: Vec<usize> = (0..lines.len()).filter(|i| lines[*i].trim_end() == END).collect();
    match (opens.as_slice(), ends.as_slice()) {
        ([], []) if text.trim().is_empty() => Ok(format!("# AGENTS.md\n\n{part}")),
        ([], []) => Ok(format!("{}\n\n{part}", text.trim_end())),
        ([open], [end]) if open < end => Ok(format!("{}{part}{}", lines[..*open].concat(), lines[end + 1..].concat())),
        // Which text is whose is no longer clear: better to ask than to guess.
        _ => Err(format!("cannot tell which part is spidder's. It goes from one line that starts with `{OPENS}` to one `{END}`: remove what is left of an old one, and run this again")),
    }
}

/// `text` with the line that reads `AGENTS.md` in.
fn with_import(text: &str) -> Result<String, String> {
    if text.lines().any(|line| line.split_whitespace().any(|word| word == IMPORT || word == "@./AGENTS.md")) {
        return Ok(text.to_string());
    }
    Ok(if text.trim().is_empty() { format!("{IMPORT}\n") } else { format!("{}\n\n{IMPORT}\n", text.trim_end()) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every `spidder ...` the guide mentions, in a code block or in backticks.
    fn commands() -> Vec<Vec<&'static str>> {
        GUIDE
            .lines()
            .flat_map(|line| match line.strip_prefix("spidder ") {
                Some(_) => vec![line.split('#').next().unwrap_or_default()],
                None => line.split('`').skip(1).step_by(2).filter(|code| code.starts_with("spidder ") || code.contains(" spidder ")).collect(),
            })
            .map(|code| code.split_whitespace().skip_while(|word| *word != "spidder").skip(1).collect())
            .collect()
    }

    /// A command, an option or a page of the docs that is renamed or removed
    /// can't stay in the guide.
    #[test]
    fn every_command_the_guide_names_exists() {
        let commands = commands();
        assert!(commands.len() >= 8, "{commands:?}");
        for command in commands {
            let [name, args @ ..] = command.as_slice() else { panic!("`spidder` alone") };
            let usage: String = {
                let start = super::super::USAGE.find(&format!("\n  spidder {name} ")).unwrap_or_else(|| panic!("there is no `spidder {name}`"));
                let rest = &super::super::USAGE[start + 3..];
                rest.split("\n  spidder ").next().unwrap_or_default().to_string()
            };
            for arg in args {
                if arg.starts_with('-') {
                    assert!(usage.contains(arg), "`spidder {name}` has no {arg}");
                } else if *name == "docs" {
                    assert!(super::super::docs::has(arg), "`spidder docs {arg}` finds nothing");
                }
            }
        }
    }

    /// The pages it names without the command: "read `pages`".
    #[test]
    fn every_page_the_guide_names_exists() {
        for line in GUIDE.lines().filter(|line| line.contains(", read `")) {
            for name in line.split(", read `").skip(1).filter_map(|rest| rest.split('`').next()) {
                assert!(super::super::docs::has_page(name), "the docs have no page `{name}`");
            }
        }
    }

    #[test]
    fn the_guide_stays_short() {
        // Every AI tool reads it at the start of every task.
        assert!(GUIDE.split_whitespace().count() < 500, "{} words", GUIDE.split_whitespace().count());
    }

    #[test]
    fn what_someone_wrote_stays() {
        let new = with_guide("").unwrap();
        assert!(new.starts_with("# AGENTS.md\n\n<!-- spidder: start") && new.ends_with("<!-- spidder: end -->\n"));
        assert_eq!(with_guide(&new).unwrap(), new, "a second time changes nothing");

        let theirs = with_guide("# Our rules\n\nUse tabs.\n").unwrap();
        assert!(theirs.starts_with("# Our rules\n\nUse tabs.\n\n<!-- spidder: start"), "{theirs}");

        let old = "before\n<!-- spidder: start, in older words -->\nold text\n<!-- spidder: end -->\nafter";
        let updated = with_guide(old).unwrap();
        assert!(updated.starts_with("before\n<!-- spidder: start. ") && updated.ends_with("<!-- spidder: end -->\nafter"), "{updated}");
        assert!(!updated.contains("old text"));
    }

    #[test]
    fn a_broken_part_is_an_error_and_not_a_guess() {
        for broken in ["<!-- spidder: start -->\nmine", "mine\n<!-- spidder: end -->", "<!-- spidder: end -->\n<!-- spidder: start -->\nmine"] {
            assert!(with_guide(broken).unwrap_err().contains("cannot tell which part is spidder's"));
        }
    }

    #[test]
    fn claude_md_reads_agents_md_once() {
        assert_eq!(with_import("").unwrap(), "@AGENTS.md\n");
        assert_eq!(with_import("Be brief.\n").unwrap(), "Be brief.\n\n@AGENTS.md\n");
        for has in ["@AGENTS.md\n", "See @AGENTS.md first\n", "@./AGENTS.md"] {
            assert_eq!(with_import(has).unwrap(), has);
        }
    }
}
