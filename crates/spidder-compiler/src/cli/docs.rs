//! `spidder docs`: the docs for this version, in the terminal.
//!
//! The README is built into the program, so what it prints is always about
//! the spidder that prints it, with no file to find and nothing to download.
//! An AI tool writing an app reads it here (`AGENTS.md` says so), and so can
//! anyone offline.
//!
//! ```text
//! spidder docs                 every page and component, by name
//! spidder docs forms testing   print pages
//! spidder docs Select          a component's parameters and what they do
//! spidder docs upload          anything else: the pages that mention it
//! ```
//!
//! Each `##` and `###` heading of the README is a page, named as GitHub
//! names its anchor, so a link to `#sending-data` is `spidder docs
//! sending-data`. The components come from the installed `spidder-ui`, which
//! has its own version (see `library.rs`).

use std::io::Write;
use std::process::ExitCode;

use crate::library::Library;

const README: &str = include_str!("../../../../README.md");

/// Sections about working on spidder itself, not about apps.
const LEFT_OUT: [&str; 8] =
    ["Documentation", "Changes", "Development", "Releasing", "Contributing", "Community", "License", "Why JavaScript first"];

/// Where the README's links to other files of the repository lead.
const REPOSITORY: &str = "https://github.com/spidder-dev/spidder/blob/main/";

struct Page {
    name: String,
    title: String,
    /// The section this is part of, for a `###` heading.
    section: Option<String>,
    text: String,
}

impl Page {
    fn words(&self) -> usize {
        self.text.split_whitespace().count()
    }
}

