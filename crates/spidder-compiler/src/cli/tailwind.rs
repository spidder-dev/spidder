//! Tailwind for production builds, with nothing to install.
//!
//! `spidder dev` serves Tailwind's in-browser compiler, shipped inside
//! spidder ([`BROWSER_JS`]), which suits development and needs no network. A
//! production build instead needs a CSS file made ahead of time, holding only
//! the classes the app uses.
//!
//! spidder makes it itself, from the parts Tailwind's own program is made of,
//! and downloads nothing: see `tailwind/inside.rs`.
//!
//! `SPIDDER_TAILWIND=/path/to/tailwindcss` uses Tailwind's own program instead,
//! or a version of it that you choose.

use std::path::{Path, PathBuf};
use std::process::Command;

mod inside;

pub(crate) use inside::with_a_style;

/// The Tailwind version every build uses, so builds are repeatable.
pub const VERSION: &str = "4.3.5";

/// Tailwind's in-browser compiler at [`VERSION`] (`@tailwindcss/browser`,
/// MIT), which `spidder dev` serves so its page works offline, and which makes
/// a build's CSS. See `vendor/README.md` for where it comes from and how to
/// update it.
pub const BROWSER_JS: &str = include_str!("../../vendor/tailwindcss-browser.js");

/// The animations `spidder.ui` uses beyond Tailwind's own, as Tailwind
/// theme entries (`animate-spidder-dots` and so on). The same text goes to
/// production builds and to the dev page, so both look the same. Tailwind
/// emits a keyframe only when a class uses it.
///
/// The VS Code extension completes classes with a copy of the `@theme`
/// entries here (`SPIDDER_THEME` in spidder-dev/vscode's `src/classes.ts`),
/// and pins Tailwind to [`VERSION`]: change those with these.
pub const THEME: &str = r#"/* `dark:` classes apply when the page shows dark: `data-theme="dark"` on
   `<html>`, which the script in the page's head sets (see `head.rs`), not
   whenever the device is dark. So `theme = "light"` keeps a page light. */
@custom-variant dark (&:where([data-theme=dark], [data-theme=dark] *));
@property --spidder-angle {
  syntax: "<angle>";
  initial-value: 0deg;
  inherits: false;
}
@theme {
  /* The accent spidder.ui is drawn in: buttons, checked controls, focus
     rings, progress. One colour; its shades are mixed from it, so setting
     `accent` under [tool.spidder] changes them all. Near-black by default
     (Tailwind's zinc-900). */
  --color-accent: oklch(21% 0.006 285.885);
  --color-accent-light: color-mix(in oklab, var(--color-accent) 82%, white);
  --color-accent-strong: color-mix(in oklab, var(--color-accent) 80%, black);
  --color-accent-soft: color-mix(in oklab, var(--color-accent) 7%, white);
  --color-accent-ink: var(--color-accent);
  --color-accent-contrast: white;
  --animate-spidder-dots: spidder-dots 1.2s ease-in-out infinite;
  --animate-spidder-beam: spidder-beam 4s linear infinite;
  --animate-spidder-shimmer: spidder-shimmer 1.8s ease-in-out infinite;
  @keyframes spidder-dots {
    0%, 80%, 100% { transform: translateY(0) scale(0.85); opacity: 0.45; }
    40% { transform: translateY(-7px) scale(1); opacity: 1; }
  }
  @keyframes spidder-beam {
    to { --spidder-angle: 360deg; }
  }
  @keyframes spidder-shimmer {
    from { background-position: 200% 0; }
    to { background-position: -200% 0; }
  }
}
/* On a dark page the accent's shades are mixed against the dark, not white,
   and the default near-black accent turns near-white (Tailwind's zinc-50),
   with near-black on it, so a primary button stands out. An `accent`
   setting keeps its colour in dark (see `theme`). The zinc-900 here is
   written out: Tailwind leaves out the colours no class uses. */
[data-theme=dark] {
  --color-accent: oklch(98.5% 0 0);
  --color-accent-contrast: oklch(21% 0.006 285.885);
  --color-accent-light: color-mix(in oklab, var(--color-accent) 82%, black);
  --color-accent-soft: color-mix(in oklab, var(--color-accent) 14%, oklch(21% 0.006 285.885));
  --color-accent-ink: color-mix(in oklab, var(--color-accent) 60%, white);
}
"#;

/// The theme for the project in the current folder: [`THEME`], with
/// `accent` from `[tool.spidder]` in `pyproject.toml` if it is set.
pub fn theme() -> Result<String, String> {
    theme_with(super::setting("accent").as_deref())
}

