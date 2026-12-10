//! `spidderc` — compile a Python component file to a JavaScript module, or
//! serve it with live reload while you work on it.
//!
//! Thin wrapper so the compiler is usable before the Python CLI exists.

mod dev;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "usage:
  spidderc <component.py> [--out-dir DIR] [--release]     compile to DIR (default: dist)
  spidderc dev <component.py> [--port N] [--component NAME]
                                                          serve with live reload
  spidderc explain <component.py>                         show what each value updates
  spidderc runtime [--out-dir DIR] [--release]            write the runtime alone";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        None | Some("-h" | "--help") => {
            eprintln!("{USAGE}");
            ExitCode::from(2)
        }
        Some("dev") => dev_command(&args[1..]),
        Some("explain") => explain_command(&args[1..]),
        Some("runtime") => runtime_command(&args[1..]),
        Some(_) => build_command(&args),
    }
}

/// `spidderc dev app.py`: serve, recompile on save, reload the browser.
fn dev_command(args: &[String]) -> ExitCode {
    let mut input = None;
    let mut port = 8000u16;
    let mut component = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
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
    let Some(input) = input else {
        return usage_error("dev needs a component file");
    };
    if !input.is_file() {
        eprintln!("error: cannot read {}", input.display());
        return ExitCode::FAILURE;
    }

    match dev::serve(dev::Options { input, port, component }) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

/// `spidderc explain app.py`: print each live value and the wires it drives.
fn explain_command(args: &[String]) -> ExitCode {
    let [input] = args else {
        return usage_error("explain needs exactly one component file");
    };
    // Loaded with the files it imports, so their components can be called.
    match spidder_compiler::project::Project::load(Path::new(input)) {
        Ok(project) => {
            let entry = project.entry();
            print!(
                "{}",
                spidder_compiler::explain::explain_module(&entry.analysis.ir, &entry.source, input)
            );
            ExitCode::SUCCESS
        }
        Err(report) => {
            eprintln!("{report}");
            ExitCode::FAILURE
        }
    }
}

/// `spidderc runtime`: write the whole runtime, minified with `--release`.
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
        spidder_compiler::minify::minify(spidder_compiler::RUNTIME_JS)
    } else {
        spidder_compiler::RUNTIME_JS.to_string()
    };
    let path = out_dir.join("runtime.js");
    if let Err(err) = std::fs::create_dir_all(&out_dir).and_then(|()| std::fs::write(&path, runtime)) {
        eprintln!("error: cannot write {}: {err}", path.display());
        return ExitCode::FAILURE;
    }
    println!("wrote {}", path.display());
    ExitCode::SUCCESS
}

/// `spidderc app.py --out-dir dist`: write the module and the runtime.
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
    let project = match spidder_compiler::project::Project::load(Path::new(&input)) {
        Ok(project) => project,
        Err(report) => {
            eprintln!("{report}");
            return ExitCode::FAILURE;
        }
    };

    // A release build is one bundle carrying its own runtime. A development
    // build is one module per file, sharing the full runtime beside them.
    let entry_path = out_dir.join(&project.entry().out);
    let files: Vec<(PathBuf, String)> = if release {
        vec![(entry_path.clone(), project.release())]
    } else {
        let mut files: Vec<(PathBuf, String)> =
            project.emit().into_iter().map(|(path, js)| (out_dir.join(path), js)).collect();
        files.push((out_dir.join("runtime.js"), spidder_compiler::RUNTIME_JS.to_string()));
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
