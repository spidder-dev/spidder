//! `spidderc` — compile a Python component file to a JavaScript module.
//!
//! Thin wrapper so the compiler is usable before the Python CLI exists.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(input) = args.next() else {
        eprintln!("usage: spidderc <component.py> [--out-dir DIR]");
        return ExitCode::from(2);
    };

    let mut out_dir = PathBuf::from("dist");
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--out-dir" => match args.next() {
                Some(dir) => out_dir = PathBuf::from(dir),
                None => {
                    eprintln!("error: --out-dir needs a directory");
                    return ExitCode::from(2);
                }
            },
            other => {
                eprintln!("error: unknown argument `{other}`");
                return ExitCode::from(2);
            }
        }
    }

    let source = match std::fs::read_to_string(&input) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("error: cannot read {input}: {err}");
            return ExitCode::FAILURE;
        }
    };

    let module = match spidder_compiler::compile_or_report(&source, &input) {
        Ok(js) => js,
        Err(report) => {
            eprintln!("{report}");
            return ExitCode::FAILURE;
        }
    };

    let stem = Path::new(&input).file_stem().unwrap_or_default().to_string_lossy().to_string();
    if let Err(err) = std::fs::create_dir_all(&out_dir) {
        eprintln!("error: cannot create {}: {err}", out_dir.display());
        return ExitCode::FAILURE;
    }

    let module_path = out_dir.join(format!("{stem}.js"));
    let runtime_path = out_dir.join("runtime.js");
    for (path, contents) in
        [(&module_path, module.as_str()), (&runtime_path, spidder_compiler::RUNTIME_JS)]
    {
        if let Err(err) = std::fs::write(path, contents) {
            eprintln!("error: cannot write {}: {err}", path.display());
            return ExitCode::FAILURE;
        }
    }

    println!("compiled {input} -> {}", module_path.display());
    ExitCode::SUCCESS
}
