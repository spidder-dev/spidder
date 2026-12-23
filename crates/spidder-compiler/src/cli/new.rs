//! `spidder new myapp`: a small project to start from.
//!
//! ```text
//! myapp/
//! ├── app.py              the app: a welcome page to replace with your own
//! ├── components/
//! │   └── counter.py      a component of your own, imported by app.py
//! ├── public/             images, a favicon: copied into the build as they are
//! │   └── spidder-logo.svg
//! ├── tests/
//! │   └── test_counter.py the counter's tests: `spidder test` runs them
//! ├── pyproject.toml      the project's name and title, and which file is the app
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

    let files: [(&str, String); 6] = [
        ("app.py", APP.to_string()),
        ("components/counter.py", COUNTER.to_string()),
        ("tests/test_counter.py", TEST_COUNTER.to_string()),
        (
            "pyproject.toml",
            PYPROJECT.replace("{name}", &package_name(&name)).replace("{title}", &super::head::toml_quoted(&name)),
        ),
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
const APP: &str = r#"from spidder import a, code, component, div, h1, h2, img, main, p, pre, span

from components.counter import Counter

# What the window on the page shows: the counter's code, without its classes.
COUNTER_CODE = """@component
def Counter():
    count, set_count = state(0)
    return div(children=[
        p(f"{count}"),
        button(
            "Click me",
            on_click=lambda: set_count(count + 1),
        ),
    ])"""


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
                        className="grid w-full grid-cols-1 overflow-hidden rounded-2xl border border-white/10 bg-white/[0.03] "
                        "shadow-2xl shadow-[#E40C1C]/10 sm:grid-cols-[3fr_2fr]",
                        children=[
                            div(
                                className="min-w-0 border-b border-white/10 bg-black/40 sm:border-r sm:border-b-0",
                                children=[
                                    div(
                                        className="flex items-center gap-1.5 border-b border-white/10 px-4 py-3",
                                        children=[
                                            span(className="size-2.5 rounded-full bg-white/15"),
                                            span(className="size-2.5 rounded-full bg-white/15"),
                                            span(className="size-2.5 rounded-full bg-white/15"),
                                            span(
                                                "components/counter.py",
                                                className="ml-2 font-mono text-xs text-zinc-400",
                                            ),
                                        ],
                                    ),
                                    pre(
                                        COUNTER_CODE,
                                        className="overflow-x-auto p-5 font-mono text-[13px] leading-relaxed text-zinc-300",
                                    ),
                                ],
                            ),
                            div(
                                className="flex flex-col items-center justify-center gap-2 p-8",
                                children=[
                                    span("Running", className="text-xs font-medium tracking-widest text-zinc-500 uppercase"),
                                    Counter(),
                                ],
                            ),
                        ],
                    ),
                    div(
                        className="grid w-full gap-4 sm:grid-cols-2",
                        children=[
                            Link("Learn", "The course, one chapter at a time.", "https://spidder.in/docs/learn"),
                            Link("Components", "Buttons, dialogs, tables and more.", "https://spidder.in/components"),
                            Link("Practice", "Small apps to build, with tasks to try.", "https://spidder.in/docs/learn/practice"),
                            Link("Discord", "Ask questions and show what you build.", "https://discord.gg/Gth6aVUfzR"),
                        ],
                    ),
                    div(
                        className="flex flex-col gap-2 text-center text-sm text-zinc-500",
                        children=[
                            p(
                                children=[
                                    "The counter has tests, in tests/test_counter.py: ",
                                    code("spidder test", className="text-zinc-300"),
                                    " runs them.",
                                ],
                            ),
                            p(
                                children=[
                                    "Ready to ship? ",
                                    code("spidder build", className="text-zinc-300"),
                                    " writes a static site to dist/.",
                                ],
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
"#;

const COUNTER: &str = r#"from spidder import button, component, div, p, state


@component
def Counter():
    count, set_count = state(0)
    return div(
        className="flex flex-col items-center gap-5",
        children=[
            p(f"{count}", className="text-6xl font-bold tabular-nums text-[#F4F4F5]"),
            button(
                "Click me",
                on_click=lambda: set_count(count + 1),
                className="rounded-lg bg-[#F4F4F5] px-5 py-2.5 text-sm font-semibold text-[#0B0B0D] "
                "transition hover:bg-white active:scale-95",
            ),
        ],
    )
"#;

/// The counter's tests: the first thing `spidder test` runs.
const TEST_COUNTER: &str = r#"from spidder.testing import click, render

from components.counter import Counter


def test_starts_at_zero():
    screen = render(Counter())
    assert screen.has(text="0")


def test_counts_each_click():
    screen = render(Counter())
    button = screen.find(role="button", name="Click me")
    click(button)
    click(button)
    assert screen.find(text="2").tag == "p"
"#;

const PYPROJECT: &str = r#"[project]
name = "{name}"
version = "0.1.0"
requires-python = ">=3.10"
dependencies = ["spidder"]

[tool.spidder]
# The file `spidder dev`, `spidder check` and `spidder build` start from.
entry = "app.py"
# spidder.ui's accent colour, near-black unless set: a Tailwind colour such
# as "blue-600", or a CSS colour such as #2563eb in quotes.
# accent = "blue-600"
# The page's name and a sentence about it, written into the built page for
# the browser tab, search results and link previews.
title = {title}
# description = "What the app is for, in a sentence."
# `spidder build` writes each page's HTML, made in a browser when it finds
# one, so pages show before the JavaScript loads. false turns that off.
# prerender = false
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
