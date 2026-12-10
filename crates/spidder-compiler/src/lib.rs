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

pub mod analyse;
pub mod codegen;
pub mod error;
pub mod explain;
pub mod ir;

pub use error::{CompileError, ErrorKind};
pub use ir::{ComponentIR, ModuleIR};

/// Compile Python component source to a JavaScript ES module exporting one
/// function per component.
pub fn compile(source: &str) -> Result<String, CompileError> {
    let module = analyse::analyse(source)?;
    Ok(codegen::emit(&module))
}

/// Compile, rendering any error as a report with the Python line and column.
pub fn compile_or_report(source: &str, filename: &str) -> Result<String, String> {
    compile(source).map_err(|err| err.report(source, filename))
}

/// The runtime that generated modules import. Written out beside the output.
pub const RUNTIME_JS: &str = include_str!("runtime.js");
