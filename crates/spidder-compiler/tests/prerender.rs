//! Each page's HTML, made in a browser by `spidder build`: by default when a
//! browser is found, always with `--prerender`, never with `--no-prerender`.
//!
//! Most builds need a browser on this machine (CI's has Chrome). Without
//! one, they say so and pass.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn spidder(dir: &Path, args: &[&str]) -> Output {
    spidder_with(dir, args, &[])
}

fn spidder_with(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spidder"))
        .args(args)
        .current_dir(dir)
        .env("NO_COLOR", "1")
        .envs(env.iter().copied())
        .output()
        .expect("run spidder")
}

/// A project for one test: `files` written in a new, empty folder.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-prerender-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, contents) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }
    dir
}

/// Whether a browser `spidder build --prerender` can use is installed.
fn browser() -> bool {
    let on_path = |name: &str| {
        std::env::var_os("PATH")
            .is_some_and(|path| std::env::split_paths(&path).any(|folder| folder.join(name).is_file()))
    };
    let found = std::env::var_os("SPIDDER_BROWSER").is_some()
        || ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "microsoft-edge", "firefox"]
            .iter()
            .any(|name| on_path(name))
        || Path::new("/Applications/Google Chrome.app").exists();
    if !found {
        eprintln!("no browser installed: skipped");
    }
    found
}

const PAGES: &str = r#"from spidder import component, div, h1, p, a, nav, state, Router


@component
def Home():
    return h1("Welcome")


@component
def About():
    count, set_count = state(3)
    return div(h1("About us"), p(f"{count} people"))


@component
def Person(id: str):
    return h1(f"Person {id}")


@component
def App():
    return div(
        nav(a("Home", href="/"), a("About", href="/about")),
        Router({"/": Home, "/about": About, "/people/<id>": Person}),
    )
"#;

