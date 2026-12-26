//! `spidder api openapi.json`: the types and addresses of a FastAPI backend,
//! as a Python file for its pages.
//!
//! It reads a saved description and writes one file, `api.py` unless `--out`
//! names another. It asks no server for anything, and a saved description
//! runs nothing. It replaces only a file it made before, and only once the
//! new one is whole.
//!
//! `spidder api backend.main:app` asks the backend itself: it runs the
//! project's Python, which imports `backend.main`, as uvicorn would. That
//! runs the backend's code, so it happens only for a target typed in this
//! one form, never through a shell, and no other command does it.
//! With `--check` it writes nothing, and fails if the file isn't what the
//! description gives.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use crate::openapi::{self, Generated};

/// The largest description read. The largest public ones are about 12 MB.
const LARGEST: u64 = 50_000_000;

/// How long a backend may take to import before spidder says that it waits.
/// It is never stopped: one that loads a model can need a minute.
const PATIENCE: Duration = Duration::from_secs(5);

pub fn command(args: &[String]) -> ExitCode {
    let mut input = None;
    let mut out = PathBuf::from("api.py");
    let mut check = false;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => match args.next() {
                Some(file) => out = PathBuf::from(file),
                None => return super::usage_error("--out needs a file, e.g. --out web/api.py"),
            },
            "--check" => check = true,
            other if other.starts_with('-') => return super::usage_error(&format!("unknown argument `{other}`")),
            other if input.is_none() => input = Some(other.to_string()),
            other => return super::usage_error(&format!("unexpected argument `{other}`")),
        }
    }
    let Some(input) = input else {
        return super::usage_error(
            "api needs your backend's description, e.g. `spidder api openapi.json`, or its app, e.g. \
             `spidder api backend.main:app`",
        );
    };
    match run(&input, &out, check) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run(input: &str, out: &Path, check: bool) -> Result<(), String> {
    if out.extension().is_none_or(|extension| extension != "py") {
        return Err(format!("{} isn't a Python file. Name one, e.g. --out web/api.py", out.display()));
    }
    // Before anything runs: is there a file to replace, and may it be?
    let base = api_path(out)?;
    let before = own_file(out)?;
    let text = match app_target(input) {
        Some((module, app)) => ask_app(module, app)?,
        None => description(input)?,
    };
    let made = openapi::generate(&text, &base).map_err(|why| format!("cannot use {input}: {why}"))?;
    if check {
        return compare(input, out, before.as_deref(), &made.file);
    }
    let count = |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    if before.as_deref() == Some(made.file.as_str()) {
        println!("{} is up to date.", out.display());
    } else {
        replace(out, &made.file).map_err(|err| format!("cannot write {}: {err}", out.display()))?;
        let types = if made.types == 0 { String::new() } else { format!(" and {}", count(made.types, "type")) };
        let addresses = if made.addresses == 1 { "1 address".to_string() } else { format!("{} addresses", made.addresses) };
        let at = if base.is_empty() { String::new() } else { format!(", at {base}") };
        println!("Wrote {}: {addresses}{types}{at}.", out.display());
    }
    print_notes(&made);
    Ok(())
}

/// Whether the file is what the description gives: all of it, not the hash
/// in its second line, which stays when somebody changes the rest by hand.
fn compare(input: &str, out: &Path, before: Option<&str>, made: &str) -> Result<(), String> {
    let why = match before {
        Some(before) if before == made => {
            println!("{} is up to date.", out.display());
            return Ok(());
        }
        Some(_) => format!("{} isn't what {input} gives", out.display()),
        None => format!("there is no {}", out.display()),
    };
    Err(format!("{why}. To make it, run: spidder api {input} --out {}", out.display()))
}

/// `api-path` in the app's `pyproject.toml`: the one beside the file, or the
/// nearest above it, up to the folder this runs in. A backend and its pages
/// are often two folders of one project, and the setting is the pages'.
fn api_path(out: &Path) -> Result<String, String> {
    let here = std::env::current_dir().map_err(|err| err.to_string())?;
    let beside = here.join(out.parent().unwrap_or(Path::new("")));
    for (i, folder) in beside.ancestors().enumerate() {
        if i > 0 && !folder.starts_with(&here) {
            break;
        }
        if let Some(path) = super::api_path_in(&folder.join("pyproject.toml"))? {
            return Ok(path);
        }
    }
    Ok(String::new())
}

/// The description's text.
fn description(input: &str) -> Result<String, String> {
    if input.starts_with("http://") || input.starts_with("https://") {
        return Err(
            "spidder api reads a saved file, not an address. Save the description first, e.g. \
             `curl -o openapi.json http://127.0.0.1:8000/openapi.json`"
                .to_string(),
        );
    }
    let size = fs::metadata(input).map_err(|_| {
        let hint = if input.contains(':') { ". For an app, write its module and its name: backend.main:app" } else { "" };
        format!("cannot find {input}{hint}")
    })?;
    if !size.is_file() {
        return Err(format!("{input} is not a file"));
    }
    if size.len() > LARGEST {
        return Err(format!("{input} is over {} MB, too large for a description", LARGEST / 1_000_000));
    }
    let bytes = fs::read(input).map_err(|err| format!("cannot read {input}: {err}"))?;
    let text = String::from_utf8(bytes).map_err(|_| {
        // PowerShell's `>` writes UTF-16.
        format!("{input} isn't UTF-8 text. Save it with `curl -o openapi.json ...`, not with `>`")
    })?;
    Ok(text.strip_prefix('\u{feff}').map(str::to_string).unwrap_or(text))
}

