//! spidder — compiles a typed subset of Python UI components to surgical-DOM code.
//!
//! The pipeline is deliberately split so the emission target can change without
//! touching the analysis:
//!
//! ```text
//! Python source
//!   -> ruff_python_parser   (off the shelf)
//!   -> analyse::analyse     ModuleIR: one ComponentIR per component  <- the moat
//!   -> codegen::emit        JavaScript (V1) / WASM (V2)
//! ```
//!
//! V1 emits JavaScript on purpose: it is readable, debuggable in DevTools, and
//! validates the whole developer experience at a fraction of the cost of a WASM
//! backend. The rendering model is already final — real DOM nodes wired to
//! signals, one effect per dynamic value, no virtual DOM and no diffing.
//!
//! `ARCHITECTURE.md`, beside `src/`, maps every file and says where to make
//! common changes.

pub mod analyse;
pub mod bundle;
pub mod check;
pub mod class_names;
mod style_names;
pub mod cli;
pub mod codegen;
pub mod deprecated;
pub mod error;
pub mod explain;
pub mod fields;
pub mod inspect;
pub mod library;
pub mod lint;
pub mod minify;
pub mod openapi;
pub mod project;
pub mod sourcemap;
pub mod ir;

pub use error::{CompileError, ErrorKind};
pub use ir::{ComponentIR, ModuleIR};

/// Compile Python component source to a JavaScript ES module exporting one
/// function per component.
pub fn compile(source: &str) -> Result<String, CompileError> {
    let module = analyse::analyse(source)?;
    Ok(sourcemap::strip(&codegen::emit(&module)))
}

/// Compile Python component source to a release bundle: one minified ES
/// module holding the components, only the runtime they use, and the
/// public API (`mount`, `signal`, `effect`). It imports nothing.
pub fn compile_release(source: &str) -> Result<String, CompileError> {
    let module = analyse::analyse(source)?;
    let bundled = bundle::Module {
        id: "app".into(),
        code: codegen::emit_bundled(&module),
        exports: module.components.iter().map(|c| codegen::js_name(&c.name)).collect(),
        imports: Vec::new(),
        // One file, at the top of the output: its `@js` paths hold as written.
        scripts: module
            .definitions
            .iter()
            .filter_map(|definition| match definition {
                ir::Definition::Js { name, module, export, .. } => {
                    Some((module.clone(), export.clone(), codegen::js_name(name)))
                }
                _ => None,
            })
            .collect(),
    };
    Ok(sourcemap::strip(&bundle::release(RUNTIME_JS, &[bundled])))
}

/// Compile, rendering any error as a report with the Python line and column.
pub fn compile_or_report(source: &str, filename: &str) -> Result<String, String> {
    compile(source).map_err(|err| err.report(source, filename))
}

/// The runtime that generated modules import. Written out beside the output.
pub const RUNTIME_JS: &str = include_str!("runtime.js");

/// The test runtime that test files import, beside `runtime.js`. Never part
/// of an app: only a file of tests imports it.
pub const TESTING_JS: &str = include_str!("testing.js");
