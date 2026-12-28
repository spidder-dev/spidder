//! The `spidder` command (also installed as `spidderc`, its original name).
//!
//! ```text
//! spidder new myapp        a project to start from
//! spidder dev              serve with live reload
//! spidder build            dist/: index.html, one bundle, Tailwind CSS
//! spidder preview          serve dist/ as a host does, compressed
//! spidder deploy           build, then put it online
//! spidder explain          what each value updates
//! spidder check            every error and warning, without building
//! spidder lsp              errors as you type, for any editor
//! spidder test             the tests, in a browser on this machine
//! spidder api              a FastAPI backend's types and addresses
//! ```
//!
//! `dev`, `build`, `explain` and `check` start from the file named by `entry` under
//! `[tool.spidder]` in `pyproject.toml`, else `app.py`, unless given one.
//! `spidder app.py [--release]`, the original form, still compiles one file.

mod agents;
mod api;
mod browser;
mod build;
mod check;
mod compress;
mod deploy;
mod dev;
mod docs;
mod head;
mod inline;
mod inspect;
mod lsp;
mod new;
mod prerender;
mod preview;
pub(crate) mod tailwind;
mod test;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::OnceLock;

use crate::library::Library;

/// The component library apps compile against: the installed `spidder-ui`
/// package, else the built-in copy. Looked up once per run.
pub(crate) fn library() -> &'static Library {
    static LIBRARY: OnceLock<Library> = OnceLock::new();
    LIBRARY.get_or_init(Library::find)
}

const USAGE: &str = "usage:
  spidder new <folder>                          start a project
  spidder dev [app.py] [--port N] [--component NAME] [--api URL]
              [--allow-host NAME]
                                                serve with live reload; --api forwards
                                                /api/ requests to your backend;
                                                --allow-host answers a forwarded
                                                address besides localhost;
                                                Alt+X on the page, then a click,
                                                shows the Python of that part
  spidder build [app.py] [--out-dir DIR] [--component NAME] [--no-css]
                [--base /FOLDER/] [--host HOST] [--source-map] [--split]
                [--prerender | --no-prerender] [--precompress] [--no-inline]
                                                build dist/ for production; --base for
                                                an app served from a sub-folder, --host
                                                (github, netlify, vercel, cloudflare,
                                                surge) for an app with pages,
                                                --source-map to map errors to Python,
                                                --split to load each page's code
                                                the first time it shows; each
                                                page's HTML is made in a browser
                                                when one is found: --prerender
                                                fails the build without one,
                                                --no-prerender skips it;
                                                --precompress writes a .gz copy
                                                of each text file, for servers
                                                that send it (nginx gzip_static);
                                                a page under 14 KB gzipped holds
                                                its CSS and code: --no-inline
                                                keeps them in their own files
  spidder preview [--port N] [--out-dir DIR] [--base /FOLDER/]
                  [--allow-host NAME]
                                                serve the built folder as a host
                                                does: compressed, at its folder,
                                                each page at its path
  spidder deploy [app.py] [--host HOST] [--dry-run] [--remote NAME]
                 [--branch NAME] [--project NAME] [--domain NAME]
                 [and the options of build]
                                                build, then put dist/ online: github
                                                pushes it to the gh-pages branch, the
                                                others run the host's own tool
                                                (netlify, vercel, wrangler, surge)
  spidder explain [app.py] [--json]             show what each value updates; --json
                                                for editors
  spidder check [FILE.py ...] [--json]          every error and warning in the app (or
                                                in these files) and what they import,
                                                without building; --json for editors
  spidder lsp                                   a language server on stdin and stdout:
                                                errors as you type and quick fixes, for
                                                any editor
  spidder test [PATH ...] [-k EXPRESSION] [--open | --json] [--browser NAME]
                                                run the tests (test_*.py files that
                                                import spidder.testing) in Chrome,
                                                Chromium, Edge or Firefox, headless;
                                                -k picks tests by name, --open runs
                                                them in your own browser
  spidder api <openapi.json | module:app> [--out FILE] [--check]
                                                write api.py: a type for each model of
                                                your FastAPI backend, and a function
                                                for the address of each route; with
                                                --check, only say if it is current;
                                                module:app, as for uvicorn, runs the
                                                backend's code to read it
  spidder docs [NAME ...]                       the docs of this version: every page and
                                                component by name, or print these; any
                                                other word finds the pages with it
  spidder agents                                write AGENTS.md, the guide AI tools read
                                                (new projects have it), or bring it up
                                                to date; what you wrote in it stays
  spidder <app.py> [--out-dir DIR] [--release]  compile one file (the original form)
  spidder runtime [--out-dir DIR] [--release]   write the runtime alone
  spidder --version";

