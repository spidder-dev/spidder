//! The settings of click to code, the box on the page `spidder dev` serves
//! that says which Python makes a part of it (`inspect.js`):
//!
//! ```toml
//! [tool.spidder]
//! inspect = "alt+i"          # another shortcut than Alt+X, or false for none
//! editor = "cursor"          # what its links open, instead of VS Code
//! ```
//!
//! `SPIDDER_EDITOR` comes before `editor`: the setting is the project's, and
//! each developer on it has their own editor.

use std::path::Path;

use super::head::{string_in, toml_quoted};

/// The script of the box. It shows nothing until its shortcut is pressed.
pub const JS: &str = include_str!("inspect.js");

/// The editors named in a link as VS Code is: those built from it, and Zed.
const LIKE_VSCODE: [&str; 9] =
    ["vscode", "vscode-insiders", "vscodium", "cursor", "windsurf", "antigravity", "kiro", "trae", "zed"];
/// JetBrains's.
const LIKE_PYCHARM: [&str; 2] = ["pycharm", "idea"];

/// What the page needs to know to show the box.
#[derive(Debug, PartialEq, Eq)]
pub struct Inspect {
    pub shortcut: Shortcut,
    /// The link that opens a line in the editor: see `crate::inspect`.
    pub editor: String,
}

/// The keys pressed together to choose a part of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shortcut {
    ctrl: bool,
    alt: bool,
    shift: bool,
    cmd: bool,
    key: char,
}

impl Default for Shortcut {
    fn default() -> Self {
        Shortcut { ctrl: false, alt: true, shift: false, cmd: false, key: 'x' }
    }
}

impl Shortcut {
    /// `alt+shift+i`: a letter or a digit, with `ctrl`, `alt` or `cmd` so
    /// that typing never presses it.
    fn parse(text: &str) -> Option<Shortcut> {
        let mut found = Shortcut { ctrl: false, alt: false, shift: false, cmd: false, key: ' ' };
        for name in text.to_ascii_lowercase().split('+').map(str::trim) {
            let held = match name {
                "ctrl" | "control" => &mut found.ctrl,
                "alt" | "option" => &mut found.alt,
                "shift" => &mut found.shift,
                "cmd" | "command" | "meta" => &mut found.cmd,
                _ => {
                    let mut chars = name.chars();
                    let key = chars.next().filter(char::is_ascii_alphanumeric)?;
                    if chars.next().is_some() || found.key != ' ' {
                        return None;
                    }
                    found.key = key;
                    continue;
                }
            };
            *held = true;
        }
        (found.key != ' ' && (found.ctrl || found.alt || found.cmd)).then_some(found)
    }

