//! Tailwind inside spidder: an app's CSS with no download, no other program
//! and no network.
//!
//! It takes the steps Tailwind's own program takes, with the same parts:
//!
//! 1. Tailwind's finder (`crates/tailwind-finder`) lists every name in the
//!    app that could be a class.
//! 2. Tailwind's compiler writes the CSS for them. It is JavaScript: the
//!    copy `spidder dev` serves, run by QuickJS, a small JavaScript engine
//!    that has no way to open a file or reach the network.
//! 3. Lightning CSS makes that CSS small, and right for older browsers.
//!
//! `tests/tailwind.mjs` checks that the CSS is the same as Tailwind's own
//! program's, byte for byte. The three parts must be of one Tailwind release:
//! see `vendor/README.md`.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use lightningcss::stylesheet::{MinifyOptions, ParserFlags, ParserOptions, PrinterOptions, StyleSheet};
use lightningcss::targets::{Browsers, Features, Targets};
use rquickjs::{CatchResultExt, Context, Function, Object, Runtime};
use tailwind_finder::extractor::{Extracted, Extractor};

use super::{BROWSER_JS, THEME};

/// How deep the parts may call into themselves, on every system: Windows
/// gives a program's main thread 1 MB, which a long class name could use up.
const STACK: usize = 64 << 20;

/// Write `out`, the CSS for every Tailwind class in `bundles`.
pub fn build_css(bundles: &[PathBuf], out: &Path, theme: &str) -> Result<(), String> {
    let mut names = BTreeSet::new();
    for bundle in bundles {
        let bundle = std::fs::read(bundle).map_err(|err| format!("cannot read the bundle: {err}"))?;
        find_names(&bundle, &mut names);
    }
    let input = format!("@import \"tailwindcss\" source(none);\n{theme}");

    let css = apart(|| minify(&compile(names, &input)?)).map_err(|why| format!("Tailwind failed:\n{why}"))?;
    std::fs::write(out, css).map_err(|err| format!("cannot write {}: {err}", out.display()))
}

/// Which of `names` Tailwind makes a style for. None if it can't be asked.
///
/// An answer never changes, so it is kept: an editor checks the same names
/// again after every edit.
pub(crate) fn with_a_style(names: BTreeSet<String>) -> Option<HashSet<String>> {
    static KNOWN: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    let known = known.get_or_insert_default();
    let new: BTreeSet<String> = names.iter().filter(|name| !known.contains_key(*name)).cloned().collect();
    if !new.is_empty() {
        let input = format!("@import \"tailwindcss\" source(none);\n{THEME}");
        let css = apart(|| compile(new.clone(), &input)).ok()?;
        let made = classes_in(&css);
        known.extend(new.into_iter().map(|name| {
            let made = made.contains(&name);
            (name, made)
        }));
    }
    Some(names.into_iter().filter(|name| known[name]).collect())
}

/// Every class name in `css`, as it is written in HTML: `md:p-4` for
/// `.md\:p-4`.
fn classes_in(css: &str) -> HashSet<String> {
    let mut found = HashSet::new();
    for (dot, _) in css.match_indices('.') {
        let mut rest = css[dot + 1..].chars().peekable();
        let mut name = String::new();
        while let Some(c) = rest.next_if(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '\\') || !c.is_ascii()) {
            if c != '\\' {
                name.push(c);
                continue;
            }
            // `\31 0` is `10`: a character by its number, up to a space.
            let mut number = String::new();
            while let Some(digit) = rest.next_if(|c| number.len() < 6 && c.is_ascii_hexdigit()) {
                number.push(digit);
            }
            match u32::from_str_radix(&number, 16) {
                Ok(number) => {
                    name.extend(char::from_u32(number));
                    rest.next_if_eq(&' ');
                }
                Err(_) => name.extend(rest.next()),
            }
        }
        found.insert(name);
    }
    found
}

/// Run `work` on a thread with room for it.
fn apart<T: Send>(work: impl FnOnce() -> Result<T, String> + Send) -> Result<T, String> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(scope, work)
            .map_err(|err| format!("cannot start a thread: {err}"))?
            .join()
            .unwrap_or_else(|_| Err("it stopped before it was done".to_string()))
    })
}

/// Add every name in `bundle` that could be a class, or a CSS variable. Line
/// by line, as Tailwind's program does.
fn find_names(bundle: &[u8], names: &mut BTreeSet<String>) {
    for line in bundle.split(|&byte| byte == b'\n') {
        for found in Extractor::new(line).extract() {
            let (Extracted::Candidate(name) | Extracted::CssVariable(name)) = found;
            if let Ok(name) = str::from_utf8(name) {
                names.insert(name.to_string());
            }
        }
    }
}

