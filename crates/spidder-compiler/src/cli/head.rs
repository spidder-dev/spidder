//! What a built page says about itself before any JavaScript runs: its
//! title and description, for the browser tab, search results and link
//! previews, none of which wait for the app.
//!
//! ```toml
//! [tool.spidder]
//! title = "Team directory"
//! description = "Find anyone on the team by name or role."
//! ```
//!
//! Without `title`, the page is named after the project (`[project] name`),
//! and without that after the component it mounts. Without `description`,
//! no description is written: an empty one would show as nothing in a
//! search result, where the engine otherwise picks text from the page.
//!
//! The head also holds a few lines of script that say, before the page is
//! drawn, whether it shows light or dark (see [`Head::theme_script`]), so a
//! dark page never flashes white as it loads:
//!
//! ```toml
//! [tool.spidder]
//! theme = "auto"   # "light" (the default), "dark", or "auto": the device's
//! ```

use std::path::Path;

/// A page's title and description, and the theme it starts in.
#[derive(Debug, PartialEq, Eq)]
pub struct Head {
    pub title: String,
    pub description: Option<String>,
    pub theme: Theme,
    /// What the app's `saved_state()` values are kept under: the project's
    /// name, which changes less often than a title, else the title.
    pub app: String,
}

/// The `theme` setting: what a page shows until its visitor chooses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    #[default]
    Light,
    Dark,
    /// Whichever the device is set to, following it while the page is open.
    Auto,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::Auto => "auto",
        }
    }
}

/// The script that shows the page light or dark before it is drawn, and
/// again whenever that changes. `{key}` and `{setting}` are filled in.
///
/// What it shows: the visitor's choice, which `set_theme()` saves for this
/// app, else the `theme` setting, where `"auto"` follows the device. It
/// sets `data-theme` on `<html>`, which Tailwind's `dark:` classes read,
/// `data-theme-choice`, the choice itself, which `theme_choice()` reads,
/// and CSS `color-scheme`, which the browser draws its own controls and
/// scrollbars in. Each change is announced as a `spidder-theme` event on
/// `window`, for the runtime's `theme()`. `window.__spidderTheme(choice)`
/// is how `set_theme()` saves and shows a choice. A browser that keeps
/// nothing (a sandboxed frame) still shows the choice until the page closes.
const THEME_SCRIPT: &str = r#"<script>
      (() => {
        const key = {key}, setting = "{setting}";
        const device = matchMedia("(prefers-color-scheme: dark)");
        let chosen = null;
        const show = () => {
          let choice = chosen;
          try { choice ??= localStorage.getItem(key); } catch {}
          if (!["light", "dark", "auto"].includes(choice)) choice = setting;
          const shown = choice === "auto" ? (device.matches ? "dark" : "light") : choice;
          const root = document.documentElement;
          root.dataset.theme = shown;
          root.dataset.themeChoice = choice;
          root.style.colorScheme = shown;
          dispatchEvent(new Event("spidder-theme"));
        };
        window.__spidderTheme = (choice) => {
          chosen = choice;
          try { localStorage.setItem(key, choice); } catch {}
          show();
        };
        device.addEventListener("change", show);
        // The app open in another tab chose.
        addEventListener("storage", (event) => {
          if (event.key === key) { chosen = null; show(); }
        });
        show();
      })();
    </script>"#;

impl Head {
    /// The `<head>` lines: the title, the description, and the Open Graph
    /// tags that link previews in chat apps and social sites read. Each
    /// line starts with a newline and is indented as the page is.
    pub fn tags(&self) -> String {
        let title = attribute(&self.title);
        let mut tags = format!("\n    <title>{}</title>", text(&self.title));
        if let Some(description) = &self.description {
            tags.push_str(&format!("\n    <meta name=\"description\" content=\"{}\" />", attribute(description)));
        }
        tags.push_str(&format!("\n    <meta property=\"og:title\" content=\"{title}\" />"));
        if let Some(description) = &self.description {
            tags.push_str(&format!("\n    <meta property=\"og:description\" content=\"{}\" />", attribute(description)));
        }
        tags.push_str("\n    <meta property=\"og:type\" content=\"website\" />");
        tags
    }