pub fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // Asking for help, anywhere: `spidder --help`, `spidder new -h`. Never a
    // folder or file named `--help`.
    if matches!(args.first().map(String::as_str), Some("help"))
        || args.iter().any(|arg| arg == "-h" || arg == "--help")
    {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    for warning in crate::deprecated::on_the_command_line(&args, |name| std::env::var_os(name).is_some()) {
        eprintln!("warning: {warning}");
    }
    // `check` and `lsp` show the settings' with the code's.
    if let Some("dev" | "build" | "preview" | "deploy" | "test") = args.first().map(String::as_str) {
        let pyproject = std::fs::read_to_string("pyproject.toml").unwrap_or_default();
        for warning in crate::deprecated::settings(&pyproject) {
            eprintln!("{}", warning.report(&pyproject, "pyproject.toml"));
        }
    }
    match args.first().map(String::as_str) {
        None => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
        Some("-V" | "--version") => {
            println!("spidder {} (Tailwind {}, {})", env!("CARGO_PKG_VERSION"), tailwind::VERSION, library().describe());
            ExitCode::SUCCESS
        }
        Some("new") => new_command(&args[1..]),
        Some("dev") => dev_command(&args[1..]),
        Some("build") => production_command(&args[1..]),
        Some("preview") => preview_command(&args[1..]),
        Some("deploy") => deploy::command(&args[1..]),
        Some("explain") => explain_command(&args[1..]),
        Some("check") => check::command(&args[1..]),
        Some("lsp") => lsp::command(&args[1..]),
        Some("test") => test::command(&args[1..]),
        Some("api") => api::command(&args[1..]),
        Some("docs") => docs::command(&args[1..]),
        Some("agents") => agents::command(&args[1..]),
        Some("runtime") => runtime_command(&args[1..]),
        Some(_) => build_command(&args),
    }
}

/// The entry file when none is given: `[tool.spidder] entry` in the
/// `pyproject.toml` here, else `app.py`.
fn default_entry() -> PathBuf {
    PathBuf::from(setting("entry").unwrap_or_else(|| "app.py".to_string()))
}

/// A string setting under `[tool.spidder]` in the `pyproject.toml` here.
fn setting(key: &str) -> Option<String> {
    setting_in(Path::new("pyproject.toml"), key)
}

/// `api-path = "/shop"` in the `pyproject` file: the path the app's backend
/// is at in the browser. `spidder api` puts it before each address, and
/// `spidder dev` forwards what is under it.
fn api_path_in(pyproject: &Path) -> Result<Option<String>, String> {
    let Some(given) = setting_list_in(pyproject, "api-path") else { return Ok(None) };
    let given = given.first().map(String::as_str).unwrap_or_default();
    crate::openapi::base(given).map(Some).map_err(|err| format!("{}: {err}", pyproject.display()))
}

/// A list of strings under `[tool.spidder]` in the `pyproject` file, as
/// `paths = ["../shared", "../lib"]`, on one line or several. A single
/// string counts as a list of one.
pub(crate) fn setting_list_in(pyproject: &Path, key: &str) -> Option<Vec<String>> {
    let text = std::fs::read_to_string(pyproject).ok()?;
    let mut in_section = false;
    let mut lines = text.lines().map(without_comment);
    while let Some(line) = lines.next() {
        if line.starts_with('[') {
            in_section = line == "[tool.spidder]";
            continue;
        }
        let Some(value) = line.strip_prefix(key).map(str::trim_start).filter(|_| in_section) else { continue };
        let Some(value) = value.strip_prefix('=') else { continue };
        let mut value = value.trim().to_string();
        while value.starts_with('[') && !value.contains(']') {
            let Some(more) = lines.next() else { break };
            value.push_str(&more);
        }
        return Some(quoted_strings(&value));
    }
    None
}

