//! Tailwind for production builds, with nothing to install.
//!
//! `spidder dev` serves Tailwind's in-browser compiler, shipped inside
//! spidder ([`BROWSER_JS`]), which suits development and needs no network. A production build instead needs a CSS file made ahead of
//! time, holding only the classes the app uses. Tailwind's own standalone
//! program makes it: one file per platform, no Node needed.
//!
//! The first `spidder build` downloads that program for this platform, at
//! the version pinned below, checks it against the SHA-256 Tailwind
//! publishes, and keeps it in a cache folder. Later builds reuse it, offline.
//! A download that does not match the checksum is deleted, never run. Each
//! build downloads to a file of its own, so several first builds can run at
//! once.
//!
//! `SPIDDER_TAILWIND=/path/to/tailwindcss` uses a copy you already have, and
//! `SPIDDER_CACHE_DIR` moves the cache.
//!
//! Built with the `tailwind-inside` feature, spidder makes the CSS itself and
//! downloads nothing (see `tailwind/inside.rs`), unless `SPIDDER_TAILWIND` is set. The
//! packages people install don't have that feature yet.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use sha2::{Digest, Sha256};

#[cfg(feature = "tailwind-inside")]
mod inside;

/// The Tailwind version every build uses, so builds are repeatable.
pub const VERSION: &str = "4.3.5";

/// How long after its last write a partial download counts as left behind.
const STALE: Duration = Duration::from_secs(24 * 60 * 60);

/// Tailwind's in-browser compiler at [`VERSION`] (`@tailwindcss/browser`,
/// MIT), which `spidder dev` serves so its page works offline. See
/// `vendor/README.md` for where it comes from and how to update it.
pub const BROWSER_JS: &str = include_str!("../../vendor/tailwindcss-browser.js");

/// Tailwind's standalone builds: (OS, CPU, musl libc, file name, SHA-256).
/// The checksums are Tailwind's own, from the v4.3.5 release's
/// `sha256sums.txt`, checked against the GitHub release's asset digests.
const BUILDS: &[(&str, &str, bool, &str, &str)] = &[
    ("linux", "x86_64", false, "tailwindcss-linux-x64", "e47695cee3f0d90623a91f3939b08bdee610eb5ad99340adff9d4145b284d6cc"),
    ("linux", "x86_64", true, "tailwindcss-linux-x64-musl", "bb050edd13f15006d872a9bb1772b908618a8df6806d30bf095cba26a09e640b"),
    ("linux", "aarch64", false, "tailwindcss-linux-arm64", "ffcd0d21dbd7c605dc12743ff0c0b47debc963c86b399674084c1c8f2c96ecad"),
    ("linux", "aarch64", true, "tailwindcss-linux-arm64-musl", "564dad3028c029b0c69042c66a7a79873ed7289b73fcb7b37973fbf79cb9a32f"),
    ("macos", "aarch64", false, "tailwindcss-macos-arm64", "f3f4f5d1727e2b693b8f1c9a1492b5dd87008c86ea286bee1589cb458e6235fc"),
    ("macos", "x86_64", false, "tailwindcss-macos-x64", "a63702686a3ed048b3135d84a73be49ea9d47f880c9b20e54b3ef60934ad8cdf"),
    ("windows", "x86_64", false, "tailwindcss-windows-x64.exe", "2803583268c53f4713e89943e211081fddb186c0a4a7d07b5c342c6ae853ec95"),
];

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

/// Write `out`, the CSS for every Tailwind class in `bundle`.
pub fn build_css(bundles: &[PathBuf], out: &Path) -> Result<(), String> {
    #[cfg(feature = "tailwind-inside")]
    if std::env::var_os("SPIDDER_TAILWIND").is_none() {
        return inside::build_css(bundles, out, &theme()?);
    }
    let tailwind = program()?;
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

    let result = Command::new(&tailwind)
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

/// The Tailwind program to run: the user's own, or the cached download.
fn program() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("SPIDDER_TAILWIND") {
        let path = PathBuf::from(path);
        return if path.is_file() {
            Ok(path)
        } else {
            Err(format!("SPIDDER_TAILWIND is set to {}, which is not a file", path.display()))
        };
    }

    let (name, sha256) = this_platform()?;
    let cache = cache_dir()?.join(format!("tailwind-{VERSION}"));
    let path = cache.join(name);
    remove_stale_partials(&cache);
    if path.is_file() {
        return Ok(path);
    }
    std::fs::create_dir_all(&cache).map_err(|err| format!("cannot create {}: {err}", cache.display()))?;
    download(name, sha256, &path)?;
    Ok(path)
}

