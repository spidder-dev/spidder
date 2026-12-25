//! Import lines: what a file imports from which module, and the components
//! it can then call.

use super::*;

/// A `from module import name, other as alias` line.
#[derive(Debug, Clone)]
pub struct ImportLine {
    /// The module as written, with one leading dot per relative level:
    /// `ui`, `components.ui`, `.ui`, `..shared`.
    pub module: String,
    pub names: Vec<ImportedName>,
}

/// One name on an import line.
#[derive(Debug, Clone)]
pub struct ImportedName {
    /// The name in the other module.
    pub name: String,
    /// The name in this one: the same, or the `as` alias.
    pub local: String,
    /// Byte offset of the name, for errors.
    pub at: u32,
}

/// Every top-level `from ... import ...` line in `source`.
pub fn import_lines(source: &str) -> Result<Vec<ImportLine>, CompileError> {
    let parsed = ruff_python_parser::parse_module(source).map_err(|err| {
        CompileError::new(ErrorKind::Syntax(err.error.to_string()), err.location.start())
    })?;
    let mut lines = Vec::new();
    for stmt in parsed.suite() {
        let Stmt::ImportFrom(import) = stmt else { continue };
        let mut module = ".".repeat(import.level as usize);
        if let Some(name) = &import.module {
            module.push_str(name.as_str());
        }
        let names = import
            .names
            .iter()
            .map(|alias| ImportedName {
                name: alias.name.to_string(),
                local: alias.asname.as_ref().unwrap_or(&alias.name).to_string(),
                at: alias.range().start().to_u32(),
            })
            .collect();
        lines.push(ImportLine { module, names });
    }
    Ok(lines)
}

/// Every top-level `import x` or `import x.y as z` of a module that is not
/// Python's or spidder's: (the module, the byte offset of its name). The
/// project's own modules are imported by name, not whole.
pub fn whole_module_imports(source: &str) -> Result<Vec<(String, u32)>, CompileError> {
    let parsed = ruff_python_parser::parse_module(source).map_err(|err| {
        CompileError::new(ErrorKind::Syntax(err.error.to_string()), err.location.start())
    })?;
    let mut modules = Vec::new();
    for stmt in parsed.suite() {
        let Stmt::Import(import) = stmt else { continue };
        for alias in &import.names {
            let module = alias.name.to_string();
            if !is_library_module(&module) && module != "dataclasses" && !module.starts_with("spidder") {
                modules.push((module, alias.range().start().to_u32()));
            }
        }
    }
    Ok(modules)
}

/// Where `source` imports `spidder.server`, which runs on the server, if it
/// does: `from spidder.server import x`, `from spidder import server` or
/// `import spidder.server`.
pub(super) fn server_import(source: &str) -> Result<Option<TextSize>, CompileError> {
    let parsed = ruff_python_parser::parse_module(source).map_err(|err| {
        CompileError::new(ErrorKind::Syntax(err.error.to_string()), err.location.start())
    })?;
    Ok(parsed.suite().iter().find_map(|stmt| match stmt {
        Stmt::ImportFrom(import) if import.level == 0 => match import.module.as_ref()?.as_str() {
            "spidder.server" => Some(import.module.as_ref()?.range().start()),
            "spidder" => import.names.iter().find(|alias| &alias.name == "server").map(|alias| alias.range().start()),
            _ => None,
        },
        Stmt::Import(import) => {
            import.names.iter().find(|alias| &alias.name == "spidder.server").map(|alias| alias.range().start())
        }
        _ => None,
    }))
}

/// Every top-level `import math` or `import math as m` of a module of
/// Python's standard library that spidder compiles: (the name this file
/// reaches it by, the module). `import urllib.parse` is reached as
/// `urllib.parse`. `dataclasses` is not one: its names are imported.
pub(super) fn library_modules(source: &str) -> Result<Vec<(String, String)>, CompileError> {
    let parsed = ruff_python_parser::parse_module(source).map_err(|err| {
        CompileError::new(ErrorKind::Syntax(err.error.to_string()), err.location.start())
    })?;
    let mut modules = Vec::new();
    for stmt in parsed.suite() {
        let Stmt::Import(import) = stmt else { continue };
        for alias in &import.names {
            let module = alias.name.to_string();
            if module != "dataclasses" && is_library_module(&module) {
                let local = alias.asname.as_ref().map_or_else(|| module.clone(), |name| name.to_string());
                modules.push((local, module));
            }
        }
    }
    Ok(modules)
}

/// Every top-level `import locale` or `import os.path as p` of a module that
/// spidder does not compile (not Python's that it compiles, not spidder's):
/// (the name this file reaches it by, the module). Its functions cannot run
/// in the browser; importing it is no error, as a file may import a module
/// for its type hints only.
pub(super) fn foreign_modules(source: &str) -> Result<Vec<(String, String)>, CompileError> {
    let parsed = ruff_python_parser::parse_module(source).map_err(|err| {
        CompileError::new(ErrorKind::Syntax(err.error.to_string()), err.location.start())
    })?;
    let mut modules = Vec::new();
    for stmt in parsed.suite() {
        let Stmt::Import(import) = stmt else { continue };
        for alias in &import.names {
            let module = alias.name.to_string();
            if is_library_module(&module) || module.starts_with("spidder") {
                continue;
            }
            // `import os.path` reaches it as `os`.
            let local = alias.asname.as_ref().map_or_else(|| module.split('.').next().unwrap_or_default().to_string(), |name| name.to_string());
            modules.push((local, module));
        }
    }
    Ok(modules)
}

/// A component defined in another file, as this file imports it.
#[derive(Clone)]
pub struct Imported {
    /// The module it comes from, as written in the import line.
    pub module: String,
    /// Its name there.
    pub name: String,
    /// Its name here.
    pub local: String,
    pub signature: Signature,
}

/// Where `local` is named in an import line, for errors.
pub(super) fn import_offset(source: &str, local: &str) -> TextSize {
    import_lines(source)
        .ok()
        .and_then(|lines| {
            lines.into_iter().flat_map(|line| line.names).find(|name| name.local == local)
        })
        .map_or(TextSize::new(0), |name| TextSize::new(name.at))
}