/// Whether the `pyproject` file has settings for spidder, so the folder it
/// is in is an app's.
pub(crate) fn has_settings(pyproject: &Path) -> bool {
    std::fs::read_to_string(pyproject).is_ok_and(|text| text.lines().any(|line| without_comment(line) == "[tool.spidder]"))
}

/// A TOML line, trimmed, without its `#` comment.
pub(crate) fn without_comment(line: &str) -> String {
    let mut quote = None;
    for (at, c) in line.char_indices() {
        match (c, quote) {
            ('"' | '\'', None) => quote = Some(c),
            (c, Some(open)) if c == open => quote = None,
            ('#', None) => return line[..at].trim().to_string(),
            _ => {}
        }
    }
    line.trim().to_string()
}

/// The quoted strings in a TOML value.
fn quoted_strings(value: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c == '"' || c == '\'' {
            found.push(chars.by_ref().take_while(|next| *next != c).collect());
        }
    }
    found
}

/// A string setting under `[tool.spidder]` in the `pyproject` file.
fn setting_in(pyproject: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(pyproject).ok()?;
    let mut in_section = false;
    for line in text.lines().map(without_comment) {
        if line.starts_with('[') {
            in_section = line == "[tool.spidder]";
        } else if in_section
            && let Some(value) = line.strip_prefix(key).map(str::trim_start)
            && let Some(value) = value.strip_prefix('=')
        {
            return Some(value.trim().trim_matches(['"', '\'']).to_string());
        }
    }
    None
}

/// The component a page mounts: the one asked for, or the entry file's last.
pub(crate) fn mounted_component(
    module: &crate::ir::ModuleIR,
    wanted: Option<&str>,
    entry: &Path,
) -> Result<String, String> {
    let names: Vec<&str> = module.components.iter().map(|c| c.name.as_str()).collect();
    match wanted {
        Some(wanted) if names.contains(&wanted) => Ok(wanted.to_string()),
        Some(wanted) => Err(format!(
            "error: no component named `{wanted}` in {} (found: {})",
            entry.display(),
            names.join(", ")
        )),
        // By convention the app comes last, after the pieces it uses. With it
        // elsewhere there is a warning: see `project/start.rs`.
        None => Ok(names.last().expect("analyse requires a component").to_string()),
    }
}

/// The entry given on the command line, or the default; it must exist.
fn entry_or_default(given: Option<PathBuf>) -> Result<PathBuf, ExitCode> {
    let entry = given.unwrap_or_else(default_entry);
    if entry.is_file() {
        Ok(entry)
    } else {
        eprintln!(
            "error: cannot find {}. Name the app's file, e.g. `spidder dev app.py`, or run \
             this inside a project made with `spidder new`",
            entry.display()
        );
        Err(ExitCode::FAILURE)
    }
}