    /// The `<head>` line that names the app, for `saved_state()`: two apps at
    /// one address each keep their own values.
    pub fn app_tag(&self) -> String {
        format!("\n    <meta name=\"spidder-app\" content=\"{}\" />", attribute(&self.app))
    }

    /// The `<head>` line that shows the page light or dark before it is
    /// drawn (see [`THEME_SCRIPT`]), starting with a newline. The choice is
    /// kept under the app's title, so two apps at one address (every
    /// `spidder dev` is at localhost:8000) each keep their own.
    pub fn theme_script(&self) -> String {
        let key = js_string(&format!("spidder-theme:{}", self.title));
        format!("\n    {}", THEME_SCRIPT.replace("{key}", &key).replace("{setting}", self.theme.as_str()))
    }
}

/// `text` as a JavaScript string in a `<script>`, quotes included: JSON's
/// escapes, and `<` escaped so no `</script>` can end the script early.
fn js_string(text: &str) -> String {
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '<' => quoted.push_str("\\u003c"),
            '\u{2028}' => quoted.push_str("\\u2028"),
            '\u{2029}' => quoted.push_str("\\u2029"),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04x}", c as u32)),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

/// The head of a page mounting `component`, from the `pyproject.toml` here.
pub fn read(component: &str) -> Result<Head, String> {
    read_in(Path::new("pyproject.toml"), component)
}

/// The head of a page mounting `component`, from the `pyproject` file.
pub fn read_in(pyproject: &Path, component: &str) -> Result<Head, String> {
    let given = |text: Option<String>| text.map(|text| text.trim().to_string()).filter(|text| !text.is_empty());
    // The project's name is the build's to fall back on, not to refuse:
    // `spidder check` and pip say what is wrong with it.
    let project = given(string_in(pyproject, "project", "name").ok().flatten());
    let title = given(string_in(pyproject, "tool.spidder", "title")?)
        .or_else(|| project.clone())
        .unwrap_or_else(|| component.to_string());
    let description = given(string_in(pyproject, "tool.spidder", "description")?);
    let theme = theme_in(pyproject)?;
    let app = project.unwrap_or_else(|| title.clone());
    Ok(Head { title, description, theme, app })
}

/// The `theme` setting in the `pyproject.toml` here: light without one.
pub fn theme() -> Result<Theme, String> {
    theme_in(Path::new("pyproject.toml"))
}

/// The `theme` setting in the `pyproject` file: light without one.
pub fn theme_in(pyproject: &Path) -> Result<Theme, String> {
    let choices = "\"light\" (the default), \"dark\", or \"auto\" to follow the device";
    let Some(value) = string_in(pyproject, "tool.spidder", "theme")
        .map_err(|_| format!("`theme` under [tool.spidder] in pyproject.toml must be {choices}, in quotes"))?
    else {
        return Ok(Theme::default());
    };
    let wrong = |given: &str| format!("`theme = {given}` under [tool.spidder] is not a theme: use {choices}");
    match value.trim() {
        "light" => Ok(Theme::Light),
        "dark" => Ok(Theme::Dark),
        "auto" => Ok(Theme::Auto),
        other => Err(wrong(&toml_quoted(other))),
    }
}

/// The text of a string setting under `[section]` in the `pyproject` file,
/// with TOML's escapes read: `title = "Say \"hi\""` is `Say "hi"`. None
/// when the file or the setting is not there; an error when the setting is
/// not a string on one line.
pub(super) fn string_in(pyproject: &Path, section: &str, key: &str) -> Result<Option<String>, String> {
    let Ok(text) = std::fs::read_to_string(pyproject) else { return Ok(None) };
    let header = format!("[{section}]");
    let mut in_section = false;
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_section = super::without_comment(line) == header;
            continue;
        }
        let Some(value) = line.strip_prefix(key).map(str::trim_start).filter(|_| in_section) else { continue };
        let Some(value) = value.strip_prefix('=') else { continue };
        return toml_string(value.trim()).map(Some).ok_or_else(|| {
            format!("`{key}` under {header} in pyproject.toml must be text in quotes on one line, e.g. {key} = \"Team directory\"")
        });
    }
    Ok(None)
}