/// The module and the name in `backend.main:app`. Plain Python names and
/// nothing else, so a target can't be an option, a path or code.
fn app_target(input: &str) -> Option<(&str, &str)> {
    let name = |text: &str| {
        !text.is_empty()
            && !text.starts_with(|c: char| c.is_ascii_digit())
            && text.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
    };
    let (module, app) = input.split_once(':')?;
    (module.split('.').all(name) && name(app)).then_some((module, app))
}

/// Writes the app's description to what was its standard output. The
/// backend's own prints go to the terminal instead.
///
/// It ends at once, whatever threads the backend started, so what those
/// prints left to write is written first.
///
/// It imports what it needs itself before the folder it runs in can be
/// imported from, so a `json.py` there isn't used for Python's own.
const ASK: &str = r#"
import sys
sys.path = [path for path in sys.path if path]
import importlib, json, os
answer = os.fdopen(os.dup(1), "w", encoding="utf-8")
os.dup2(2, 1)
sys.path.insert(0, os.getcwd())
module, name = sys.argv[1:]
app = getattr(importlib.import_module(module), name, None)
if app is None:
    sys.exit(f"{module} has no `{name}`")
if not callable(getattr(app, "openapi", None)):
    sys.exit(f"{module}:{name} isn't a FastAPI app. Its type is {type(app).__name__}")
json.dump(app.openapi(), answer)
answer.flush()
print(end="", flush=True)
os._exit(0)
"#;

/// The description, from the app. This runs the backend's code.
fn ask_app(module: &str, app: &str) -> Result<String, String> {
    let python = python();
    println!("Running {module} in {} to read its description.", python.display());
    let _ = std::io::stdout().flush();
    let mut child = Command::new(&python)
        .args(["-c", ASK, module, app])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|err| {
            format!("cannot run {}: {err}. Or save the description, and use `spidder api openapi.json`", python.display())
        })?;
    // Tells the developer while this thread reads. It ends when `answered` is
    // dropped, on any way out of here.
    let (answered, waiting) = mpsc::channel::<()>();
    let slow = format!(
        "Still waiting for {module} to be imported. If it never ends, something in it runs on import, such as \
         uvicorn.run(...) outside `if __name__ == \"__main__\":`. Ctrl+C stops it."
    );
    std::thread::spawn(move || {
        if waiting.recv_timeout(PATIENCE) == Err(mpsc::RecvTimeoutError::Timeout) {
            eprintln!("{slow}");
        }
    });
    let mut text = Vec::new();
    let read = child.stdout.take().expect("a pipe").take(LARGEST + 1).read_to_end(&mut text);
    if text.len() as u64 > LARGEST {
        let _ = child.kill();
        let _ = child.wait();
        return Err(format!("the description of {module}:{app} is over {} MB", LARGEST / 1_000_000));
    }
    let status = child.wait().map_err(|err| err.to_string())?;
    drop(answered);
    if !status.success() || read.is_err() {
        return Err(format!(
            "cannot read the description of {module}:{app}: Python said why, above. Run this from the folder you \
             start the backend from. Or save the description from the running backend, and use \
             `spidder api openapi.json`"
        ));
    }
    String::from_utf8(text).map_err(|_| format!("the description of {module}:{app} isn't UTF-8 text"))
}

/// The project's Python: the environment that is active, else the one
/// spidder is installed in, else the one on the path.
fn python() -> PathBuf {
    let within = |folder: &Path| {
        let file = if cfg!(windows) { "python.exe" } else { "python" };
        Some(folder.join(file)).filter(|python| python.is_file())
    };
    let active = std::env::var_os("VIRTUAL_ENV")
        .and_then(|env| within(&Path::new(&env).join(if cfg!(windows) { "Scripts" } else { "bin" })));
    let own = || within(std::env::current_exe().ok()?.parent()?);
    active.or_else(own).unwrap_or_else(|| PathBuf::from(if cfg!(windows) { "python" } else { "python3" }))
}

/// What the file holds now, if spidder made it. None if there is none yet,
/// and an error for anything else: that is somebody's own work.
fn own_file(out: &Path) -> Result<Option<String>, String> {
    let bytes = match fs::read(out) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound && fs::symlink_metadata(out).is_err() => return Ok(None),
        Err(err) => return Err(format!("cannot read {}: {err}", out.display())),
    };
    if !bytes.starts_with(openapi::HEADER.as_bytes()) {
        return Err(format!(
            "{} wasn't made by spidder api, so it was left alone. Move it, or name another file with --out",
            out.display()
        ));
    }
    // Git on Windows may have changed its line ends.
    Ok(Some(String::from_utf8_lossy(&bytes).replace("\r\n", "\n")))
}

/// Swap the new file in whole. One written in place could be read, or left,
/// half done.
fn replace(out: &Path, text: &str) -> std::io::Result<()> {
    let name = out.file_name().unwrap_or_default().to_string_lossy();
    let part = out.with_file_name(format!(".{name}.{}.part", std::process::id()));
    let write = || {
        // Never through a link, nor over a file that is there.
        let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&part)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(&part, out)
    };
    let written = write();
    if written.as_ref().is_err_and(|err| err.kind() != std::io::ErrorKind::AlreadyExists) {
        let _ = fs::remove_file(&part);
    }
    written
}

/// What the developer should know, each once, with the routes it is about.
fn print_notes(made: &Generated) {
    const MOST: usize = 8;
    for (note, routes) in &made.notes {
        println!("\nnote: {note}");
        for route in routes.iter().take(MOST) {
            println!("  {route}");
        }
        if routes.len() > MOST {
            println!("  and {} more", routes.len() - MOST);
        }
    }
}