    fn names(self, alt: &'static str) -> Vec<&'static str> {
        [(self.ctrl, "Ctrl"), (self.alt, alt), (self.shift, "Shift"), (self.cmd, "Cmd")]
            .into_iter()
            .filter_map(|(held, name)| held.then_some(name))
            .collect()
    }

    /// As the page's script reads it: `alt+shift+i`.
    pub fn attribute(self) -> String {
        format!("{}+{}", self.names("Alt").join("+").to_ascii_lowercase(), self.key)
    }

    /// As the keyboard here names it: `Alt+X`, and on a Mac `Option+X`.
    pub fn shown(self) -> String {
        let alt = if cfg!(target_os = "macos") { "Option" } else { "Alt" };
        format!("{}+{}", self.names(alt).join("+"), self.key.to_ascii_uppercase())
    }
}

/// The settings here, None with `inspect = false`. One that can't be used is
/// said on stderr, and goes as if it weren't there.
pub fn settings() -> Option<Inspect> {
    let variable = |name| std::env::var(name).ok().filter(|value: &String| !value.trim().is_empty());
    let (found, wrong) = read(Path::new("pyproject.toml"), variable("SPIDDER_EDITOR"), variable("WSL_DISTRO_NAME"));
    for message in wrong {
        eprintln!("warning: {message}");
    }
    found
}

/// The settings in the `pyproject` file, and what is wrong with them.
/// `editor` is the developer's own choice, `wsl` the distribution's name
/// when spidder runs in one.
fn read(pyproject: &Path, editor: Option<String>, wsl: Option<String>) -> (Option<Inspect>, Vec<String>) {
    let mut wrong = Vec::new();
    let shortcut = match string_in(pyproject, "tool.spidder", "inspect") {
        Ok(None) => Shortcut::default(),
        Ok(Some(text)) => Shortcut::parse(&text).unwrap_or_else(|| {
            wrong.push(not_a_shortcut(&toml_quoted(&text)));
            Shortcut::default()
        }),
        // Not text in quotes.
        Err(_) => {
            let value = super::setting_in(pyproject, "inspect").unwrap_or_default();
            match super::without_comment(&value).as_str() {
                "false" => return (None, wrong),
                "true" => {}
                other => wrong.push(not_a_shortcut(other)),
            }
            Shortcut::default()
        }
    };
    let (given, named) = match editor {
        Some(editor) => (Some(editor.clone()), format!("SPIDDER_EDITOR={editor}")),
        None => match string_in(pyproject, "tool.spidder", "editor") {
            Ok(Some(text)) => (Some(text.clone()), format!("`editor = {}` under [tool.spidder]", toml_quoted(&text))),
            Ok(None) => (None, String::new()),
            Err(err) => {
                wrong.push(format!("{}. Links open VS Code.", err.replace("Team directory", "cursor")));
                (None, String::new())
            }
        },
    };
    let wsl = wsl.as_deref();
    let editor = given.map_or_else(|| link("vscode", wsl), |given| link(&given, wsl)).unwrap_or_else(|why| {
        wrong.push(format!("{named} {why}. Links open VS Code."));
        link("vscode", wsl).expect("VS Code is known")
    });
    (Some(Inspect { shortcut, editor }), wrong)
}

fn not_a_shortcut(given: &str) -> String {
    format!(
        "`inspect = {given}` under [tool.spidder] is not a shortcut: use one letter or digit with ctrl, alt or cmd, \
         such as \"alt+i\", or false for none. Using {}.",
        Shortcut::default().shown()
    )
}

/// The link of the editor named, or the one written out with `{file}` in it.
fn link(editor: &str, wsl: Option<&str>) -> Result<String, String> {
    let editor = editor.trim();
    let name = editor.to_ascii_lowercase();
    if LIKE_VSCODE.contains(&name.as_str()) {
        // In WSL the editor is Windows's own, which finds the file in the
        // distribution.
        return Ok(match wsl.filter(|_| name != "zed") {
            Some(distribution) => format!("{name}://vscode-remote/wsl+{distribution}{{file}}:{{line}}:{{column}}"),
            None => format!("{name}://file{{file}}:{{line}}:{{column}}"),
        });
    }
    if LIKE_PYCHARM.contains(&name.as_str()) {
        return Ok(format!("{name}://open?file={{file}}&line={{line}}"));
    }
    let scheme = name.split_once("://").map(|(scheme, _)| scheme).filter(|scheme| {
        scheme.starts_with(|c: char| c.is_ascii_lowercase())
            && scheme.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "+-.".contains(c))
    });
    match scheme {
        // The browser would open these itself, or run them.
        Some("http" | "https" | "ws" | "wss" | "ftp" | "file" | "data" | "blob" | "javascript" | "vbscript" | "about") => {
            Err("opens in the browser, not in an editor".into())
        }
        Some(_) if editor.contains("{file}") => Ok(editor.to_string()),
        Some(_) => Err("doesn't say where the file goes: write {file} there, and {line} for the line".into()),
        None => Err(format!(
            "is not an editor spidder knows: use {} or {}, or its own link, such as \
             \"emacs://open?url=file://{{file}}&line={{line}}\"",
            LIKE_VSCODE.join(", "),
            LIKE_PYCHARM.join(", ").replace(", ", " or ")
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings(name: &str, lines: &str) -> (Option<Inspect>, Vec<String>) {
        read(&file(name, lines), None, None)
    }

    fn file(name: &str, lines: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("spidder-inspect-{}-{name}.toml", std::process::id()));
        std::fs::write(&path, format!("[project]\nname = \"x\"\n\n[tool.spidder]\n{lines}\n")).unwrap();
        path
    }

    #[test]
    fn the_shortcut_is_alt_x_until_it_is_set() {
        for (at, (lines, keys)) in [
            ("", "alt+x"),
            ("inspect = true", "alt+x"),
            ("inspect = \"ctrl+shift+e\"  # Alt+X is taken", "ctrl+shift+e"),
            ("inspect = 'Shift + Option + 1'", "alt+shift+1"),
            ("inspect = \"cmd+Control+K\"", "ctrl+cmd+k"),
        ]
        .into_iter()
        .enumerate()
        {
            let (found, wrong) = settings(&format!("keys-{at}"), lines);
            assert_eq!(found.expect(lines).shortcut.attribute(), keys, "{lines}");
            assert!(wrong.is_empty(), "{wrong:?}");
        }
        for (at, lines) in ["inspect = false", "inspect = false  # not for us"].into_iter().enumerate() {
            assert_eq!(settings(&format!("off-{at}"), lines), (None, vec![]), "{lines}");
        }
    }

    #[test]
    fn a_shortcut_that_typing_would_press_is_refused() {
        for (at, given) in ["\"x\"", "\"shift+x\"", "\"alt\"", "\"alt+xy\"", "\"alt+x+y\"", "\"alt+é\"", "\"\"", "alt+x", "yes"].into_iter().enumerate() {
            let (found, wrong) = settings(&format!("bad-{at}"), &format!("inspect = {given}"));
            assert_eq!(found.expect(given).shortcut, Shortcut::default(), "{given}");
            assert!(wrong[0].starts_with(&format!("`inspect = {given}` under [tool.spidder] is not a shortcut")), "{wrong:?}");
        }
    }

    #[test]
    fn links_open_the_editor_that_is_set() {
        let vscode = "vscode://file{file}:{line}:{column}";
        for (at, (lines, link)) in [
            ("", vscode),
            ("editor = \"cursor\"  # ours", "cursor://file{file}:{line}:{column}"),
            ("editor = \"Zed\"", "zed://file{file}:{line}:{column}"),
            ("editor = \"pycharm\"", "pycharm://open?file={file}&line={line}"),
            ("editor = \"emacs://open?url=file://{file}&line={line}\"", "emacs://open?url=file://{file}&line={line}"),
        ]
        .into_iter()
        .enumerate()
        {
            let (found, wrong) = settings(&format!("editor-{at}"), lines);
            assert_eq!(found.expect(lines).editor, link, "{lines}");
            assert!(wrong.is_empty(), "{wrong:?}");
        }
        for (at, (given, why)) in [
            ("\"notepad\"", "is not an editor spidder knows: use vscode, "),
            ("\"myeditor://open\"", "doesn't say where the file goes"),
            ("\"https://example.com/?f={file}\"", "opens in the browser"),
            ("\"JavaScript://{file}\"", "opens in the browser"),
            ("\"java\\tscript://{file}\"", "is not an editor spidder knows"),
            ("cursor", "must be text in quotes on one line, e.g. editor = \"cursor\""),
        ]
        .into_iter()
        .enumerate()
        {
            let (found, wrong) = settings(&format!("no-editor-{at}"), &format!("editor = {given}"));
            assert_eq!(found.expect(given).editor, vscode, "{given}");
            assert!(wrong[0].contains(why), "{wrong:?}");
        }
    }

    #[test]
    fn a_developer_s_own_editor_comes_before_the_project_s() {
        let project = file("own", "editor = \"cursor\"");
        let editor = |own: Option<&str>, wsl: Option<&str>| read(&project, own.map(String::from), wsl.map(String::from));
        assert_eq!(editor(Some("zed"), None).0.unwrap().editor, "zed://file{file}:{line}:{column}");
        let (_, wrong) = editor(Some("ed"), None);
        assert!(wrong[0].starts_with("SPIDDER_EDITOR=ed is not an editor spidder knows"), "{wrong:?}");
        // From WSL, the editor on Windows opens the distribution's file.
        assert_eq!(editor(None, Some("Ubuntu")).0.unwrap().editor, "cursor://vscode-remote/wsl+Ubuntu{file}:{line}:{column}");
        assert_eq!(editor(Some("zed"), Some("Ubuntu")).0.unwrap().editor, "zed://file{file}:{line}:{column}");
    }
}