/// A TOML string on one line, `"basic"` with escapes or `'literal'`,
/// followed by nothing but a comment. None for anything else, a
/// multi-line string included.
fn toml_string(value: &str) -> Option<String> {
    let open = value.chars().next().filter(|open| matches!(open, '"' | '\''))?;
    if value.starts_with(&open.to_string().repeat(3)) {
        return None;
    }
    let mut chars = value.char_indices().skip(1);
    let mut found = String::new();
    while let Some((at, c)) = chars.next() {
        match c {
            c if c == open => {
                let rest = value[at + 1..].trim();
                return (rest.is_empty() || rest.starts_with('#')).then_some(found);
            }
            '\\' if open == '"' => match chars.next()?.1 {
                '"' => found.push('"'),
                '\\' => found.push('\\'),
                'n' => found.push('\n'),
                't' => found.push('\t'),
                'r' => found.push('\r'),
                'b' => found.push('\u{8}'),
                'f' => found.push('\u{c}'),
                kind @ ('u' | 'U') => {
                    let digits: String = chars.by_ref().take(if kind == 'u' { 4 } else { 8 }).map(|(_, c)| c).collect();
                    found.push(char::from_u32(u32::from_str_radix(&digits, 16).ok()?)?);
                }
                _ => return None,
            },
            c => found.push(c),
        }
    }
    None
}