/// Tailwind's CSS for `names`, with `input` as its stylesheet.
fn compile(names: BTreeSet<String>, input: &str) -> Result<String, String> {
    let engine = Runtime::new().map_err(|err| err.to_string())?;
    engine.set_max_stack_size(STACK / 2);
    let context = Context::full(&engine).map_err(|err| err.to_string())?;
    context.with(|js| {
        let run = || {
            let page: Function = js.eval(include_str!("inside.js"))?;
            let names: Vec<String> = names.into_iter().collect();
            let result: Object = page.call((names, input))?;
            js.eval::<(), _>(BROWSER_JS)?;
            Ok(result)
        };
        let result = run().catch(&js).map_err(|err| err.to_string())?;
        // It works in promises: this runs what they wait for.
        js.drain_jobs().map_err(|err| format!("{err:?}"))?;
        let read = |key: &str| result.get::<_, String>(key).catch(&js).map_err(|err| err.to_string());
        match read("error")? {
            error if error.is_empty() => read("css"),
            error => Err(error),
        }
    })
}

/// `css` as Tailwind's program finishes it with `--minify`: the `optimize`
/// function of its `packages/@tailwindcss-node/src/optimize.ts`.
fn minify(css: &str) -> Result<String, String> {
    let targets = Targets {
        browsers: Some(Browsers {
            safari: Some((16 << 16) | (4 << 8)),
            ios_saf: Some((16 << 16) | (4 << 8)),
            firefox: Some(128 << 16),
            chrome: Some(111 << 16),
            ..Browsers::default()
        }),
        include: Features::Nesting | Features::MediaQueries,
        exclude: Features::LogicalProperties | Features::DirSelector | Features::LightDark,
    };
    let once = |css: &str| {
        let options = ParserOptions {
            flags: ParserFlags::CUSTOM_MEDIA | ParserFlags::DEEP_SELECTOR_COMBINATOR,
            error_recovery: true,
            ..ParserOptions::default()
        };
        let mut sheet = StyleSheet::parse(css, options).map_err(|err| err.to_string())?;
        sheet.minify(MinifyOptions { targets, ..MinifyOptions::default() }).map_err(|err| err.to_string())?;
        let printer = PrinterOptions { minify: true, targets, ..PrinterOptions::default() };
        Ok::<_, String>(sheet.to_css(printer).map_err(|err| err.to_string())?.code)
    };
    // Twice, so that neighbouring rules are merged after nesting is undone.
    Ok(once(&once(css)?)?.replace("@media not (", "@media not all and ("))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn css(classes: &str, theme: &str) -> String {
        let dir = std::env::temp_dir().join(format!("spidder-inside-{}-{}", std::process::id(), classes.len()));
        std::fs::create_dir_all(&dir).unwrap();
        let bundle = dir.join("app.js");
        std::fs::write(&bundle, format!("el(\"div\", {{ class: \"{classes}\" }})\n")).unwrap();
        build_css(&[bundle], &dir.join("styles.css"), theme).unwrap();
        let css = std::fs::read_to_string(dir.join("styles.css")).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        css
    }

    /// `tests/tailwind.mjs` compares the CSS with Tailwind's own program's,
    /// for every class: this is enough to notice that something is broken.
    #[test]
    fn makes_the_css() {
        let css = css("p-4 md:hover:bg-accent/50 not-a-class", super::super::THEME);
        assert!(css.starts_with("/*! tailwindcss v"), "{css}");
        assert!(css.contains(".p-4{padding:calc(var(--spacing) * 4)}"), "{css}");
        assert!(css.contains(".md\\:hover\\:bg-accent\\/50:hover{"), "{css}");
        assert!(!css.contains("not-a-class"), "{css}");
    }

    /// The older way to name a theme's value. The compiler needs more of the
    /// page for it, and leaves the class out without a word if that's missing.
    #[test]
    fn takes_the_older_names_of_theme_values() {
        let css = css("m-[theme(spacing.4)] p-[theme(colors.red.500)]", "");
        assert!(css.contains("{margin:1rem}"), "{css}");
        assert!(css.contains("{padding:oklch(63.7% .237 25.331)}"), "{css}");
    }

    #[test]
    fn says_which_names_have_a_style() {
        let names = "p-4 w-84 2xl:p-0.5 *:p-4 grid-cols-[1fr_auto] p-[calc(1px+2%)]! -mt-4 bg-red-500/33";
        let others = "p-4x bg-bleu-500 dm:p-4 row p tailwindcss 1/2";
        let set = |names: &str| names.split(' ').map(str::to_string).collect::<BTreeSet<_>>();
        let made = with_a_style(&set(names) | &set(others)).unwrap();
        assert_eq!(made.into_iter().collect::<BTreeSet<_>>(), set(names));
    }

    #[test]
    fn a_mistake_in_the_stylesheet_is_an_error() {
        let out = std::env::temp_dir().join(format!("spidder-inside-{}.css", std::process::id()));
        let err = build_css(&[], &out, "@apply;\n@theme { color: red }").unwrap_err();
        assert!(err.starts_with("Tailwind failed:\n"), "{err}");
        assert!(!out.exists());
    }

    #[test]
    fn a_deep_name_does_not_crash() {
        css(&format!("p-[{}1{}] p-4", "(".repeat(50_000), ")".repeat(50_000)), "");
    }
}