/// `spidder new myapp`.
fn new_command(args: &[String]) -> ExitCode {
    let [folder] = args else {
        return usage_error("new needs a folder name, e.g. `spidder new myapp`");
    };
    if folder.starts_with('-') {
        return usage_error(&format!("`{folder}` is not a folder name: new takes no options, e.g. `spidder new myapp`"));
    }
    let dir = Path::new(folder);
    match new::create(dir) {
        Ok(()) => {
            println!(
                "Created {folder}/. Next:\n\n  cd {folder}\n  spidder dev     see it in your browser, with live reload\n  spidder test    run its tests, in tests/test_counter.py\n"
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// `spidder dev`: serve, recompile on save, reload the browser.
fn dev_command(args: &[String]) -> ExitCode {
    let mut input = None;
    let mut port = 8000u16;
    let mut component = None;
    let mut api = setting("api");
    let mut allow_hosts = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--api" => match args.next() {
                Some(url) => api = Some(url.clone()),
                None => return usage_error("--api needs the backend's address, e.g. http://127.0.0.1:5000"),
            },
            "--allow-host" => match args.next() {
                Some(name) => allow_hosts.push(name.to_ascii_lowercase()),
                None => return usage_error("--allow-host needs a host name, e.g. abc-8000.app.github.dev"),
            },
            "--port" => match args.next().and_then(|value| value.parse().ok()) {
                Some(value) => port = value,
                None => return usage_error("--port needs a number"),
            },
            "--component" => match args.next() {
                Some(name) => component = Some(name.clone()),
                None => return usage_error("--component needs a name"),
            },
            other if other.starts_with("--") => {
                return usage_error(&format!("unknown argument `{other}`"));
            }
            other if input.is_none() => input = Some(PathBuf::from(other)),
            other => return usage_error(&format!("unexpected argument `{other}`")),
        }
    }
    let input = match entry_or_default(input) {
        Ok(input) => input,
        Err(code) => return code,
    };

    if let Err(err) = tailwind::theme() {
        eprintln!("warning: {err}. Using the default accent.");
    }
    if let Err(err) = head::theme() {
        eprintln!("warning: {err}. Starting light.");
    }
    let api_path = match api_path_in(Path::new("pyproject.toml")) {
        Ok(path) => path,
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::FAILURE;
        }
    };
    let inspect = inspect::settings();
    match dev::serve(dev::Options { input, port, component, api, api_path, allow_hosts, inspect }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// The arguments `spidder build` takes, and `spidder deploy` too.
struct BuildArgs {
    input: PathBuf,
    out_dir: PathBuf,
    component: Option<String>,
    css: bool,
    source_map: bool,
    split: bool,
    prerender: build::Prerender,
    precompress: bool,
    inline: bool,
    /// As given, or from `pyproject.toml`: None when neither sets it.
    base: Option<String>,
    host: build::Host,
}

impl BuildArgs {
    fn parse(args: &[String]) -> Result<BuildArgs, ExitCode> {
        let mut input = None;
        let mut out_dir = PathBuf::from("dist");
        let mut component = None;
        let mut css = true;
        let mut source_map = false;
        let mut split = setting("split").is_some_and(|value| value == "true");
        let mut precompress = setting("precompress").is_some_and(|value| value == "true");
        let mut inline = setting("inline").is_none_or(|value| value != "false");
        let mut prerender = match setting("prerender").as_deref() {
            Some("true") => build::Prerender::On,
            Some("false") => build::Prerender::Off,
            None => build::Prerender::Default,
            // A typo would otherwise pass as the default, unseen.
            Some(other) => {
                eprintln!(
                    "warning: prerender = {other:?} under [tool.spidder] is neither true nor false, so pages \
                     are made when a browser is found, as if it were not set"
                );
                build::Prerender::Default
            }
        };
        let mut base = setting("base");
        let mut host = setting("host");
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--out-dir" => match args.next() {
                    Some(dir) => out_dir = PathBuf::from(dir),
                    None => return Err(usage_error("--out-dir needs a directory")),
                },
                "--base" => match args.next() {
                    Some(folder) => base = Some(folder.clone()),
                    None => return Err(usage_error("--base needs a folder, e.g. --base /myapp/")),
                },
                "--host" => match args.next() {
                    Some(name) => host = Some(name.clone()),
                    None => return Err(usage_error("--host needs a host: github, netlify, vercel, cloudflare or surge")),
                },
                "--component" => match args.next() {
                    Some(name) => component = Some(name.clone()),
                    None => return Err(usage_error("--component needs a name")),
                },
                "--no-css" => css = false,
                "--source-map" => source_map = true,
                "--split" => split = true,
                "--prerender" => prerender = build::Prerender::On,
                "--no-prerender" => prerender = build::Prerender::Off,
                "--precompress" => precompress = true,
                "--no-inline" => inline = false,
                other if other.starts_with("--") => {
                    return Err(usage_error(&format!("unknown argument `{other}`")));
                }
                other if input.is_none() => input = Some(PathBuf::from(other)),
                other => return Err(usage_error(&format!("unexpected argument `{other}`"))),
            }
        }
        let input = entry_or_default(input)?;
        let host = build::Host::named(host.as_deref().unwrap_or("github")).map_err(|err| usage_error(&err))?;
        Ok(BuildArgs { input, out_dir, component, css, source_map, split, prerender, precompress, inline, base, host })
    }

    /// Build, printing what was written. The folder the app is served from
    /// is `base` when neither the arguments nor `pyproject.toml` set one.
    fn build(&self, base: &str) -> Result<(), ExitCode> {
        let base = build::folder(self.base.as_deref().unwrap_or(base)).map_err(|err| usage_error(&err))?;
        let options = build::Options {
            entry: &self.input,
            out_dir: &self.out_dir,
            component: self.component.as_deref(),
            css: self.css,
            base: &base,
            host: self.host,
            source_map: self.source_map,
            split: self.split,
            prerender: self.prerender,
            precompress: self.precompress,
            inline: self.inline,
        };
        match build::build(&options) {
            Ok(written) => {
                println!("Built {}/ from {}:", self.out_dir.display(), self.input.display());
                for line in written {
                    println!("  {line}");
                }
                Ok(())
            }
            Err(err) => {
                eprintln!("{}", if err.starts_with("error:") { err } else { format!("error: {err}") });
                Err(ExitCode::FAILURE)
            }
        }
    }
}