/// This platform's file name and checksum.
fn this_platform() -> Result<(&'static str, &'static str), String> {
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    let musl = cfg!(target_env = "musl");
    BUILDS
        .iter()
        .find(|(build_os, build_arch, build_musl, _, _)| {
            *build_os == os && *build_arch == arch && *build_musl == musl
        })
        .map(|(_, _, _, name, sha256)| (*name, *sha256))
        .ok_or_else(|| {
            format!(
                "Tailwind has no standalone build for {os}/{arch}. Install Tailwind yourself \
                 and set SPIDDER_TAILWIND to it, or build with --no-css"
            )
        })
}

/// Where downloads are kept: `SPIDDER_CACHE_DIR`, else the platform's
/// cache folder.
fn cache_dir() -> Result<PathBuf, String> {
    if let Some(dir) = std::env::var_os("SPIDDER_CACHE_DIR") {
        return Ok(PathBuf::from(dir));
    }
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    let base = match std::env::consts::OS {
        "windows" => std::env::var_os("LOCALAPPDATA").map(PathBuf::from),
        "macos" => home().map(|home| home.join("Library/Caches")),
        _ => std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).or_else(|| home().map(|h| h.join(".cache"))),
    };
    base.map(|base| base.join("spidder"))
        .ok_or_else(|| "cannot find a cache folder; set SPIDDER_CACHE_DIR".to_string())
}

/// Download Tailwind with `curl`, keeping it only if the checksum matches.
fn download(name: &str, expected: &str, path: &Path) -> Result<(), String> {
    let url = format!("https://github.com/tailwindlabs/tailwindcss/releases/download/v{VERSION}/{name}");
    eprintln!("Downloading Tailwind {VERSION} ({name}, about 100 MB). This happens once; later builds reuse it.");
    install(path, expected, |partial| {
        let status = Command::new("curl")
            .args(["--fail", "--location", "--silent", "--show-error", "--retry", "2", "--output"])
            .arg(partial)
            .arg(&url)
            .status()
            .map_err(|err| {
                format!(
                    "cannot run curl to download Tailwind ({err}). Install curl, or install \
                     Tailwind yourself and set SPIDDER_TAILWIND to it"
                )
            })?;
        if !status.success() {
            return Err(format!(
                "downloading {url} failed. Check the connection; or set SPIDDER_TAILWIND to a Tailwind \
                 program you have (behind a firewall, say); or build with --no-css"
            ));
        }
        Ok(())
    })
}

/// Keep what `fetch` writes as `path` only if its SHA-256 is `expected`. It
/// is written, checked and made executable in a file no other build writes
/// to, so what is put in place is what was checked. After any failure that
/// file is deleted, so it can never be run.
fn install(path: &Path, expected: &str, fetch: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    let partial = new_partial(path)?;
    let installed = match fetch(&partial).and_then(|()| check(&partial, expected)) {
        Ok(()) => match std::fs::rename(&partial, path) {
            Ok(()) => return Ok(()),
            // Another build was first, and may be running it: Windows does
            // not replace a program that runs.
            Err(_) if path.is_file() => Ok(()),
            Err(err) => Err(format!("cannot save Tailwind: {err}")),
        },
        Err(why) => Err(why),
    };
    let _ = std::fs::remove_file(&partial);
    installed
}

/// A new, empty file beside `path`, for this build alone. The process id is
/// not enough: builds in two containers that share a cache folder can have
/// the same one, and so can a build that was stopped and left its file.
fn new_partial(path: &Path) -> Result<PathBuf, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let mut n = 0;
    loop {
        let partial = path.with_file_name(format!(".{name}.{}-{n}.part", std::process::id()));
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&partial) {
            Ok(_) => return Ok(partial),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(err) => return Err(format!("cannot create {}: {err}", partial.display())),
        }
    }
}

/// Remove the downloads of builds that were stopped before they could, as by
/// Ctrl+C: those nothing has written to for a day.
fn remove_stale_partials(cache: &Path) {
    let Ok(entries) = std::fs::read_dir(cache) else { return };
    for entry in entries.flatten() {
        let written = entry.metadata().and_then(|metadata| metadata.modified());
        let age = written.ok().and_then(|at| at.elapsed().ok()).unwrap_or_default();
        if entry.file_name().to_string_lossy().ends_with(".part") && age > STALE {
            let _ = std::fs::remove_file(entry.path());
        }
    }
}

/// Make a downloaded file executable, if its SHA-256 is `expected`.
fn check(partial: &Path, expected: &str) -> Result<(), String> {
    let actual = sha256_of(partial)?;
    if actual != expected {
        return Err(format!(
            "the downloaded Tailwind does not match its published checksum, so it was deleted \
             and not run (expected {expected}, got {actual})"
        ));
    }
    make_executable(partial)
}