pub fn command(args: &[String]) -> ExitCode {
    if let Some(option) = args.iter().find(|arg| arg.starts_with('-')) {
        return super::usage_error(&format!(
            "unknown argument `{option}`: docs takes names, e.g. `spidder docs forms`, and lists them with none"
        ));
    }
    let library = Library::find();
    let pages = pages(README);
    let mut out = String::new();
    let mut unknown = false;
    if args.is_empty() {
        out = index(&pages, &library);
    }
    for (at, asked) in args.iter().enumerate() {
        if at > 0 {
            out.push_str("\n\n");
        }
        match find(&pages, &library, asked) {
            Some(text) => out.push_str(&text),
            None => {
                unknown = true;
                out.push_str(&format!("Nothing in the docs mentions `{asked}`. `spidder docs` lists every page.\n"));
            }
        }
    }
    // Printed in one go, and a reader that stops early (`| head`) is fine.
    let _ = std::io::stdout().lock().write_all(out.as_bytes());
    if unknown { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

/// Whether `spidder docs NAME` prints something, for the test of `agents.md`.
#[cfg(test)]
pub fn has(name: &str) -> bool {
    find(&pages(README), &Library::built_in(), name).is_some()
}

/// Whether `name` is a page.
#[cfg(test)]
pub fn has_page(name: &str) -> bool {
    pages(README).iter().any(|page| page.name == name)
}

/// A page by its name, a component by its name, or else where `asked` is
/// mentioned.
fn find(pages: &[Page], library: &Library, asked: &str) -> Option<String> {
    let name = anchor(asked);
    if let Some(page) = pages.iter().find(|page| page.name == name) {
        return Some(print(pages, page));
    }
    component(&library.source, asked).or_else(|| mentions(pages, library, asked))
}

fn print(pages: &[Page], page: &Page) -> String {
    let mut out = format!("# {}\n\n{}\n", page.title, page.text);
    let parts: Vec<&Page> = pages.iter().filter(|part| part.section.as_ref() == Some(&page.name)).collect();
    if !parts.is_empty() {
        out.push_str("\nMore pages of this section:\n\n");
        for part in parts {
            out.push_str(&line(part, ""));
        }
    }
    out
}

/// One line of a list: the page's name, its length and its title.
fn line(page: &Page, indent: &str) -> String {
    let name = format!("{indent}{}", page.name);
    format!("  {name:<50}{:>5}  {}\n", page.words(), page.title)
}

fn index(pages: &[Page], library: &Library) -> String {
    let mut out = format!(
        "The docs of spidder {}.\n\n  \
         spidder docs forms testing    print pages, by the names below\n  \
         spidder docs Select           a component's parameters and what they do\n  \
         spidder docs upload           any other word: the pages that mention it\n\n\
         Pages, with their number of words:\n\n",
        env!("CARGO_PKG_VERSION")
    );
    for page in pages {
        out.push_str(&line(page, if page.section.is_some() { "  " } else { "" }));
    }
    out.push_str(&format!("\nComponents, imported from spidder.ui ({}):\n\n", library.describe()));
    let mut row = String::from(" ");
    for name in components(&library.source) {
        if row.len() + name.len() > 90 {
            out.push_str(&format!("{row}\n"));
            row = String::from(" ");
        }
        row.push_str(&format!(" {name}"));
    }
    out.push_str(&format!("{row}\n"));
    out
}

/// The pages and components that mention `asked`, most mentions first, each
/// with the first line that does.
fn mentions(pages: &[Page], library: &Library, asked: &str) -> Option<String> {
    let wanted = asked.to_lowercase();
    if wanted.trim().is_empty() {
        return None;
    }
    let found = |text: &str| {
        let count = text.to_lowercase().matches(&wanted).count();
        let first = text.lines().find(|line| line.to_lowercase().contains(&wanted)).unwrap_or_default().trim();
        (count, first.chars().take(100).collect::<String>())
    };
    let mut hits: Vec<(usize, String, String)> = pages
        .iter()
        .map(|page| {
            let (count, first) = found(&format!("{}\n{}", page.title, page.text));
            (count, page.name.clone(), first)
        })
        .chain(components(&library.source).into_iter().map(|name| {
            let (count, first) = found(&component(&library.source, &name).unwrap_or_default());
            (count, name, first)
        }))
        .filter(|(count, ..)| *count > 0)
        .collect();
    if hits.is_empty() {
        return None;
    }
    hits.sort_by_key(|hit| std::cmp::Reverse(hit.0));
    let more = hits.len().saturating_sub(12);
    let mut out = format!("No page is called `{asked}`. These mention it, most first; `spidder docs NAME` prints one:\n\n");
    for (count, name, first) in hits.into_iter().take(12) {
        out.push_str(&format!("  {name:<46}{count:>3}  {first}\n"));
    }
    if more > 0 {
        out.push_str(&format!("  and {more} more\n"));
    }
    Some(out)
}

/// The README's sections about apps, in order.
fn pages(readme: &str) -> Vec<Page> {
    let mut pages: Vec<Page> = Vec::new();
    let (mut fenced, mut skipping, mut comment) = (false, true, false);
    let mut section = String::new();
    for line in readme.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        }
        // Notes to the test that compiles the examples (tests/docs.rs).
        if !fenced && line.starts_with("<!--") {
            comment = true;
        }
        if comment {
            comment = !line.contains("-->");
            continue;
        }
        let heading = (!fenced).then(|| line.strip_prefix("## ").map(|t| (t, true)).or(line.strip_prefix("### ").map(|t| (t, false)))).flatten();
        match heading {
            Some((title, true)) => {
                skipping = LEFT_OUT.contains(&title);
                section = anchor(title);
                if !skipping {
                    pages.push(Page { name: section.clone(), title: title.into(), section: None, text: String::new() });
                }
            }
            Some((title, false)) if !skipping => {
                pages.push(Page { name: anchor(title), title: title.into(), section: Some(section.clone()), text: String::new() });
            }
            _ if skipping => {}
            _ => {
                if let Some(page) = pages.last_mut() {
                    page.text.push_str(line);
                    page.text.push('\n');
                }
            }
        }
    }
    let names: Vec<String> = pages.iter().map(|page| page.name.clone()).collect();
    for page in &mut pages {
        page.text = links(page.text.trim(), &names);
    }
    pages
}

/// The README's links, as they read in a terminal: `[Forms](#forms)` becomes
/// ``Forms (`spidder docs forms`)``, and a link to a file of the repository
/// gets its full address. Links to websites stay as they are.
fn links(text: &str, names: &[String]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        let (before, after) = rest.split_at(at);
        let target = after[2..].split(')').next().unwrap_or_default();
        let open = before.rfind('[');
        let whole = after.len() > target.len() + 2;
        let page = target.strip_prefix('#').filter(|name| names.iter().any(|n| n == name));
        let file = target.split('#').next().unwrap_or_default();
        let local = [".md", ".py", "/"].iter().any(|end| file.ends_with(end)) && !target.contains("://") && !target.contains(char::is_whitespace);
        match (open, page) {
            (Some(open), Some(name)) if whole => {
                out.push_str(&before[..open]);
                out.push_str(&format!("{} (`spidder docs {name}`)", &before[open + 1..]));
            }
            (Some(_), _) if whole && (target.starts_with('#') || local) => {
                let to = target.strip_prefix('#').map(|name| format!("{REPOSITORY}README.md#{name}"));
                out.push_str(&format!("{before}]({})", to.unwrap_or_else(|| format!("{REPOSITORY}{target}"))));
            }
            _ => {
                // Python such as `cards[0](x)`, or a website: as written.
                out.push_str(before);
                out.push_str("](");
                rest = &after[2..];
                continue;
            }
        }
        rest = &after[target.len() + 3..];
    }
    out.push_str(rest);
    out
}

