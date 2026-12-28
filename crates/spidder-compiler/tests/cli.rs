//! The `spidder` command: new, build, and the old one-file form.
//!
//! Many of these tests put a stand-in for Tailwind's program in
//! `SPIDDER_TAILWIND`: a script that records its input and writes a CSS file.
//! The CSS spidder makes itself is compared with Tailwind's by
//! tests/tailwind.mjs.
#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Builds make each page's HTML when they find a browser; these tests are
/// about the rest of a build (tests/prerender.rs is about that), so they
/// name one that isn't there, and every build goes on without it.
const NO_BROWSER: &str = "/nonexistent/browser";

fn spidder(dir: &Path, args: &[&str], tailwind: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_spidder"));
    command.args(args).current_dir(dir).env_remove("SPIDDER_TAILWIND").env("SPIDDER_BROWSER", NO_BROWSER);
    if let Some(tailwind) = tailwind {
        command.env("SPIDDER_TAILWIND", tailwind);
    }
    command.output().expect("run spidder")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

/// A folder for one test, emptied first.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-cli-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A stand-in Tailwind: copies its `--input` file beside the output (so the
/// test can read what spidder asked for) and writes a small stylesheet.
fn fake_tailwind(dir: &Path) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join("fake-tailwind");
    std::fs::write(
        &path,
        "#!/bin/sh\nwhile [ $# -gt 0 ]; do case \"$1\" in --input) in=\"$2\"; shift;; --output) out=\"$2\"; shift;; esac; shift; done\ncp \"$in\" \"$out.input\"\necho '.fake{color:red}' > \"$out\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// `spidder agents` in a project made before it: the guide goes in, and what
/// was there stays.
#[test]
fn agents_adds_the_guide_and_keeps_the_rest() {
    let dir = folder("agents");
    let none = spidder(&dir, &["agents"], None);
    assert!(!none.status.success() && text(&none.stderr).contains("there is no app here"), "{}", text(&none.stderr));
    assert!(!dir.join("AGENTS.md").exists());

    std::fs::write(dir.join("app.py"), "").unwrap();
    std::fs::write(dir.join("AGENTS.md"), "# Our rules\n\nUse tabs.\n").unwrap();
    let first = spidder(&dir, &["agents"], None);
    assert_eq!(text(&first.stdout), "Updated AGENTS.md\nWrote CLAUDE.md\n", "{}", text(&first.stderr));
    let guide = std::fs::read_to_string(dir.join("AGENTS.md")).unwrap();
    assert!(guide.starts_with("# Our rules\n\nUse tabs.\n") && guide.contains("spidder docs"), "{guide}");
    assert_eq!(std::fs::read_to_string(dir.join("CLAUDE.md")).unwrap(), "@AGENTS.md\n");

    let again = spidder(&dir, &["agents"], None);
    assert_eq!(text(&again.stdout), "AGENTS.md is up to date\nCLAUDE.md is up to date\n");
    assert_eq!(std::fs::read_to_string(dir.join("AGENTS.md")).unwrap(), guide);
}

/// People link one file to the other: the guide is then in both already.
#[cfg(unix)]
#[test]
fn agents_leaves_a_claude_md_that_is_agents_md() {
    let dir = folder("agents-link");
    std::fs::write(dir.join("app.py"), "").unwrap();
    std::fs::write(dir.join("AGENTS.md"), "").unwrap();
    std::os::unix::fs::symlink("AGENTS.md", dir.join("CLAUDE.md")).unwrap();
    let made = spidder(&dir, &["agents"], None);
    assert_eq!(text(&made.stdout), "Updated AGENTS.md\n", "{}", text(&made.stderr));
    assert!(!std::fs::read_to_string(dir.join("AGENTS.md")).unwrap().contains("@AGENTS.md"));
}

#[test]
fn new_makes_a_project_that_builds() {
    let dir = folder("new");
    let made = spidder(&dir, &["new", "my app"], None);
    assert!(made.status.success(), "{}", text(&made.stderr));
    assert!(text(&made.stdout).contains("cd my app"), "{}", text(&made.stdout));
    let project = dir.join("my app");
    for file in
        ["app.py", "components/counter.py", "tests/test_counter.py", "pyproject.toml", ".gitignore", "public/spidder-logo.svg", "AGENTS.md"]
    {
        assert!(project.join(file).is_file(), "{file} is created");
    }
    assert_eq!(std::fs::read_to_string(project.join("CLAUDE.md")).unwrap(), "@AGENTS.md\n");
    let pyproject = std::fs::read_to_string(project.join("pyproject.toml")).unwrap();
    assert!(pyproject.contains("name = \"my-app\""), "{pyproject}");
    // The build, caches and a virtual environment in the project stay out of git.
    let gitignore = std::fs::read_to_string(project.join(".gitignore")).unwrap();
    assert_eq!(gitignore.lines().collect::<Vec<_>>(), ["dist/", "__pycache__/", ".venv/"], "{gitignore}");

    // Inside it, `spidder build` needs no arguments: the entry comes from
    // pyproject.toml.
    std::fs::write(project.join("public/.gitkeep"), "").unwrap();
    let tailwind = fake_tailwind(&dir);
    let built = spidder(&project, &["build"], Some(&tailwind));
    assert!(built.status.success(), "{}", text(&built.stderr));
    let dist = project.join("dist");
    for file in ["index.html", "app.js", "styles.css", "spidder-logo.svg"] {
        assert!(dist.join(file).is_file(), "dist/{file} is written");
    }
    assert!(!dist.join(".gitkeep").exists(), "hidden files are not copied");

    // The welcome page is small: its stylesheet and code are written into it.
    let index = std::fs::read_to_string(dist.join("index.html")).unwrap();
    assert!(index.contains("<style>\n.fake{color:red}"), "{index}");
    assert!(index.contains("const { mount, App } = await (async()=>{"), "{index}");
    assert!(!index.contains("./styles.css") && !index.contains("./app.js"), "{index}");
    assert!(!index.contains("cdn.tailwindcss.com"), "production does not use the CDN");

    // Tailwind is pointed at the bundle only.
    let input = std::fs::read_to_string(dist.join("styles.css.input")).unwrap();
    assert!(input.contains(r#"@import "tailwindcss" source(none);"#), "{input}");
    assert!(input.contains("@source \"") && input.contains("/dist/app.js\";"), "{input}");
    // spidder.ui's animations, the same theme the dev page has.
    assert!(input.contains("@keyframes spidder-beam") && input.contains("@property --spidder-angle"), "{input}");

    // The bundle holds the welcome page's classes, for Tailwind to find.
    let bundle = std::fs::read_to_string(dist.join("app.js")).unwrap();
    assert!(bundle.contains("bg-[#0B0B0D]"), "the page's classes are in the bundle");

    // And spidder.ui's, once the app uses it.
    let app = "from spidder import component\nfrom spidder.ui import Button\n\n\n@component\ndef App():\n    return Button(\"Save\")\n";
    std::fs::write(project.join("app.py"), app).unwrap();
    let built = spidder(&project, &["build"], Some(&tailwind));
    assert!(built.status.success(), "{}", text(&built.stderr));
    let bundle = std::fs::read_to_string(dist.join("app.js")).unwrap();
    assert!(bundle.contains("bg-accent bg-linear-to-b"), "Button's classes are in the bundle");
}

#[test]
fn new_refuses_a_folder_that_has_files() {
    let dir = folder("taken");
    std::fs::create_dir_all(dir.join("app")).unwrap();
    std::fs::write(dir.join("app/keep.txt"), "mine").unwrap();
    let made = spidder(&dir, &["new", "app"], None);
    assert!(!made.status.success());
    assert!(text(&made.stderr).contains("already exists and is not empty"), "{}", text(&made.stderr));
    assert_eq!(std::fs::read_to_string(dir.join("app/keep.txt")).unwrap(), "mine");
}

#[test]
fn a_small_page_holds_its_styles_and_code() {
    let dir = folder("inline");
    std::fs::write(dir.join("app.py"), "@component\ndef App():\n    return p(\"hi\", className=\"text-sm\")\n").unwrap();
    let tailwind = fake_tailwind(&dir);
    let built = spidder(&dir, &["build", "--no-prerender"], Some(&tailwind));
    assert!(built.status.success(), "{}", text(&built.stderr));
    let said = text(&built.stdout);
    assert!(said.contains("styles.css and app.js written into 1 page, which stay under 14 KB gzipped"), "{said}");
    let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(index.contains("<style>\n.fake{color:red}\n</style>"), "{index}");
    assert!(index.contains("const { mount, App } = await (async()=>{") && index.contains("mount(App, document.getElementById(\"app\"));"), "{index}");
    assert!(!index.contains("styles.css") && !index.contains("app.js"), "{index}");
    // The files are still written, for anything that names them.
    assert!(dir.join("dist/app.js").is_file() && dir.join("dist/styles.css").is_file());

    // --no-inline, or inline = false, keeps them apart.
    for (args, pyproject) in [(vec!["build", "--no-prerender", "--no-inline"], None), (vec!["build", "--no-prerender"], Some("[tool.spidder]\ninline = false\n"))] {
        if let Some(settings) = pyproject {
            std::fs::write(dir.join("pyproject.toml"), format!("[project]\nname = \"x\"\n\n{settings}")).unwrap();
        }
        let built = spidder(&dir, &args, Some(&tailwind));
        assert!(built.status.success(), "{}", text(&built.stderr));
        assert!(!text(&built.stdout).contains("written into"), "{}", text(&built.stdout));
        let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
        assert!(index.contains(r#"<link rel="stylesheet" href="./styles.css" />"#), "{args:?}: {index}");
        assert!(index.contains(r#"import { mount, App } from "./app.js";"#), "{args:?}: {index}");
    }
    std::fs::remove_file(dir.join("pyproject.toml")).unwrap();

    // A source map names the bundle by its path, so the bundle stays apart; the styles go in.
    let built = spidder(&dir, &["build", "--no-prerender", "--source-map"], Some(&tailwind));
    assert!(built.status.success(), "{}", text(&built.stderr));
    let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(index.contains(r#"import { mount, App } from "./app.js";"#) && !index.contains("./styles.css"), "{index}");
    assert!(text(&built.stdout).contains("styles.css written into 1 page"), "{}", text(&built.stdout));
}

#[test]
fn build_without_css() {
    let dir = folder("nocss");
    std::fs::write(dir.join("app.py"), "@component\ndef App():\n    return p(\"hi\")\n").unwrap();
    let built = spidder(&dir, &["build", "--no-css"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    assert!(!dir.join("dist/styles.css").exists());
    let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(!index.contains("stylesheet"), "{index}");
}

#[test]
fn an_app_with_pages_loads_from_the_root_and_has_a_404_page() {
    let dir = folder("pages");
    std::fs::write(
        dir.join("app.py"),
        "@component\ndef Home():\n    return p(\"home\")\n\n\
         @component\ndef App():\n    return div(Router({\"/\": Home}))\n",
    )
    .unwrap();
    let built = spidder(&dir, &["build", "--no-css", "--no-inline"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(index.contains("from \"/app.js\""), "{index}");
    let not_found = std::fs::read_to_string(dir.join("dist/404.html")).unwrap();
    assert_eq!(index, not_found);
}

/// An app with one page, `Home`, in its own folder.
fn app_with_pages(name: &str) -> PathBuf {
    let dir = folder(name);
    std::fs::write(
        dir.join("app.py"),
        "@component\ndef Home():\n    return p(\"home\")\n\n\
         @component\ndef App():\n    return div(Router({\"/\": Home}))\n",
    )
    .unwrap();
    dir
}

#[test]
fn a_folder_is_written_into_the_page() {
    let dir = app_with_pages("base");
    let built = spidder(&dir, &["build", "--no-css", "--no-inline", "--base", "docs"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(index.contains(r#"<meta name="spidder-base" content="/docs/" />"#), "{index}");
    assert!(index.contains("from \"/docs/app.js\""), "{index}");
    let refused = spidder(&dir, &["build", "--no-css", "--base", "../up"], None);
    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("--base must be a folder"), "{}", text(&refused.stderr));
}

#[test]
fn each_host_gets_its_own_file() {
    let cases: [(&str, &str, &str); 4] = [
        ("netlify", "_redirects", "/docs/* /docs/index.html 200"),
        ("vercel", "vercel.json", r#""source": "/docs/(.*)", "destination": "/docs/index.html""#),
        ("surge", "200.html", "spidder-base"),
        ("github", "404.html", "spidder-base"),
    ];
    for (host, file, holds) in cases {
        let dir = app_with_pages(&format!("host-{host}"));
        let built = spidder(&dir, &["build", "--no-css", "--base", "/docs/", "--host", host], None);
        assert!(built.status.success(), "{}", text(&built.stderr));
        let written = std::fs::read_to_string(dir.join("dist").join(file)).unwrap();
        assert!(written.contains(holds), "{host}: {written}");
        // Only that host's file: on Cloudflare a 404.html turns its
        // single-page mode off.
        let others = ["_redirects", "vercel.json", "200.html", "404.html"];
        for other in others.iter().filter(|other| **other != file) {
            assert!(!dir.join("dist").join(other).exists(), "{host} also wrote {other}");
        }
    }
    let dir = app_with_pages("host-cloudflare");
    let built = spidder(&dir, &["build", "--no-css", "--host", "cloudflare"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    assert!(!dir.join("dist/404.html").exists() && !dir.join("dist/_redirects").exists());
    let refused = spidder(&dir, &["build", "--no-css", "--host", "geocities"], None);
    assert!(text(&refused.stderr).contains("unknown host `geocities`"), "{}", text(&refused.stderr));
}

#[test]
fn the_folder_and_host_come_from_pyproject() {
    let dir = app_with_pages("host-pyproject");
    std::fs::write(dir.join("pyproject.toml"), "[tool.spidder]\nbase = \"/site/\"\nhost = \"netlify\"\n").unwrap();
    let built = spidder(&dir, &["build", "--no-css"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    let rule = std::fs::read_to_string(dir.join("dist/_redirects")).unwrap();
    assert_eq!(rule, "/site/* /site/index.html 200\n");
}

#[test]
fn an_app_without_pages_loads_beside_its_page() {
    let dir = folder("onepage");
    std::fs::write(dir.join("app.py"), "@component\ndef App():\n    return p(\"hi\")\n").unwrap();
    let built = spidder(&dir, &["build", "--no-css", "--no-inline"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(index.contains("from \"./app.js\""), "{index}");
    assert!(!dir.join("dist/404.html").exists());
}

#[test]
fn assembled_class_names_are_warned_about() {
    let dir = folder("warn");
    std::fs::write(
        dir.join("app.py"),
        "@component\ndef App():\n    tone, set_tone = state(\"red\")\n    return p(\"x\", className=f\"bg-{tone}-100\")\n",
    )
    .unwrap();
    let built = spidder(&dir, &["build", "--no-css"], None);
    assert!(built.status.success(), "a warning does not stop the build");
    let stderr = text(&built.stderr);
    assert!(stderr.contains("warning: app.py:4: a class name in `App` is put together from pieces"), "{stderr}");
}

#[test]
fn a_missing_entry_says_what_to_do() {
    let dir = folder("missing");
    let built = spidder(&dir, &["build"], None);
    assert!(!built.status.success());
    assert!(text(&built.stderr).contains("cannot find app.py"), "{}", text(&built.stderr));
}

#[test]
fn a_build_makes_its_css_without_another_program() {
    let dir = folder("inside");
    std::fs::write(dir.join("app.py"), "@component\ndef App():\n    return p(\"hi\", className=\"p-4 dark:text-red-500\")\n").unwrap();
    let cache = dir.join("cache");
    let built = Command::new(env!("CARGO_BIN_EXE_spidder"))
        .args(["build", "--no-inline"])
        .current_dir(&dir)
        // Nothing to run, and nowhere to keep anything.
        .env_clear()
        .env("SPIDDER_BROWSER", NO_BROWSER)
        .env("SPIDDER_CACHE_DIR", &cache)
        .output()
        .expect("run spidder");
    let said = text(&built.stderr);
    assert!(built.status.success(), "{said}");
    let css = std::fs::read_to_string(dir.join("dist/styles.css")).unwrap();
    assert!(css.contains(".p-4{padding:calc(var(--spacing) * 4)}"), "{css}");
    assert!(css.contains(".dark\\:text-red-500:where([data-theme=dark]"), "{css}");
    assert!(!css.contains("text-red-600"), "only the classes in use: {css}");
    // The setting for the program it used to download has no work left.
    assert!(!cache.exists());
    assert!(said.contains("`SPIDDER_CACHE_DIR` will be removed in a later version: leave it out"), "{said}");
}

#[test]
fn a_bad_tailwind_path_is_reported() {
    let dir = folder("badtw");
    std::fs::write(dir.join("app.py"), "@component\ndef App():\n    return p(\"hi\")\n").unwrap();
    let built = spidder(&dir, &["build"], Some(Path::new("/nonexistent/tailwindcss")));
    assert!(!built.status.success());
    assert!(text(&built.stderr).contains("SPIDDER_TAILWIND is set to /nonexistent/tailwindcss"), "{}", text(&built.stderr));
}

#[test]
fn the_original_one_file_form_still_works() {
    let dir = folder("legacy");
    std::fs::write(dir.join("counter.py"), "@component\ndef Counter():\n    return p(\"hi\")\n").unwrap();
    let built = spidder(&dir, &["counter.py", "--out-dir", "out"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    assert!(dir.join("out/counter.js").is_file() && dir.join("out/runtime.js").is_file());

    let version = spidder(&dir, &["--version"], None);
    assert!(text(&version.stdout).starts_with("spidder "), "{}", text(&version.stdout));
}

#[test]
fn the_entry_comes_from_pyproject() {
    let dir = folder("entry");
    std::fs::write(dir.join("site.py"), "@component\ndef Site():\n    return p(\"hi\")\n").unwrap();
    std::fs::write(dir.join("pyproject.toml"), "[project]\nname = \"x\"\n\n[tool.spidder]\nentry = \"site.py\"\n").unwrap();
    let built = spidder(&dir, &["build", "--no-css", "--no-inline"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    assert!(dir.join("dist/site.js").is_file(), "built from the configured entry");
    let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(index.contains(r#"import { mount, Site } from "./site.js";"#), "{index}");
}

/// A setting is what is before its comment, as in any TOML file. `inline =
/// false  # why` was not read as false, and nothing said so.
#[test]
fn a_comment_after_a_setting_is_no_part_of_it() {
    let dir = folder("setting-comments");
    std::fs::write(dir.join("site.py"), "@component\ndef Site():\n    return p(\"hi\")\n").unwrap();
    let settings = "[tool.spidder]  # what the app needs\nentry = \"site.py\"  # not app.py\ninline = false # two files\n\
                    prerender = false  # no browser here\nbase = '/site/' # behind nginx\naccent = \"#2563eb\"  # blue\n";
    std::fs::write(dir.join("pyproject.toml"), settings).unwrap();
    let built = spidder(&dir, &["build"], Some(&fake_tailwind(&dir)));
    let (out, err) = (text(&built.stdout), text(&built.stderr));
    assert!(built.status.success() && err.is_empty(), "{out}{err}");
    let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
    assert!(index.contains(r#"import { mount, Site } from "/site/site.js";"#), "{index}");
    // `spidder check` finds the app by the same section.
    let checked = spidder(&dir, &["check"], None);
    assert!(checked.status.success(), "{}", text(&checked.stderr));
}

#[test]
fn the_accent_is_set_in_pyproject() {
    let dir = folder("accent");
    assert!(spidder(&dir, &["new", "app"], None).status.success());
    let project = dir.join("app");
    let tailwind = fake_tailwind(&dir);
    let pyproject = std::fs::read_to_string(project.join("pyproject.toml")).unwrap();

    // By default the accent is near-black, and its shades are mixed from it.
    assert!(spidder(&project, &["build"], Some(&tailwind)).status.success());
    let input = std::fs::read_to_string(project.join("dist/styles.css.input")).unwrap();
    assert!(input.contains("--color-accent: oklch(21%"), "{input}");
    assert!(input.contains("--color-accent-soft: color-mix(in oklab, var(--color-accent)"), "{input}");

    // One line changes it: a Tailwind colour, or any CSS colour.
    std::fs::write(project.join("pyproject.toml"), format!("{pyproject}accent = \"blue-600\"\n")).unwrap();
    assert!(spidder(&project, &["build"], Some(&tailwind)).status.success());
    let input = std::fs::read_to_string(project.join("dist/styles.css.input")).unwrap();
    assert!(input.contains("--color-accent: var(--color-blue-600);"), "{input}");

    // Something that is not a colour is refused, not written into the CSS.
    std::fs::write(project.join("pyproject.toml"), format!("{pyproject}accent = \"red; }} body {{\"\n")).unwrap();
    let built = spidder(&project, &["build"], Some(&tailwind));
    assert!(!built.status.success());
    assert!(text(&built.stderr).contains("is not a colour"), "{}", text(&built.stderr));
}

#[test]
fn the_page_is_named_from_pyproject() {
    let dir = folder("head");
    assert!(spidder(&dir, &["new", "Team directory"], None).status.success());
    let project = dir.join("Team directory");
    let pyproject = std::fs::read_to_string(project.join("pyproject.toml")).unwrap();
    assert!(pyproject.contains("title = \"Team directory\""), "{pyproject}");
    let tailwind = fake_tailwind(&dir);
    let index = || std::fs::read_to_string(project.join("dist/index.html")).unwrap();

    // A new project is named as it was made, never after its component.
    assert!(spidder(&project, &["build"], Some(&tailwind)).status.success());
    let page = index();
    assert!(page.contains("<title>Team directory</title>"), "{page}");
    assert!(page.contains(r#"<meta property="og:title" content="Team directory" />"#), "{page}");
    assert!(page.contains(r#"<meta property="og:type" content="website" />"#), "{page}");
    assert!(!page.contains("description"), "no empty description: {page}");

    // With a description, search results and link previews get it too.
    let described = pyproject.replace(
        "# description = \"What the app is for, in a sentence.\"",
        "description = \"Find anyone on the team, by name or role.\"",
    );
    assert_ne!(described, pyproject);
    std::fs::write(project.join("pyproject.toml"), &described).unwrap();
    assert!(spidder(&project, &["build"], Some(&tailwind)).status.success());
    let page = index();
    for tag in [
        r#"<meta name="description" content="Find anyone on the team, by name or role." />"#,
        r#"<meta property="og:description" content="Find anyone on the team, by name or role." />"#,
    ] {
        assert!(page.contains(tag), "{tag}: {page}");
    }

    // Whatever the title holds stays text.
    let odd = described.replace("title = \"Team directory\"", "title = \"Tom & \\\"Jerry\\\" <b>\"");
    std::fs::write(project.join("pyproject.toml"), &odd).unwrap();
    assert!(spidder(&project, &["build"], Some(&tailwind)).status.success());
    let page = index();
    assert!(page.contains("<title>Tom &amp; \"Jerry\" &lt;b&gt;</title>"), "{page}");
    assert!(page.contains(r#"content="Tom &amp; &quot;Jerry&quot; &lt;b&gt;""#), "{page}");

    // A title that isn't a string is refused, not guessed at.
    std::fs::write(project.join("pyproject.toml"), described.replace("title = \"Team directory\"", "title = Team")).unwrap();
    let built = spidder(&project, &["build"], Some(&tailwind));
    assert!(!built.status.success());
    assert!(text(&built.stderr).contains("`title` under [tool.spidder]"), "{}", text(&built.stderr));

    // Without a title, the project's name; without a pyproject.toml, the component's.
    std::fs::write(project.join("pyproject.toml"), "[project]\nname = \"team-app\"\n\n[tool.spidder]\nentry = \"app.py\"\n").unwrap();
    assert!(spidder(&project, &["build"], Some(&tailwind)).status.success());
    assert!(index().contains("<title>team-app</title>"), "{}", index());
    let bare = folder("head-bare");
    std::fs::write(bare.join("app.py"), "@component\ndef App():\n    return p(\"hi\")\n").unwrap();
    assert!(spidder(&bare, &["build", "--no-css"], None).status.success());
    let page = std::fs::read_to_string(bare.join("dist/index.html")).unwrap();
    assert!(page.contains("<title>App</title>"), "{page}");
}

#[test]
fn help_is_help_never_a_folder_or_a_file() {
    let dir = folder("help");
    for args in [
        &["--help"][..],
        &["help"],
        &["new", "--help"],
        &["new", "-h"],
        &["dev", "--help"],
        &["dev", "-h"],
        &["build", "-h"],
        &["explain", "--help"],
        &["runtime", "--help"],
        &["app.py", "--help"],
    ] {
        let out = spidder(&dir, args, None);
        assert!(out.status.success(), "{args:?}: {}", text(&out.stderr));
        assert!(text(&out.stdout).contains("spidder new <folder>"), "{args:?} prints the usage");
    }
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "no folder or file was made");

    // Any other option after `new` is refused, not made into a folder.
    let out = spidder(&dir, &["new", "--force"], None);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("`--force` is not a folder name"), "{}", text(&out.stderr));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "no folder was made");

    // With nothing at all, the usage is an error.
    let out = spidder(&dir, &[], None);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains("spidder new <folder>"));
}

#[test]
fn explain_json_is_one_line_and_a_file_that_does_not_compile_prints_none() {
    let dir = folder("explain-json");
    let app = "from spidder import component, p, state\n\n@component\ndef App():\n    count, set_count = state(0)\n    return p(f\"{count}\")\n";
    std::fs::write(dir.join("app.py"), app).unwrap();
    let out = spidder(&dir, &["explain", "--json"], None);
    assert!(out.status.success(), "{}", text(&out.stderr));
    let json = text(&out.stdout);
    assert_eq!(json.lines().count(), 1, "{json}");
    assert!(json.starts_with(r#"{"version":1,"file":"app.py","components":[{"name":"App","line":4,"column":5,"#), "{json}");
    assert!(
        json.contains(
            r#"{"name":"count","kind":"state","detail":null,"line":5,"column":5,"handler_reads":0,"wires":[{"target":"text in <p>","line":6,"column":12,"context":null}]}"#
        ),
        "{json}"
    );
    // The flag goes before or after the file.
    let named = spidder(&dir, &["explain", "--json", "app.py"], None);
    assert_eq!(text(&named.stdout), json);
    let after = spidder(&dir, &["explain", "app.py", "--json"], None);
    assert_eq!(text(&after.stdout), json);

    let wrong = spidder(&dir, &["explain", "--jsno"], None);
    assert_eq!(wrong.status.code(), Some(2));
    assert!(text(&wrong.stderr).contains("unknown option for explain: --jsno"), "{}", text(&wrong.stderr));

    // A file that does not compile: its error, as `explain` gives it, and no JSON.
    std::fs::write(dir.join("app.py"), app.replace("{count}", "{coutn}")).unwrap();
    let broken = spidder(&dir, &["explain", "--json"], None);
    assert_eq!(broken.status.code(), Some(1));
    assert_eq!(text(&broken.stdout), "");
    assert!(text(&broken.stderr).contains("`coutn` is not defined"), "{}", text(&broken.stderr));
}

#[test]
fn a_build_removes_only_what_the_last_build_wrote() {
    let dir = app_with_pages("clean");
    std::fs::create_dir_all(dir.join("public")).unwrap();
    std::fs::write(dir.join("public/robots.txt"), "User-agent: *\n").unwrap();
    let built = spidder(&dir, &["build", "--no-css", "--source-map"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    assert!(dir.join("dist/app.js.map").is_file() && dir.join("dist/robots.txt").is_file());
    let list = std::fs::read_to_string(dir.join("dist/.spidder-files")).unwrap();
    assert!(list.lines().any(|line| line == "app.js.map") && list.lines().any(|line| line == "robots.txt"), "{list}");
    // A file put there by hand is not the build's.
    std::fs::write(dir.join("dist/CNAME"), "example.com\n").unwrap();
    std::fs::remove_file(dir.join("public/robots.txt")).unwrap();

    let built = spidder(&dir, &["build", "--no-css"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    assert!(text(&built.stdout).contains("removed 2 file(s) the last build wrote that this one does not"), "{}", text(&built.stdout));
    assert!(!dir.join("dist/app.js.map").exists(), "the old map is gone");
    assert!(!dir.join("dist/robots.txt").exists(), "so is a file public/ no longer has");
    assert!(dir.join("dist/CNAME").is_file(), "a file the build did not write stays");
    assert!(dir.join("dist/app.js").is_file() && dir.join("dist/index.html").is_file());

    // An app that does not compile leaves the last build as it was.
    std::fs::write(dir.join("app.py"), "@component\ndef App(:\n").unwrap();
    let failed = spidder(&dir, &["build", "--no-css"], None);
    assert!(!failed.status.success());
    assert!(dir.join("dist/app.js").is_file(), "the last good build is still there");
}

#[test]
fn a_list_edited_by_hand_cannot_reach_outside_the_folder() {
    let dir = app_with_pages("clean-outside");
    std::fs::write(dir.join("keep.txt"), "mine").unwrap();
    std::fs::create_dir_all(dir.join("dist")).unwrap();
    std::fs::write(dir.join("dist/.spidder-files"), "# list\n../keep.txt\n/etc/hostname\n").unwrap();
    let built = spidder(&dir, &["build", "--no-css"], None);
    assert!(built.status.success(), "{}", text(&built.stderr));
    assert!(dir.join("keep.txt").is_file());
}

/// Run `spidder` with a git identity, and `bin` first on PATH.
fn deploy(dir: &Path, args: &[&str], bin: Option<&Path>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_spidder"));
    command.args(args).current_dir(dir).env_remove("SPIDDER_TAILWIND").env("SPIDDER_BROWSER", NO_BROWSER);
    for (key, value) in [("GIT_AUTHOR_NAME", "t"), ("GIT_AUTHOR_EMAIL", "t@example.com"), ("GIT_COMMITTER_NAME", "t"), ("GIT_COMMITTER_EMAIL", "t@example.com")] {
        command.env(key, value);
    }
    if let Some(bin) = bin {
        command.env("PATH", format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default()));
    }
    command.output().expect("run spidder")
}

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git").args(args).current_dir(dir).output().expect("git");
    assert!(output.status.success(), "git {args:?}: {}", text(&output.stderr));
    text(&output.stdout).trim().to_string()
}

#[test]
fn deploy_pushes_the_build_to_github_pages() {
    let dir = folder("deploy-github");
    let remote = dir.join("remote.git");
    git(&dir, &["init", "-q", "--bare", remote.to_str().unwrap()]);
    let app = dir.join("notes");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(app.join("app.py"), "@component\ndef Home():\n    return p(\"home\")\n\n@component\ndef App():\n    return div(Router({\"/\": Home}))\n").unwrap();
    std::fs::write(app.join(".gitignore"), "dist/\n").unwrap();
    git(&app, &["init", "-q"]);
    git(&app, &["remote", "add", "origin", "https://github.com/ada/notes.git"]);
    // The GitHub address, sent to the folder that stands in for it.
    git(&app, &["config", &format!("url.{}.insteadOf", remote.display()), "https://github.com/ada/notes.git"]);

    let dry = deploy(&app, &["deploy", "--no-css", "--no-inline", "--dry-run"], None);
    assert!(dry.status.success(), "{}", text(&dry.stderr));
    assert!(text(&dry.stdout).contains("Serving from /notes/"), "{}", text(&dry.stdout));
    assert!(text(&dry.stdout).contains("Would commit dist/ to gh-pages and push it to origin (https://ada.github.io/notes/)"), "{}", text(&dry.stdout));

    let pushed = deploy(&app, &["deploy", "--no-css", "--no-inline"], None);
    assert!(pushed.status.success(), "{}", text(&pushed.stderr));
    assert!(text(&pushed.stdout).contains("set the source to the gh-pages branch"), "the first push says what to set");
    let files = git(&dir, &["--git-dir", remote.to_str().unwrap(), "ls-tree", "-r", "--name-only", "gh-pages"]);
    assert_eq!(files.lines().collect::<Vec<_>>(), [".nojekyll", "404.html", "app.js", "index.html"], "{files}");
    let index = git(&dir, &["--git-dir", remote.to_str().unwrap(), "show", "gh-pages:index.html"]);
    assert!(index.contains("from \"/notes/app.js\""), "built for the project site's folder: {index}");
    // The app's own branch and files are untouched.
    assert!(git(&app, &["status", "--porcelain"]).lines().all(|line| line.starts_with("??")));

    let again = deploy(&app, &["deploy", "--no-css", "--no-inline"], None);
    assert!(text(&again.stdout).contains("Nothing changed since the last deploy"), "{}", text(&again.stdout));
    std::fs::write(app.join("app.py"), "@component\ndef Home():\n    return p(\"new\")\n\n@component\ndef App():\n    return div(Router({\"/\": Home}))\n").unwrap();
    let updated = deploy(&app, &["deploy", "--no-css", "--no-inline"], None);
    assert!(updated.status.success(), "{}", text(&updated.stderr));
    assert!(!text(&updated.stdout).contains("set the source"), "{}", text(&updated.stdout));
    let log = git(&dir, &["--git-dir", remote.to_str().unwrap(), "log", "--oneline", "gh-pages"]);
    assert_eq!(log.lines().count(), 2, "one commit per deploy, each on the last: {log}");
}

#[test]
fn deploy_says_what_github_pages_needs() {
    let dir = folder("deploy-nogit");
    std::fs::write(dir.join("app.py"), "@component\ndef App():\n    return p(\"hi\")\n").unwrap();
    let refused = deploy(&dir, &["deploy", "--no-css"], None);
    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("is not in a git repository"), "{}", text(&refused.stderr));
    git(&dir, &["init", "-q"]);
    let refused = deploy(&dir, &["deploy", "--no-css"], None);
    assert!(text(&refused.stderr).contains("no remote named `origin`"), "{}", text(&refused.stderr));
    git(&dir, &["remote", "add", "origin", "https://gitlab.com/ada/notes.git"]);
    let refused = deploy(&dir, &["deploy", "--no-css"], None);
    assert!(text(&refused.stderr).contains("not a GitHub repository"), "{}", text(&refused.stderr));
}

#[test]
fn deploy_runs_each_hosts_own_tool() {
    use std::os::unix::fs::PermissionsExt;
    let dir = folder("deploy-hosts");
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    for tool in ["netlify", "vercel", "wrangler", "surge"] {
        let path = bin.join(tool);
        std::fs::write(&path, format!("#!/bin/sh\necho \"{tool} ran: $*\"\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let app = dir.join("My App");
    std::fs::create_dir_all(&app).unwrap();
    std::fs::write(app.join("app.py"), "@component\ndef App():\n    return p(\"hi\")\n").unwrap();
    let cases = [
        (vec!["--host", "netlify"], "netlify ran: deploy --dir dist --prod"),
        (vec!["--host", "vercel"], "vercel ran: deploy dist --prod"),
        (vec!["--host", "cloudflare"], "wrangler ran: pages deploy dist --project-name my-app"),
        (vec!["--host", "cloudflare", "--project", "notes"], "wrangler ran: pages deploy dist --project-name notes"),
        (vec!["--host", "surge", "--domain", "notes.surge.sh"], "surge ran: dist notes.surge.sh"),
    ];
    for (args, ran) in cases {
        let mut all = vec!["deploy", "--no-css"];
        all.extend(args);
        let output = deploy(&app, &all, Some(&bin));
        assert!(output.status.success(), "{all:?}: {}", text(&output.stderr));
        assert!(text(&output.stdout).contains(ran), "{all:?}: {}", text(&output.stdout));
    }
    let dry = deploy(&app, &["deploy", "--no-css", "--host", "netlify", "--dry-run"], None);
    assert!(text(&dry.stdout).contains("Would run: netlify deploy --dir dist --prod"), "{}", text(&dry.stdout));
    // A tool that is not installed: how to get it.
    let mut command = Command::new(env!("CARGO_BIN_EXE_spidder"));
    let missing = command
        .args(["deploy", "--no-css", "--host", "netlify"])
        .current_dir(&app)
        .env("PATH", "/nowhere")
        .env("SPIDDER_BROWSER", NO_BROWSER)
        .output()
        .unwrap();
    assert!(!missing.status.success());
    assert!(text(&missing.stderr).contains("`netlify` is not installed. Install it with `npm install -g netlify-cli`"), "{}", text(&missing.stderr));
}

/// Two apps at one address keep their `saved_state()` values apart by the
/// name in the page's head, which only an app that has one gets.
#[test]
fn a_page_names_its_app_when_it_saves_state() {
    let dir = folder("saved-state");
    std::fs::write(dir.join("pyproject.toml"), "[project]\nname = \"tom-&-jerry\"\n\n[tool.spidder]\ntitle = \"Shop\"\n").unwrap();
    let app = |call: &str| format!("@component\ndef App():\n    name, set_name = {call}\n    return input(value=name, on_input=set_name)\n");
    let store = "from spidder import saved_state\nname, set_name = saved_state(\"name\", \"\")\n";
    let shared = "from store import name, set_name\n\n@component\ndef App():\n    return input(value=name, on_input=set_name)\n";
    std::fs::write(dir.join("store.py"), store).unwrap();
    for (source, named) in [(app("state(\"\")"), false), (app("saved_state(\"name\", \"\")"), true), (shared.to_string(), true)] {
        std::fs::write(dir.join("app.py"), &source).unwrap();
        let built = spidder(&dir, &["build", "--no-prerender", "--no-css"], None);
        assert!(built.status.success(), "{}", text(&built.stderr));
        let index = std::fs::read_to_string(dir.join("dist/index.html")).unwrap();
        assert_eq!(index.contains(r#"<meta name="spidder-app" content="tom-&amp;-jerry" />"#), named, "{source}\n{index}");
        assert_eq!(index.contains("spidder-app"), named, "{index}");
    }
}