fn sha256_of(path: &Path) -> Result<String, String> {
    let mut file = std::fs::File::open(path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let read = file.read(&mut buffer).map_err(|err| format!("cannot read {}: {err}", path.display()))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize().iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(unix)]
fn make_executable(path: &Path) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755))
        .map_err(|err| format!("cannot make Tailwind executable: {err}"))
}

#[cfg(not(unix))]
fn make_executable(_: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};
    use std::sync::Barrier;
    use std::time::SystemTime;

    use super::{accent_color, install, new_partial, remove_stale_partials, sha256_of, theme_with, BUILDS, STALE};

    const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    /// A new, empty cache folder for one test.
    fn cache(test: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("spidder-install-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// The names of the files in a folder, in order.
    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> =
            std::fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }

    fn write(path: &Path, contents: &str) -> Result<(), String> {
        std::fs::write(path, contents).map_err(|err| err.to_string())
    }

    #[test]
    fn a_download_is_kept_only_with_the_right_checksum() {
        let dir = cache("checksum");
        let path = dir.join("tw");

        let err = install(&path, ABC, |partial| write(partial, "not tailwind")).expect_err("checksum differs");
        assert!(err.contains("does not match its published checksum"), "{err}");
        assert!(files(&dir).is_empty(), "nothing is kept to run: {:?}", files(&dir));

        install(&path, ABC, |partial| write(partial, "abc")).expect("checksum matches");
        assert_eq!(files(&dir), ["tw"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_download_that_fails_leaves_nothing_behind() {
        let dir = cache("failure");
        let path = dir.join("tw");

        // curl stopped half way.
        let err = install(&path, ABC, |partial| write(partial, "ab").and(Err("no network".to_string())));
        assert_eq!(err.unwrap_err(), "no network");
        assert!(files(&dir).is_empty(), "{:?}", files(&dir));

        // The file cannot be put in place: a folder is there.
        std::fs::create_dir_all(path.join("folder")).unwrap();
        let err = install(&path, ABC, |partial| write(partial, "abc")).expect_err("a folder is in the way");
        assert!(err.starts_with("cannot save Tailwind: "), "{err}");
        assert_eq!(files(&dir), ["tw"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn first_builds_at_the_same_time_all_succeed() {
        let dir = cache("together");
        let path = dir.join("tw");
        // Each has written half before any writes the rest, and all have
        // written it before any checks it.
        let together = Barrier::new(4);
        let download = |partial: &Path| {
            let half = write(partial, "ab");
            together.wait();
            let whole = half.and_then(|()| {
                let mut file = std::fs::OpenOptions::new().append(true).open(partial).map_err(|err| err.to_string())?;
                std::io::Write::write_all(&mut file, b"c").map_err(|err| err.to_string())
            });
            together.wait();
            whole
        };
        let results: Vec<Result<(), String>> = std::thread::scope(|scope| {
            let builds: Vec<_> = (0..4).map(|_| scope.spawn(|| install(&path, ABC, download))).collect();
            builds.into_iter().map(|build| build.join().unwrap()).collect()
        });
        assert_eq!(results, [Ok(()), Ok(()), Ok(()), Ok(())]);
        assert_eq!(files(&dir), ["tw"]);
        assert_eq!(sha256_of(&path).unwrap(), ABC);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_stopped_download_is_not_in_the_way_and_goes_after_a_day() {
        let dir = cache("stopped");
        let path = dir.join("tw");
        let left = new_partial(&path).unwrap();
        let name = left.file_name().unwrap().to_str().unwrap();

        // It may be another build's, still being written.
        install(&path, ABC, |partial| write(partial, "abc")).expect("another name is free");
        remove_stale_partials(&dir);
        assert_eq!(files(&dir), [name, "tw"]);

        let old = SystemTime::now() - STALE * 2;
        for file in [&left, &path] {
            std::fs::OpenOptions::new().write(true).open(file).unwrap().set_modified(old).unwrap();
        }
        remove_stale_partials(&dir);
        assert_eq!(files(&dir), ["tw"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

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

    #[test]
    fn checksums_are_well_formed() {
        for (_, _, _, name, sha256) in BUILDS {
            assert_eq!(sha256.len(), 64, "{name}");
            assert!(sha256.chars().all(|c| c.is_ascii_hexdigit()), "{name}");
        }
    }

    #[test]
    fn sha256_matches_a_known_value() {
        let path = std::env::temp_dir().join(format!("spidder-sha-{}", std::process::id()));
        std::fs::write(&path, b"abc").unwrap();
        let digest = sha256_of(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        // FIPS 180-2's test vector for "abc".
        assert_eq!(digest, ABC);
    }
}
