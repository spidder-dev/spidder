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

use std::path::Path;

/// A page's title and description.
#[derive(Debug, PartialEq, Eq)]
pub struct Head {
    pub title: String,
    pub description: Option<String>,
}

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
}

/// The head of a page mounting `component`, from the `pyproject.toml` here.
pub fn read(component: &str) -> Result<Head, String> {
    read_in(Path::new("pyproject.toml"), component)
}

/// The head of a page mounting `component`, from the `pyproject` file.
pub fn read_in(pyproject: &Path, component: &str) -> Result<Head, String> {
    let given = |text: Option<String>| text.map(|text| text.trim().to_string()).filter(|text| !text.is_empty());
    let title = match given(string_in(pyproject, "tool.spidder", "title")?) {
        Some(title) => title,
        // The project's name is the build's to fall back on, not to refuse:
        // `spidder check` and pip say what is wrong with it.
        None => given(string_in(pyproject, "project", "name").ok().flatten()).unwrap_or_else(|| component.to_string()),
    };
    let description = given(string_in(pyproject, "tool.spidder", "description")?);
    Ok(Head { title, description })
}

/// The text of a string setting under `[section]` in the `pyproject` file,
/// with TOML's escapes read: `title = "Say \"hi\""` is `Say "hi"`. None
/// when the file or the setting is not there; an error when the setting is
/// not a string on one line.
fn string_in(pyproject: &Path, section: &str, key: &str) -> Result<Option<String>, String> {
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
        assert_eq!(head, Head { title: "Team directory".into(), description: Some("Find anyone.".into()) });

        let project_only = pyproject("project", "[project]\nname = \"team-app\"\n\n[tool.spidder]\ntitle = \"  \"\n");
        assert_eq!(read_in(&project_only, "App").unwrap(), Head { title: "team-app".into(), description: None });

        // A setting of another section, or one whose name only starts the
        // same, is not the title.
        let neither = pyproject("neither", "[tool.other]\ntitle = \"No\"\n\n[tool.spidder]\ntitles = \"No\"\n");
        assert_eq!(read_in(&neither, "App").unwrap(), Head { title: "App".into(), description: None });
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
        let head = Head { title: "Tom & Jerry's <Shop>".into(), description: Some("Say \"hi\"".into()) };
        assert_eq!(
            head.tags(),
            "\n    <title>Tom &amp; Jerry's &lt;Shop&gt;</title>\
             \n    <meta name=\"description\" content=\"Say &quot;hi&quot;\" />\
             \n    <meta property=\"og:title\" content=\"Tom &amp; Jerry's &lt;Shop&gt;\" />\
             \n    <meta property=\"og:description\" content=\"Say &quot;hi&quot;\" />\
             \n    <meta property=\"og:type\" content=\"website\" />"
        );
        // Without a description, no empty one.
        let tags = Head { title: "Shop".into(), description: None }.tags();
        assert!(!tags.contains("description"), "{tags}");
    }

    #[test]
    fn a_name_is_quoted_for_toml() {
        assert_eq!(toml_quoted("my app"), "\"my app\"");
        assert_eq!(toml_quoted("a \"b\" \\ c"), r#""a \"b\" \\ c""#);
        assert_eq!(toml_string(&toml_quoted("odd \"name\" \\")).as_deref(), Some("odd \"name\" \\"));
    }
}