/// [`THEME`] with an `accent` setting, if there is one: its colour, in
/// light and in dark, with white on it in both.
fn theme_with(accent: Option<&str>) -> Result<String, String> {
    let mut theme = THEME.to_string();
    if let Some(accent) = accent {
        let color = accent_color(accent)?;
        theme.push_str(&format!("@theme {{\n  --color-accent: {color};\n}}\n"));
        theme.push_str(&format!("[data-theme=dark] {{\n  --color-accent: {color};\n  --color-accent-contrast: white;\n}}\n"));
    }
    Ok(theme)
}

/// The CSS for an `accent` setting: a Tailwind colour name (`"blue-600"`)
/// or a CSS colour (`"#2563eb"`, `"rgb(37 99 235)"`, `"oklch(...)"`).
fn accent_color(value: &str) -> Result<String, String> {
    let named = value.split_once('-').is_some_and(|(hue, shade)| {
        !hue.is_empty()
            && hue.chars().all(|c| c.is_ascii_lowercase())
            && matches!(shade, "50" | "100" | "200" | "300" | "400" | "500" | "600" | "700" | "800" | "900" | "950")
    });
    if named {
        return Ok(format!("var(--color-{value})"));
    }
    // Anything else goes into the CSS as it is, so it may not end the
    // declaration or the block it sits in.
    let css_color = !value.is_empty()
        && value.chars().all(|c| c.is_ascii_alphanumeric() || " #%.,()/-".contains(c));
    if css_color {
        Ok(value.to_string())
    } else {
        Err(format!(
            "`accent = \"{value}\"` under [tool.spidder] is not a colour: use a Tailwind colour such as \
             \"blue-600\", or a CSS colour such as \"#2563eb\""
        ))
    }
}

/// Write `out`, the CSS for every Tailwind class in `bundles`.
pub fn build_css(bundles: &[PathBuf], out: &Path) -> Result<(), String> {
    match std::env::var_os("SPIDDER_TAILWIND").map(PathBuf::from) {
        None => inside::build_css(bundles, out, &theme()?),
        Some(program) if program.is_file() => run(&program, bundles, out),
        Some(program) => Err(format!("SPIDDER_TAILWIND is set to {}, which is not a file", program.display())),
    }
}

/// The same with `tailwind`, a Tailwind program of the user's own.
fn run(tailwind: &Path, bundles: &[PathBuf], out: &Path) -> Result<(), String> {
    let mut sources = String::new();
    for bundle in bundles {
        let bundle = std::fs::canonicalize(bundle).map_err(|err| format!("cannot read the bundle: {err}"))?;
        let source = bundle.to_string_lossy().replace('\\', "/").replace('"', "\\\"");
        sources.push_str(&format!("@source \"{source}\";\n"));
    }

    // `source(none)` stops Tailwind scanning the whole folder: the bundle,
    // and the pages' files of a split one, hold every class the app can
    // use, the library's included.
    let input = std::env::temp_dir().join(format!("spidder-tailwind-{}.css", std::process::id()));
    std::fs::write(&input, format!("@import \"tailwindcss\" source(none);\n{sources}{}", theme()?))
        .map_err(|err| format!("cannot write {}: {err}", input.display()))?;

    let result = Command::new(tailwind)
        .arg("--input")
        .arg(&input)
        .arg("--output")
        .arg(out)
        .arg("--minify")
        .output();
    let _ = std::fs::remove_file(&input);
    let output = result.map_err(|err| format!("cannot run Tailwind ({}): {err}", tailwind.display()))?;
    if !output.status.success() {
        return Err(format!(
            "Tailwind failed:\n{}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{accent_color, theme_with};

    #[test]
    fn a_dark_page_has_its_own_accent_unless_one_is_set() {
        // The default: near-white on a dark page, after the light one.
        let default = theme_with(None).unwrap();
        let dark = default.find("[data-theme=dark] {\n  --color-accent: oklch(98.5% 0 0);").expect("a dark accent");
        assert!(default.find("--color-accent: oklch(21% 0.006 285.885);").unwrap() < dark, "{default}");
        // A set accent is the same colour in both, and comes last, so it wins.
        let blue = theme_with(Some("blue-600")).unwrap();
        assert!(blue.ends_with(
            "@theme {\n  --color-accent: var(--color-blue-600);\n}\n\
             [data-theme=dark] {\n  --color-accent: var(--color-blue-600);\n  --color-accent-contrast: white;\n}\n"
        ), "{blue}");
        assert!(theme_with(Some("not a colour;")).is_err());
    }

    #[test]
    fn an_accent_is_a_tailwind_colour_or_a_css_colour() {
        assert_eq!(accent_color("blue-600").unwrap(), "var(--color-blue-600)");
        assert_eq!(accent_color("#2563eb").unwrap(), "#2563eb");
        assert_eq!(accent_color("oklch(55% 0.2 260)").unwrap(), "oklch(55% 0.2 260)");
        for bad in ["", "red; } body { display: none", "url(x)\"", "blue-650{"] {
            assert!(accent_color(bad).is_err(), "{bad:?} is refused");
        }
    }
}