#[test]
fn each_page_without_params_gets_its_html() {
    if !browser() {
        return;
    }
    let dir = project("pages", &[("app.py", PAGES)]);
    let output = spidder(&dir, &["build", "app.py", "--no-css", "--prerender", "--host", "netlify"]);
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{out}{}", String::from_utf8_lossy(&output.stderr));
    assert!(out.contains("about/index.html (the HTML of /about, made in "), "{out}");

    let about = std::fs::read_to_string(dir.join("dist/about/index.html")).unwrap();
    assert!(about.contains(r#"<div id="app" data-prerendered="/about">"#), "{about}");
    assert!(about.contains("<h1>About us</h1><p>3 people</p>"), "{about}");
    // When the script loads, the app is built in place of the HTML.
    assert!(about.contains(r#"{ textContent: "" }"#), "{about}");

    let home = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(home.contains("<h1>Welcome</h1>"), "{home}");
    // A page with a param has no file: the host shows index.html for it,
    // whose guard empties the home page's HTML at any other path.
    assert!(home.contains(r#"data-prerendered="/""#) && home.contains("app.replaceChildren()"), "{home}");
    assert!(!dir.join("dist/people").exists());
    // The host's rule is still written.
    assert!(dir.join("dist/_redirects").is_file());
}

#[test]
fn a_page_keeps_the_title_it_gives_itself() {
    if !browser() {
        return;
    }
    let source = r#"from spidder import component, div, h1, page_title, Router


@component
def Home():
    return h1("Welcome")


@component
def Reports():
    page_title("Reports & sums")
    return h1("Reports")


@component
def App():
    return div(Router({"/": Home, "/reports": Reports}))
"#;
    let pyproject = "[project]\nname = \"x\"\n\n[tool.spidder]\ntitle = \"Orbit\"\n";
    let dir = project("titles", &[("app.py", source), ("pyproject.toml", pyproject)]);
    let output = spidder(&dir, &["build", "app.py", "--no-css", "--prerender"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));

    // A page that names itself has its name in its HTML, for search
    // results and link previews; one that doesn't keeps the project's.
    let reports = std::fs::read_to_string(dir.join("dist/reports/index.html")).unwrap();
    let home = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(reports.contains("<title>Reports &amp; sums</title>"), "{reports}");
    assert!(reports.contains(r#"<meta property="og:title" content="Reports &amp; sums" />"#), "{reports}");
    // The project's title is kept for the runtime to put back when the
    // page's own leaves (tests/prerender-titles.mjs), and only there,
    // beside the key the theme script keeps a visitor's choice under, which
    // every page of the app shares.
    assert!(reports.contains(r#"<meta name="spidder-title" content="Orbit" />"#), "{reports}");
    assert_eq!(reports.matches("Orbit").count() - reports.matches("\"spidder-theme:Orbit\"").count(), 1, "{reports}");
    assert!(home.contains("\"spidder-theme:Orbit\""), "{home}");
    assert!(home.contains("<title>Orbit</title>"), "{home}");
    assert!(!home.contains(r#"<meta name="spidder-title""#), "{home}");
}

#[test]
fn an_app_without_pages_is_one_page_wherever_it_is() {
    if !browser() {
        return;
    }
    let source = "from spidder import component, h1\n\n\n@component\ndef App():\n    return h1(\"Just one\")\n";
    let dir = project("one", &[("app.py", source)]);
    let output = spidder(&dir, &["build", "app.py", "--no-css", "--prerender"]);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let page = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(page.contains(r#"<div id="app"><h1>Just one</h1></div>"#), "{page}");
    assert!(!page.contains("replaceChildren"), "{page}");
}

#[test]
fn by_default_each_page_is_made_and_the_build_says_what_it_took() {
    if !browser() {
        return;
    }
    let dir = project("default", &[("app.py", PAGES)]);
    let output = spidder(&dir, &["build", "app.py", "--no-css"]);
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{out}{}", String::from_utf8_lossy(&output.stderr));
    assert!(std::fs::read_to_string(dir.join("dist/about/index.html")).unwrap().contains("<h1>About us</h1>"));
    // One line says what it cost, and how to stop it.
    let took: Vec<&str> = out.lines().filter(|line| line.contains("making the pages' HTML in ")).collect();
    assert_eq!(took.len(), 1, "{out}");
    assert!(took[0].contains(" s (up to 60 s for a slow page; --no-prerender skips it)"), "{out}");
}

#[test]
fn by_default_without_a_browser_the_build_says_so_in_one_line_and_goes_on() {
    let dir = project("nobrowser", &[("app.py", PAGES)]);
    for command in [&["build", "app.py", "--no-css"][..], &["deploy", "app.py", "--no-css", "--host", "netlify", "--dry-run"][..]] {
        let output = spidder_with(&dir, command, &[("SPIDDER_BROWSER", "/nonexistent/chrome")]);
        let out = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success(), "{command:?}: {out}{}", String::from_utf8_lossy(&output.stderr));
        let said: Vec<&str> = out.lines().filter(|line| line.contains("pages have no HTML of their own")).collect();
        assert_eq!(said.len(), 1, "{command:?}: {out}");
        assert!(said[0].contains("SPIDDER_BROWSER names /nonexistent/chrome, which is not a file"), "{out}");
        assert!(said[0].contains("--no-prerender or prerender = false stops trying"), "{out}");
        // The build is as it was before pages were made by default.
        let page = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
        assert!(page.contains(r#"<div id="app"></div>"#) && !page.contains("keepTyped"), "{page}");
        assert!(!dir.join("dist/about").exists());
    }
}

#[test]
fn a_browser_that_quits_at_once_is_noticed_at_once() {
    use std::os::unix::fs::PermissionsExt;
    let dir = project("quits", &[("app.py", PAGES), ("browser.sh", "#!/bin/sh\nexit 1\n")]);
    let program = dir.join("browser.sh");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    let program = program.display().to_string();

    // Not waited for until the 60 s limit: one line, and the build goes on.
    let started = std::time::Instant::now();
    let output = spidder_with(&dir, &["build", "app.py", "--no-css"], &[("SPIDDER_BROWSER", &program)]);
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{out}{}", String::from_utf8_lossy(&output.stderr));
    assert!(started.elapsed() < std::time::Duration::from_secs(20), "took {:?}", started.elapsed());
    let said: Vec<&str> = out.lines().filter(|line| line.contains("pages have no HTML of their own")).collect();
    assert_eq!(said.len(), 1, "{out}");
    // Named by the program that was set, not as Chrome.
    assert!(said[0].contains(&format!("{program} quit before making any page")), "{out}");
    assert!(!out.contains("Chrome") && !out.contains("took"), "{out}");
    assert!(!dir.join("dist/about").exists());

    // Asked for, it fails the build.
    let output = spidder_with(&dir, &["build", "app.py", "--no-css", "--prerender"], &[("SPIDDER_BROWSER", &program)]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("quit before making any page"));
}

#[test]
fn a_setting_neither_true_nor_false_is_warned_about() {
    let dir = project("typo", &[("app.py", PAGES), ("pyproject.toml", "[tool.spidder]\nprerender = \"yes\"\n")]);
    let output = spidder_with(&dir, &["build", "app.py", "--no-css"], &[("SPIDDER_BROWSER", "/nonexistent/chrome")]);
    assert!(output.status.success());
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains(r#"warning: prerender = "yes" under [tool.spidder] is neither true nor false"#), "{err}");
}

#[test]
fn asked_for_without_a_browser_the_build_fails() {
    let dir = project("required", &[("app.py", PAGES)]);
    let output = spidder_with(&dir, &["build", "app.py", "--no-css", "--prerender"], &[("SPIDDER_BROWSER", "/nonexistent/chrome")]);
    assert!(!output.status.success());
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("--prerender runs the app in a browser: SPIDDER_BROWSER names /nonexistent/chrome"), "{err}");
    // So does `prerender = true`.
    std::fs::write(dir.join("pyproject.toml"), "[tool.spidder]\nprerender = true\n").unwrap();
    let output = spidder_with(&dir, &["build", "app.py", "--no-css"], &[("SPIDDER_BROWSER", "/nonexistent/chrome")]);
    assert!(!output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
}

#[test]
fn turned_off_the_page_is_empty_as_before() {
    let dir = project("off", &[("app.py", PAGES)]);
    let output = spidder(&dir, &["build", "app.py", "--no-css", "--no-prerender"]);
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(!out.contains("HTML"), "{out}");
    let page = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(page.contains(r#"<div id="app"></div>"#), "{page}");
    assert!(!dir.join("dist/about").exists());
    // So does `prerender = false`; `--prerender` still wins over it.
    std::fs::write(dir.join("pyproject.toml"), "[tool.spidder]\nprerender = false\n").unwrap();
    let output = spidder(&dir, &["build", "app.py", "--no-css"]);
    assert!(output.status.success());
    assert!(!dir.join("dist/about").exists());
    if browser() {
        let output = spidder(&dir, &["build", "app.py", "--no-css", "--prerender"]);
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        assert!(dir.join("dist/about/index.html").is_file());
    }
}

#[test]
fn a_page_that_asks_its_backend_gets_no_html() {
    if !browser() {
        return;
    }
    let source = r#"from spidder import component, div, h1, p, fetch, Router


@component
def Home():
    return h1("Welcome")


@component
def Team():
    team, loading, error = fetch("/api/team")
    return div(h1("Team"), p("Loading" if loading else f"{len(team)} people"))


@component
def App():
    return Router({"/": Home, "/team": Team})
"#;
    let dir = project("backend", &[("app.py", source)]);
    let output = spidder(&dir, &["build", "app.py", "--no-css", "--prerender"]);
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{out}{}", String::from_utf8_lossy(&output.stderr));
    assert!(out.contains("/team asked for something that is not in the build"), "{out}");
    assert!(!dir.join("dist/team").exists());
    assert!(std::fs::read_to_string(dir.join("dist/index.html")).unwrap().contains("<h1>Welcome</h1>"));
}