/// `text` as an element's text.
pub fn text(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `text` as an attribute's value, in double quotes.
pub fn attribute(text: &str) -> String {
    self::text(text).replace('"', "&quot;")
}

/// `text` as a TOML basic string, quotes included.
pub fn toml_quoted(text: &str) -> String {
    let mut quoted = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            c if c.is_control() => quoted.push_str(&format!("\\u{:04X}", c as u32)),
            c => quoted.push(c),
        }
    }
    quoted.push('"');
    quoted
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pyproject(name: &str, contents: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("spidder-head-{}-{name}.toml", std::process::id()));
        std::fs::write(&path, contents).unwrap();
        path
    }

    #[test]
    fn strings_are_read_as_toml_reads_them() {
        assert_eq!(toml_string(r#""Team directory""#).as_deref(), Some("Team directory"));
        assert_eq!(toml_string(r#""Say \"hi\" \\ there""#).as_deref(), Some(r#"Say "hi" \ there"#));
        assert_eq!(toml_string(r#""caf\u00e9 \U0001F600""#).as_deref(), Some("café 😀"));
        assert_eq!(toml_string(r#"'C:\no\escapes'"#).as_deref(), Some(r"C:\no\escapes"));
        assert_eq!(toml_string(r#""Bob's # 1"   # a comment"#).as_deref(), Some("Bob's # 1"));
        assert_eq!(toml_string(r#""""#).as_deref(), Some(""));
        // Not a string on one line.
        for value in ["Team", "\"open", "\"a\" b", "\"\"\"many\"\"\"", "'''many'''", "\"\\q\"", "\"\\u12\"", "42"] {
            assert_eq!(toml_string(value), None, "{value}");
        }
    }

    #[test]
    fn the_title_falls_back_to_the_project_then_the_component() {
        let both = pyproject(
            "both",
            "[project]\nname = \"team-app\"\n\n[tool.spidder]\nentry = \"app.py\"\ntitle = \"Team directory\"  # the tab\ndescription = \"Find anyone.\"\n",
        );
        let head = read_in(&both, "App").unwrap();
        assert_eq!(head, Head { title: "Team directory".into(), description: Some("Find anyone.".into()), theme: Theme::Light, app: "team-app".into() });

        let project_only = pyproject("project", "[project]\nname = \"team-app\"\n\n[tool.spidder]\ntitle = \"  \"\n");
        assert_eq!(read_in(&project_only, "App").unwrap(), Head { title: "team-app".into(), description: None, theme: Theme::Light, app: "team-app".into() });

        // A setting of another section, or one whose name only starts the
        // same, is not the title.
        let neither = pyproject("neither", "[tool.other]\ntitle = \"No\"\n\n[tool.spidder]\ntitles = \"No\"\n");
        assert_eq!(read_in(&neither, "App").unwrap(), Head { title: "App".into(), description: None, theme: Theme::Light, app: "App".into() });
        assert_eq!(read_in(Path::new("/nowhere/pyproject.toml"), "App").unwrap().title, "App");

        let bad = pyproject("bad", "[tool.spidder]\ntitle = Team directory\n");
        let err = read_in(&bad, "App").unwrap_err();
        assert!(err.contains("`title` under [tool.spidder]") && err.contains("in quotes"), "{err}");

        for file in [both, project_only, neither, bad] {
            let _ = std::fs::remove_file(file);
        }
    }

    #[test]
    fn the_tags_are_escaped() {
        let head = Head { title: "Tom & Jerry's <Shop>".into(), description: Some("Say \"hi\"".into()), theme: Theme::Light, app: "Shop".into() };
        assert_eq!(
            head.tags(),
            "\n    <title>Tom &amp; Jerry's &lt;Shop&gt;</title>\
             \n    <meta name=\"description\" content=\"Say &quot;hi&quot;\" />\
             \n    <meta property=\"og:title\" content=\"Tom &amp; Jerry's &lt;Shop&gt;\" />\
             \n    <meta property=\"og:description\" content=\"Say &quot;hi&quot;\" />\
             \n    <meta property=\"og:type\" content=\"website\" />"
        );
        // Without a description, no empty one.
        let tags = Head { title: "Shop".into(), description: None, theme: Theme::Light, app: "Shop".into() }.tags();
        assert!(!tags.contains("description"), "{tags}");
    }

    #[test]
    fn the_theme_is_light_unless_set() {
        let none = pyproject("theme-none", "[tool.spidder]\ntitle = \"Shop\"\n");
        assert_eq!(theme_in(&none).unwrap(), Theme::Light);
        assert_eq!(read_in(&none, "App").unwrap().theme, Theme::Light);
        let mut files = vec![none];
        for (value, theme) in [("light", Theme::Light), ("dark", Theme::Dark), ("auto", Theme::Auto)] {
            let file = pyproject(&format!("theme-{value}"), &format!("[tool.spidder]\ntheme = \"{value}\"  # until one is chosen\n"));
            assert_eq!(theme_in(&file).unwrap(), theme, "{value}");
            files.push(file);
        }
        // A theme that is not one fails the build, as a bad title does.
        let other = pyproject("theme-other", "[tool.spidder]\ntheme = \"system\"\n");
        let err = read_in(&other, "App").unwrap_err();
        assert!(err.contains("`theme = \"system\"` under [tool.spidder] is not a theme") && err.contains("\"auto\""), "{err}");
        let unquoted = pyproject("theme-unquoted", "[tool.spidder]\ntheme = dark\n");
        let err = theme_in(&unquoted).unwrap_err();
        assert!(err.contains("`theme` under [tool.spidder]") && err.contains("in quotes"), "{err}");
        files.extend([other, unquoted]);
        for file in files {
            let _ = std::fs::remove_file(file);
        }
    }

    #[test]
    fn the_theme_script_keeps_a_choice_under_the_title() {
        let head = Head { title: "Tom's </script> \"app\"".into(), description: None, theme: Theme::Auto, app: "Shop".into() };
        let script = head.theme_script();
        assert!(script.starts_with("\n    <script>"), "{script}");
        assert!(
            script.contains(r#"const key = "spidder-theme:Tom's \u003c/script> \"app\"", setting = "auto";"#),
            "{script}"
        );
        // Nothing in the title ends the script early.
        assert_eq!(script.matches("</script>").count(), 1, "{script}");
        let light = Head { title: "Shop".into(), description: None, theme: Theme::Light, app: "Shop".into() }.theme_script();
        assert!(light.contains(r#"const key = "spidder-theme:Shop", setting = "light";"#), "{light}");
        // The choice itself, beside what shows, for `theme_choice()`.
        assert!(light.contains("root.dataset.themeChoice = choice;"), "{light}");
    }

    #[test]
    fn a_name_is_quoted_for_toml() {
        assert_eq!(toml_quoted("my app"), "\"my app\"");
        assert_eq!(toml_quoted("a \"b\" \\ c"), r#""a \"b\" \\ c""#);
        assert_eq!(toml_string(&toml_quoted("odd \"name\" \\")).as_deref(), Some("odd \"name\" \\"));
    }
}
