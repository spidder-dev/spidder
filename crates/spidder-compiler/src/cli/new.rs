//! `spidder new myapp`: a small project to start from.
//!
//! ```text
//! myapp/
//! ├── app.py              the app
//! ├── components/
//! │   └── greeting.py     a component of your own, imported by app.py
//! ├── public/             images, a favicon: copied into the build as they are
//! ├── pyproject.toml      the project's name, and which file is the app
//! └── .gitignore
//! ```
//!
//! Deliberately small: no config files to learn, no `node_modules`.

use std::path::Path;

/// Create the project in `dir`, which must not exist or be empty.
pub fn create(dir: &Path) -> Result<(), String> {
    if dir.exists() && std::fs::read_dir(dir).map(|mut d| d.next().is_some()).unwrap_or(true) {
        return Err(format!("{} already exists and is not empty", dir.display()));
    }
    let name = dir
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .filter(|name| !name.is_empty())
        .ok_or_else(|| format!("cannot use {} as a project name", dir.display()))?;

    let files: [(&str, String); 5] = [
        ("app.py", APP.to_string()),
        ("components/greeting.py", GREETING.to_string()),
        ("pyproject.toml", PYPROJECT.replace("{name}", &package_name(&name))),
        (".gitignore", GITIGNORE.to_string()),
        ("public/.gitkeep", String::new()),
    ];
    for (path, contents) in files {
        let path = dir.join(path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
        }
        std::fs::write(&path, contents).map_err(|err| format!("cannot write {}: {err}", path.display()))?;
    }
    Ok(())
}

/// A valid Python package name for `name`: lowercase, `-` for anything else.
fn package_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' })
        .collect();
    cleaned.trim_matches('-').to_string()
}

/// What git should leave out: the build, Python's caches, and the virtual
/// environment that `uv venv`, `python -m venv .venv` or `uv run` makes in
/// the project. (`uv.lock` is kept: it pins the versions.)
const GITIGNORE: &str = "dist/\n__pycache__/\n.venv/\n";

const APP: &str = r#"from spidder import component, state, div, h1, p
from spidder.ui import Button, Card, Stack, TextField

from components.greeting import Greeting


@component
def App():
    name, set_name = state("")
    count, set_count = state(0)

    return div(
        className="mx-auto mt-16 flex max-w-md flex-col gap-6 px-4",
        children=[
            h1("Hello from spidder", className="text-2xl font-bold"),
            Card(
                "Try it",
                description="Edit app.py and save: the page updates.",
                children=Stack(
                    children=[
                        TextField(name, on_input=lambda v: set_name(v), label="Your name"),
                        Greeting(name),
                        Stack(
                            horizontal=True,
                            children=[
                                Button("Click me", on_click=lambda: set_count(count + 1)),
                                p(f"Clicked {count} times", className="text-sm text-slate-600"),
                            ],
                        ),
                    ],
                ),
            ),
        ],
    )
"#;

const GREETING: &str = r#"from spidder import component, p


@component
def Greeting(name: str):
    return p(f"Nice to meet you, {name}!" if name else "Type your name above.", className="text-slate-700")
"#;

const PYPROJECT: &str = r#"[project]
name = "{name}"
version = "0.1.0"
requires-python = ">=3.10"
dependencies = ["spidder"]

[tool.spidder]
# The file `spidder dev` and `spidder build` start from.
entry = "app.py"
# spidder.ui's accent colour, near-black unless set: a Tailwind colour such
# as "blue-600", or a CSS colour such as #2563eb in quotes.
# accent = "blue-600"
"#;

#[cfg(test)]
mod tests {
    use super::package_name;

    #[test]
    fn package_names() {
        assert_eq!(package_name("My App"), "my-app");
        assert_eq!(package_name("shop_2"), "shop-2");
    }
}
