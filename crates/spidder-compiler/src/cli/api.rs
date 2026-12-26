//! `spidder api openapi.json`: the types and addresses of a FastAPI backend,
//! as a Python file for its pages.
//!
//! It reads a saved description and writes one file, `api.py` unless `--out`
//! names another. It asks no server for anything and runs nothing. It
//! replaces only a file it made before, and only once the new one is whole.
//! With `--check` it writes nothing, and fails if the file isn't what the
//! description gives.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use crate::openapi::{self, Generated};

/// The largest description read. The largest public ones are about 12 MB.
const LARGEST: u64 = 50_000_000;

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
        return super::usage_error("api needs your backend's description, e.g. `spidder api openapi.json`");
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
    let made = openapi::generate(&description(input)?).map_err(|why| format!("cannot use {input}: {why}"))?;
    let before = own_file(out)?;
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
        println!("Wrote {}: {addresses}{types}.", out.display());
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

/// The description's text.
fn description(input: &str) -> Result<String, String> {
    if input.starts_with("http://") || input.starts_with("https://") {
        return Err(
            "spidder api reads a saved file, not an address. Save the description first, e.g. \
             `curl -o openapi.json http://127.0.0.1:8000/openapi.json`"
                .to_string(),
        );
    }
    let size = fs::metadata(input).map_err(|_| format!("cannot find {input}"))?;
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