/// `spidder build`: a folder ready to upload.
fn production_command(args: &[String]) -> ExitCode {
    let parsed = BuildArgs::parse(args).and_then(|args| args.build("/"));
    parsed.err().unwrap_or(ExitCode::SUCCESS)
}

/// `spidder preview`: the built folder, served as a host serves it.
fn preview_command(args: &[String]) -> ExitCode {
    let mut dir = PathBuf::from("dist");
    let mut port = 8080u16;
    let mut base = setting("base");
    let mut allow_hosts = Vec::new();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out-dir" => match args.next() {
                Some(value) => dir = PathBuf::from(value),
                None => return usage_error("--out-dir needs the built folder, e.g. dist"),
            },
            "--port" => match args.next().and_then(|value| value.parse().ok()) {
                Some(value) => port = value,
                None => return usage_error("--port needs a number"),
            },
            "--base" => match args.next() {
                Some(folder) => base = Some(folder.clone()),
                None => return usage_error("--base needs a folder, e.g. --base /myapp/"),
            },
            "--allow-host" => match args.next() {
                Some(name) => allow_hosts.push(name.to_ascii_lowercase()),
                None => return usage_error("--allow-host needs a host name"),
            },
            other => return usage_error(&format!("unknown argument `{other}`")),
        }
    }
    let base = match build::folder(base.as_deref().unwrap_or("/")) {
        Ok(base) => base,
        Err(err) => return usage_error(&err),
    };
    match preview::serve(preview::Options { dir, port, base, allow_hosts }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// `spidder explain [app.py]`: print each live value and the wires it drives.
fn explain_command(args: &[String]) -> ExitCode {
    let json = args.iter().any(|arg| arg == "--json");
    let files: Vec<&String> = args.iter().filter(|arg| *arg != "--json").collect();
    if let Some(flag) = files.iter().find(|arg| arg.starts_with('-')) {
        return usage_error(&format!("unknown option for explain: {flag}"));
    }
    let given = match files.as_slice() {
        [] => None,
        [input] => Some(PathBuf::from(input)),
        _ => return usage_error("explain takes at most one component file"),
    };
    let input = match entry_or_default(given) {
        Ok(input) => input,
        Err(code) => return code,
    };
    let input = input.display().to_string();
    let input = input.as_str();
    // Loaded with the files it imports, so their components can be called.
    match crate::project::Project::load_with(Path::new(input), library()) {
        Ok(project) => {
            let entry = project.entry();
            if json {
                println!("{}", crate::explain::explain_module_json(&entry.analysis.ir, &entry.source, input));
            } else {
                print!("{}", crate::explain::explain_module(&entry.analysis.ir, &entry.source, input));
            }
            ExitCode::SUCCESS
        }
        Err(report) => {
            eprintln!("{report}");
            ExitCode::FAILURE
        }
    }
}

/// `spidder runtime`: write the whole runtime, minified with `--release`.
fn runtime_command(args: &[String]) -> ExitCode {
    let mut out_dir = PathBuf::from("dist");
    let mut release = false;
    let mut args = args.iter();
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--release" => release = true,
            "--out-dir" => match args.next() {
                Some(dir) => out_dir = PathBuf::from(dir),
                None => return usage_error("--out-dir needs a directory"),
            },
            other => return usage_error(&format!("unknown argument `{other}`")),
        }
    }
    let runtime = if release {
        crate::minify::minify(crate::RUNTIME_JS)
    } else {
        crate::RUNTIME_JS.to_string()
    };
    let path = out_dir.join("runtime.js");
    if let Err(err) = std::fs::create_dir_all(&out_dir).and_then(|()| std::fs::write(&path, runtime)) {
        eprintln!("error: cannot write {}: {err}", path.display());
        return ExitCode::FAILURE;
    }
    println!("wrote {}", path.display());
    ExitCode::SUCCESS
}