/// A heading's anchor, as GitHub makes it: lower case, `-` for spaces, and
/// only letters, digits, `-` and `_`.
fn anchor(title: &str) -> String {
    title
        .trim()
        .trim_start_matches('#')
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect()
}

/// The library's components, by name, without those it keeps to itself (`_`).
fn components(source: &str) -> Vec<String> {
    let mut names: Vec<String> = source
        .lines()
        .zip(source.lines().skip(1))
        .filter(|(above, _)| above.trim_end() == "@component")
        .filter_map(|(_, line)| Some(line.strip_prefix("def ")?.split('(').next()?.to_string()))
        .filter(|name| !name.starts_with('_'))
        .collect();
    names.sort();
    names
}

/// A component's signature and docstring, as the library writes them.
fn component(source: &str, asked: &str) -> Option<String> {
    let name = components(source).into_iter().find(|name| name.eq_ignore_ascii_case(asked))?;
    let start = source.find(&format!("\n@component\ndef {name}("))? + "\n@component\n".len();
    let text = &source[start..];
    let head = text.find("):\n").map(|at| at + 3).or_else(|| text.find(":\n").map(|at| at + 2))?;
    let quote = "\"\"\"";
    let doc = &text[head..];
    let end = match doc.trim_start().starts_with(quote) {
        true => {
            let open = doc.find(quote)? + 3;
            head + open + doc[open..].find(quote)? + 3
        }
        false => head,
    };
    Some(format!("from spidder.ui import {name}\n\n{}\n", text[..end].trim_end()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_heading_is_a_page_with_its_own_name() {
        let pages = pages(README);
        let mut names: Vec<&str> = pages.iter().map(|page| page.name.as_str()).collect();
        for wanted in ["getting-started", "forms", "sending-data", "pythons-math", "spidder-preview"] {
            assert!(names.contains(&wanted), "{names:?}");
        }
        assert!(!names.contains(&"releasing") && !names.contains(&"license"));
        names.sort();
        let all = names.len();
        names.dedup();
        assert_eq!(names.len(), all, "two headings share a name");
        assert!(pages.iter().all(|page| !page.text.contains("<!--")));
    }

    #[test]
    fn the_sections_left_out_are_still_in_the_readme() {
        for title in LEFT_OUT {
            assert!(README.contains(&format!("\n## {title}\n")), "no section is called {title} any more");
        }
    }

    #[test]
    fn a_link_in_the_readme_leads_somewhere() {
        let anchors: Vec<String> =
            README.lines().filter(|line| line.starts_with('#')).map(|line| anchor(line.trim_start_matches('#'))).collect();
        for target in README.split("](#").skip(1).filter_map(|rest| rest.split(')').next()) {
            assert!(anchors.iter().any(|name| name == target), "the README links to #{target}, which is no heading");
        }
    }

    #[test]
    fn links_read_well_in_a_terminal() {
        let names = vec!["forms".to_string()];
        assert_eq!(links("See [Forms](#forms), too.", &names), "See Forms (`spidder docs forms`), too.");
        assert_eq!(
            links("In [the log](CHANGELOG.md) and [Releasing](#releasing).", &names),
            format!("In [the log]({REPOSITORY}CHANGELOG.md) and [Releasing]({REPOSITORY}README.md#releasing).")
        );
        for kept in ["[site](https://spidder.in/docs)", "cards[0](x) and rows[1](y)", "ends [open](#forms"] {
            assert_eq!(links(kept, &names), kept);
        }
    }

    #[test]
    fn a_component_shows_its_parameters_and_docstring() {
        let library = Library::built_in();
        let text = component(&library.source, "Select").unwrap();
        assert!(text.starts_with("from spidder.ui import Select\n\ndef Select(value: str, options: list"), "{text}");
        assert!(text.trim_end().ends_with("\"\"\"") && !text.contains("return "), "{text}");
        for name in components(&library.source) {
            assert!(component(&library.source, &name).is_some(), "{name}");
        }
    }

    #[test]
    fn a_word_finds_the_pages_that_mention_it() {
        let library = Library::built_in();
        let pages = pages(README);
        let text = find(&pages, &library, "FileReader-or-nothing");
        assert!(text.is_none());
        let text = find(&pages, &library, "checkbox").unwrap();
        assert!(text.starts_with("from spidder.ui import Checkbox"), "{text}");
        let text = find(&pages, &library, "multipart").unwrap();
        assert!(text.contains("uploading-files"), "{text}");
        assert!(find(&pages, &library, "Forms").unwrap().starts_with("# Forms\n"));
    }
}
