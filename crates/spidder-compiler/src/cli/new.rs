//! `spidder new myapp`: a small project to start from.
//!
//! ```text
//! myapp/
//! ├── app.py              the app: a welcome page to replace with your own
//! ├── components/
//! │   └── greeting.py     a component of your own, imported by app.py
//! ├── public/             images, a favicon: copied into the build as they are
//! │   └── spidder-logo.svg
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
        ("public/spidder-logo.svg", LOGO.to_string()),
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

/// The logo for a dark background, the one on spidder.in.
const LOGO: &str = include_str!("new/spidder-logo.svg");

/// The first page someone sees after `spidder dev`: it says the app runs,
/// shows state and a component of their own working, and points to what to
/// read next. It is plain spidder, so it is also the first example.
const APP: &str = r#"from spidder import a, code, component, div, h1, h2, img, main, p, span, state
from spidder.ui import Button, Card, Stack, TextField

from components.greeting import Greeting


@component
def Link(title: str, text: str, href: str):
    return a(
        href=href,
        target="_blank",
        rel="noreferrer",
        className="group rounded-xl border border-white/10 bg-white/[0.03] p-5 transition "
        "hover:border-[#E40C1C]/70 hover:bg-white/[0.06]",
        children=[
            h2(
                className="flex items-center gap-2 font-semibold text-[#F4F4F5]",
                children=[
                    title,
                    span("→", className="text-lg leading-none text-[#E40C1C] transition group-hover:translate-x-1"),
                ],
            ),
            p(text, className="mt-1 text-sm leading-relaxed text-zinc-400"),
        ],
    )


@component
def App():
    name, set_name = state("")
    count, set_count = state(0)

    return main(
        className="min-h-screen bg-[#0B0B0D] "
        "bg-[radial-gradient(ellipse_at_top,rgba(228,12,28,0.22),transparent_60%)] px-6 py-16 text-[#F4F4F5]",
        children=[
            div(
                className="mx-auto flex max-w-3xl flex-col items-center gap-12",
                children=[
                    img(src="/spidder-logo.svg", alt="spidder", className="h-14 w-auto"),
                    div(
                        className="flex flex-col items-center gap-4 text-center",
                        children=[
                            span(
                                "Written in Python",
                                className="rounded-full border border-[#E40C1C]/40 bg-[#E40C1C]/10 px-3 py-1 "
                                "text-xs font-medium text-red-300",
                            ),
                            h1("Your spidder app is live", className="text-3xl font-bold tracking-tight sm:text-5xl"),
                            p(
                                className="max-w-xl text-lg text-zinc-400",
                                children=[
                                    "Edit ",
                                    code("app.py", className="rounded bg-white/10 px-1.5 py-0.5 text-[#F4F4F5]"),
                                    " and save. The page updates by itself.",
                                ],
                            ),
                        ],
                    ),
                    div(
                        className="w-full max-w-md",
                        children=[
                            div(
                                className="rounded-2xl border border-white/10 bg-white/[0.04] p-2 "
                                "shadow-2xl shadow-[#E40C1C]/10",
                                children=[
                                    div(
                                        className="flex items-center gap-1.5 px-2.5 pt-1 pb-2.5",
                                        children=[
                                            span(className="size-2.5 rounded-full bg-white/15"),
                                            span(className="size-2.5 rounded-full bg-white/15"),
                                            span(className="size-2.5 rounded-full bg-white/15"),
                                            span("Try it", className="ml-2 text-xs font-medium text-zinc-400"),
                                        ],
                                    ),
                                    Card(
                                        className="rounded-xl",
                                        children=Stack(
                                            children=[
                                                TextField(name, on_input=lambda v: set_name(v), label="Your name"),
                                                Greeting(name),
                                                Stack(
                                                    horizontal=True,
                                                    children=[
                                                        Button("Click me", on_click=lambda: set_count(count + 1)),
                                                        p(f"Clicked {count} times", className="text-sm text-zinc-600"),
                                                    ],
                                                ),
                                            ],
                                        ),
                                    ),
                                ],
                            ),
                            p(
                                "The field and the button are spidder.ui components. The greeting is your own, "
                                "in components/greeting.py.",
                                className="mt-3 text-center text-sm text-zinc-500",
                            ),
                        ],
                    ),
                    div(
                        className="grid w-full gap-4 sm:grid-cols-2",
                        children=[
                            Link("Learn", "The course, one chapter at a time.", "https://spidder.in/docs/learn"),
                            Link("Components", "Buttons, dialogs, tables and more.", "https://spidder.in/components"),
                            Link("Examples", "Whole apps to read and copy from.", "https://spidder.in/examples"),
                            Link("Discord", "Ask questions and show what you build.", "https://discord.gg/Gth6aVUfzR"),
                        ],
                    ),
                    p(
                        className="text-center text-sm text-zinc-500",
                        children=[
                            "Ready to ship? ",
                            code("spidder build", className="text-zinc-300"),
                            " writes a static site to dist/.",
                        ],
                    ),
                ],
            ),
        ],
    )
"#;

const GREETING: &str = r#"from spidder import component, p


@component
def Greeting(name: str):
    return p(f"Nice to meet you, {name}!" if name else "Type your name above.", className="text-zinc-700")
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