/// `spidder app.py --out-dir dist`: write the module and the runtime.
fn build_command(args: &[String]) -> ExitCode {
    let mut args = args.iter();
    let input = args.next().expect("caller checked").clone();

    let mut out_dir = PathBuf::from("dist");
    let mut release = false;
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--release" => release = true,
            "--out-dir" => match args.next() {
                Some(dir) => out_dir = PathBuf::from(dir),
                None => return usage_error("--out-dir needs a directory"),
            },
            other => return usage_error(&format!("unknown argument `{other}`")),
        }
    }

    // The file and every file it imports components from.
    let project = match crate::project::Project::load_with(Path::new(&input), library()) {
        Ok(project) => project,
        Err(report) => {
            eprintln!("{report}");
            return ExitCode::FAILURE;
        }
    };

    // Tests run with `spidder test`; a release build is for an app.
    if release && project.has_tests() {
        eprintln!("error: {input} holds tests, which run with `spidder test`, not in a release build");
        return ExitCode::FAILURE;
    }
    // A release build is one bundle carrying its own runtime. A development
    // build is one module per file, sharing the full runtime beside them.
    let entry_path = out_dir.join(&project.entry().out);
    let files: Vec<(PathBuf, String)> = if release {
        // The bundle, and the app's JavaScript files it imports.
        let mut files = vec![(entry_path.clone(), project.release())];
        files.extend(project.scripts.iter().map(|script| (out_dir.join(&script.out), script.contents.clone())));
        files
    } else {
        let mut files: Vec<(PathBuf, String)> =
            project.emit().into_iter().map(|(path, js)| (out_dir.join(path), js)).collect();
        files.push((out_dir.join("runtime.js"), crate::RUNTIME_JS.to_string()));
        // Tests call the test runtime, beside the app's.
        if project.has_tests() {
            files.push((out_dir.join("testing.js"), crate::TESTING_JS.to_string()));
        }
        files
    };
    for (path, contents) in &files {
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(path, contents));
        if let Err(err) = written {
            eprintln!("error: cannot write {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
    }

    let imported = project.modules.len() - 1;
    let also = match imported {
        0 => String::new(),
        1 => " (with 1 imported file)".to_string(),
        n => format!(" (with {n} imported files)"),
    };
    if release {
        let size = files[0].1.len();
        println!("compiled {input} -> {} (release, {size} bytes){also}", entry_path.display());
    } else {
        println!("compiled {input} -> {}{also}", entry_path.display());
    }
    ExitCode::SUCCESS
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("error: {message}\n{USAGE}");
    ExitCode::from(2)
}
