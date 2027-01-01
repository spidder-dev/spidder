//! Stage 2 — component analysis.
//!
//! Walks the Python AST and produces a `ComponentIR`: which values are
//! reactive, which DOM node each one feeds, and which handlers write back. The
//! compile-time dependency discovery done here is what lets the runtime skip
//! both a virtual tree and dependency arrays.
//!
//! The analyser also decides where Python and JavaScript semantics differ —
//! truthiness, equality, the meaning of `+` — using a small kind inference:
//! a signal's kind comes from its initial value, so `state([])` holds a list,
//! and a prop's kind comes from its type hint, so `items: list` holds one too.
//!
//! A file may hold several components. Their signatures are collected first,
//! so a component can use one defined further down, as Python allows, and
//! every call is checked against the signature it calls.

use std::cell::RefCell;

use ruff_python_ast::{self as ast, Expr as PyExpr, Stmt};
use ruff_text_size::{Ranged, TextSize};

use crate::error::{CompileError, ErrorKind};
use crate::ir::{
    Clipboard, Action, Arg, ArithOp, Definition, Builder, Builtin, Callback, Choice, CompareOp, ComponentIR, DictEntry, Expr, Fetch, Handler, Index,
    Lifecycle, LifecycleKind, LogicalOp, ModuleIR, ModuleImport, Node, Origin, PageTitle, Prop, PropRole,
    RequestOptions, Send, Signal, Stream, UniqueId, Use,
};
use crate::lint::Warning;

mod builtins;
mod class_brackets;
mod classes;
mod component;
mod component_call;
mod errors;
mod events;
mod expr;
mod functions;
mod imports;
mod kinds;
mod matching;
mod names;
mod newlines;
mod own;
mod partial;
mod records;
mod router;
mod same_name;
mod signature;
mod statements;
mod styles;
mod targets;
mod testing;
mod view;

pub use imports::{import_lines, whole_module_imports, ImportLine, ImportedName, Imported};
pub(crate) use names::ELEMENTS;
pub use names::{is_library_module, is_url_attr, ENUMERATED_ATTRS, MEDIA_PROPS, MEDIA_VALUE_EVENTS};
pub use signature::Signature;
pub(crate) use styles::css_name;
pub use testing::is_test_file;

use errors::*;
use imports::*;
use kinds::*;
use names::*;
use signature::*;
use targets::*;

/// Parse `source` and analyse every `@component` function it contains.
///
/// For a single file. A file that uses components from another file needs
/// their signatures: see `analyse_module`, and `project` for loading files.
pub fn analyse(source: &str) -> Result<ModuleIR, CompileError> {
    let ir = analyse_module(source, &[])?.ir;
    if ir.components.is_empty() {
        return Err(CompileError::new(ErrorKind::NoComponent, TextSize::new(0)));
    }
    Ok(ir)
}

/// One analysed file: its IR, and the signatures other files need to call
/// its components.
pub struct Analysis {
    pub ir: ModuleIR,
    pub signatures: Vec<Signature>,
    /// The warnings that need what only the analyser knows, in the order of
    /// the file. `lint` finds the others, from the IR.
    pub warnings: Vec<Warning>,
}

/// Analyse `source`, which may call the `imported` components.
pub fn analyse_module(source: &str, imported: &[Imported]) -> Result<Analysis, CompileError> {
    analyse_module_all(source, imported).map_err(|mut errors| errors.swap_remove(0))
}

/// As `analyse_module`, but with every error it can find rather than the
/// first, for `spidder check` and editors. Components and helper functions
/// are checked one by one, each against every signature, so an error in one
/// does not hide an error in the next. An error before that (a syntax error,
/// an import, a signature, a constant) stops there, because what follows
/// would be checked against something wrong. Never empty, and the first
/// error is the one `analyse_module` gives.
pub fn analyse_module_all(source: &str, imported: &[Imported]) -> Result<Analysis, Vec<CompileError>> {
    match analyse_module_partly(source, imported) {
        Ok((analysis, errors)) if errors.is_empty() => Ok(analysis),
        Ok((_, errors)) => Err(errors),
        Err(error) => Err(vec![error]),
    }
}

/// As `analyse_module_all`, keeping what can be kept when a component or
/// helper function has an error: every signature, so files that import
/// this one can still be checked, and the components and helpers that had
/// none. An `Err` is an error before the bodies, where nothing is kept.
pub fn analyse_module_partly(source: &str, imported: &[Imported]) -> Result<(Analysis, Vec<CompileError>), CompileError> {
    analyse_file_partly(source, imported, false)
}

/// As `analyse_module_partly`, for a test file (`test_*.py`): its
/// `def test_...()` functions are tests, which may use `spidder.testing`
/// and `assert`.
pub fn analyse_test_module_partly(source: &str, imported: &[Imported]) -> Result<(Analysis, Vec<CompileError>), CompileError> {
    analyse_file_partly(source, imported, true)
}

fn analyse_file_partly(source: &str, imported: &[Imported], tests: bool) -> Result<(Analysis, Vec<CompileError>), CompileError> {
    let parsed = ruff_python_parser::parse_module(source).map_err(|err| {
        CompileError::new(ErrorKind::Syntax(err.error.to_string()), err.location.start())
    })?;
    let mut suite = parsed.into_suite();
    newlines::rewrite(source, &mut suite);
    class_brackets::rewrite(&mut suite)?;
    partial::rewrite(&mut suite)?;
    Ok(first_pass(source, imported, &suite, tests)?.bodies())
}

/// Pass 1's results: every signature, and what pass 2 checks against them.
struct FirstPass<'s> {
    imported: &'s [Imported],
    functions: Vec<&'s ast::StmtFunctionDef>,
    tops: Vec<Top<'s>>,
    signatures: Vec<Signature>,
    imported_count: usize,
    library: Vec<(String, usize)>,
    constants: Vec<(String, usize)>,
    modules: Vec<(String, String)>,
    dataclasses: Vec<(String, String)>,
    /// Names imported from `spidder.testing`: (local name, name there).
    testing: Vec<(String, String)>,
    /// Whether this is a test file.
    tests: bool,
    /// The helpers of a test file that wait.
    waiting: Vec<String>,
    /// Each top-level definition's value, and where its first signature is.
    values: Vec<Option<Expr>>,
    class_values: Vec<Option<classes::ClassValues>>,
    first: Vec<usize>,
    shared: Vec<Signal>,
    unresolved: Vec<(String, String)>,
    /// Packages imported whole: (the name this file reaches it by, the module).
    packages: Vec<(String, String)>,
}

/// Every signature, constant and import of a parsed file: what each body is
/// checked against.
fn first_pass<'s>(source: &str, imported: &'s [Imported], suite: &'s [Stmt], tests: bool) -> Result<FirstPass<'s>, CompileError> {
    let mut functions = Vec::new();
    let mut tops: Vec<Top> = Vec::new();
    for stmt in suite {
        if let Some(func) = component_function(stmt)? {
            functions.push(func);
        } else if let Some(top) = top_definition(stmt)? {
            // In a test file, `def test_...()` is a test.
            tops.push(match top {
                Top::Function(func) if tests && func.name.starts_with("test_") => Top::Test(func),
                other => other,
            });
        }
    }
    // A file may hold nothing but imports, as a package's `__init__.py`
    // often does: the file that is compiled is checked for a component.

    // Imported components come first, under the names this file uses.
    let mut signatures: Vec<Signature> = Vec::new();
    for import in imported {
        if let Some(taken) = reserved(&import.local) {
            let at = import_offset(source, &import.local);
            return Err(CompileError::new(
                ErrorKind::ReservedComponentName { name: import.local.clone(), taken },
                at,
            ));
        }
        let mut signature = import.signature.clone();
        signature.name = import.local.clone();
        signatures.push(signature);
    }
    let imported_count = signatures.len();

    // `from urllib.parse import quote`: Python's own functions, by the names
    // this file gives them.
    let mut library: Vec<(String, usize)> = Vec::new();
    let mut constants: Vec<(String, usize)> = Vec::new();
    // `import math`: its functions and values, as `math.sqrt(x)` and `math.pi`.
    let modules = library_modules(source)?;
    let mut dataclasses: Vec<(String, String)> = Vec::new();
    let mut testing: Vec<(String, String)> = Vec::new();
    if let Some(at) = server_import(source)? {
        return Err(CompileError::new(ErrorKind::ServerInBrowser, at));
    }
    for line in import_lines(source)? {
        // `from spidder.testing import render, click`: in a test file only.
        if line.module == "spidder.testing" {
            for name in line.names {
                if !tests {
                    return Err(CompileError::new(ErrorKind::TestingOutsideTestFile, TextSize::new(name.at)));
                }
                // `Screen` and `Element` are for type hints: nothing to call.
                if testing::TYPES.contains(&name.name.as_str()) {
                    continue;
                }
                if !testing::TESTING.iter().any(|testing| testing.python == name.name) {
                    let supported: Vec<String> =
                        testing::TESTING.iter().map(|testing| format!("`{}`", testing.python)).collect();
                    let suggestion = crate::error::closest(
                        &name.name,
                        testing::TESTING.iter().map(|testing| testing.python).chain(testing::TYPES.iter().copied()),
                    );
                    return Err(CompileError::new(
                        ErrorKind::UnknownTestingName { name: name.name, supported: supported.join(", ") },
                        TextSize::new(name.at),
                    )
                    .suggest(suggestion));
                }
                testing.push((name.local, name.name));
            }
            continue;
        }
        if !is_library_module(&line.module) {
            continue;
        }
        // `from dataclasses import dataclass, replace`: by the names this file gives them.
        if line.module == "dataclasses" {
            for name in line.names {
                if !DATACLASSES.contains(&name.name.as_str()) {
                    let supported: Vec<String> = DATACLASSES.iter().map(|name| format!("`{name}`")).collect();
                    let suggestion = crate::error::closest(&name.name, DATACLASSES.iter().copied());
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedLibraryName {
                            module: line.module.clone(),
                            name: name.name,
                            supported: supported.join(", "),
                        },
                        TextSize::new(name.at),
                    )
                    .suggest(suggestion));
                }
                dataclasses.push((name.local, name.name));
            }
            continue;
        }
        for name in line.names {
            let function = LIBRARY
                .iter()
                .position(|function| function.module == line.module && function.name == name.name);
            let constant = LIBRARY_CONSTANTS
                .iter()
                .position(|constant| constant.module == line.module && constant.name == name.name);
            match (function, constant) {
                (Some(index), _) => library.push((name.local, index)),
                (None, Some(index)) => constants.push((name.local, index)),
                (None, None) => {
                    return Err(unsupported_library_name(&line.module, &name.name, TextSize::new(name.at)));
                }
            }
        }
    }

    // Pass 1: every signature, so calls can be checked in any order.
    for func in &functions {
        let signature = signature(func, source)?;
        if signatures.iter().any(|existing| existing.name == signature.name) {
            return Err(CompileError::new(
                ErrorKind::DuplicateComponent { name: signature.name },
                func.range().start(),
            ));
        }
        signatures.push(signature);
    }
    // Whether each local component renders one element. Imported ones were
    // worked out in their own file, where their own calls make sense.
    for index in imported_count..signatures.len() {
        signatures[index].single = renders_one_element(&signatures, index, &mut Vec::new());
    }

    // Constants, shared state and helper signatures, top to bottom: as in
    // Python, a constant or a default can only use what is defined above it.
    // Shared state defines two names, its value and its setter.
    // Names imported from a file that was not given to us, or from a package:
    // using one is an error that says where it should run.
    let unresolved: Vec<(String, String)> = import_lines(source)?
        .into_iter()
        .filter(|line| line.module != "spidder" && line.module != "spidder.testing" && !is_library_module(&line.module))
        .flat_map(|line| {
            line.names.into_iter().map(move |name| (name.local, line.module.clone()))
        })
        .filter(|(local, _)| !imported.iter().any(|import| &import.local == local))
        .collect();
    let packages = package_imports(source)?;

    let later: Vec<String> = tops.iter().flat_map(|top| top.names()).map(str::to_string).collect();
    // Helpers that read `theme()`, here or through an imported one: a view
    // that shows what one returns follows the theme.
    let imported_theme: Vec<String> =
        signatures.iter().filter(|signature| reads_theme(signature)).map(|signature| signature.name.clone()).collect();
    let themed = theme_helpers(&tops, &imported_theme);
    let waiting = if tests { testing::waiting_helpers(&tops, &testing) } else { Vec::new() };
    // `global COUNT` in a helper: a constant of this file, which it sets.
    let mut globals = Vec::new();
    for top in &tops {
        if let Top::Function(func) = top {
            statements::global_names(&func.body, &mut globals);
        }
    }
    // For each top-level definition: its value (a constant's, or shared
    // state's initial value), and where its first signature is.
    let mut values: Vec<Option<Expr>> = Vec::new();
    // A class's defaults, class attributes and members.
    let mut class_values: Vec<Option<classes::ClassValues>> = Vec::new();
    let mut first: Vec<usize> = Vec::new();
    let mut defined = 0;
    for top in &tops {
        for name in top.names() {
            if let Some(taken) = reserved(name) {
                return Err(CompileError::new(ErrorKind::ReservedName { name: name.to_string(), taken }, top.at()));
            }
            if signatures.iter().any(|existing| existing.name == name) {
                return Err(CompileError::new(ErrorKind::DuplicateComponent { name: name.to_string() }, top.at()));
            }
        }
        let rest = &later[defined..];
        let above = |err: CompileError| match &err.kind {
            ErrorKind::UnknownName { name, .. } if rest.contains(name) => CompileError::new(
                ErrorKind::UsedBeforeDefined { name: name.clone() },
                err.offset,
            ),
            _ => err,
        };
        let signature = |name: &str, defines| Signature {
            name: name.to_string(),
            params: Vec::new(),
            returns: None,
            single: false,
            defines,
            class: None,
        };
        let mut analyser = Analyser::new(&signatures);
        analyser.unresolved = &unresolved;
        analyser.packages = &packages;
        analyser.library = &library;
        analyser.constants = &constants;
        analyser.modules = &modules;
        analyser.dataclasses = &dataclasses;
        analyser.testing = &testing;
        analyser.test_file = tests;
        analyser.waiting = &waiting;
        let (value, made) = match top {
            Top::Constant { name, value, .. } => {
                let python = value;
                let value = analyser.expr(value).map_err(above)?;
                // Worked out once, as the page loads: it would never follow the theme.
                if let Some((at, function)) = theme_read(python).filter(|(_, function)| !analyser.builtin_yields(function)) {
                    let (when, example) = match function {
                        "theme" => ("the page turns light or dark", "dark = theme() == \"dark\""),
                        _ => ("the visitor chooses", "picked = theme_choice()"),
                    };
                    return Err(CompileError::new(ErrorKind::ThemeAtTop { name: name.to_string(), function, when, example }, at));
                }
                // A helper may set it to a value of another kind.
                let changes = globals.iter().any(|(global, _)| global == name);
                let kind = if changes { Kind::Unknown } else { analyser.kind(&value) };
                let float = !changes && analyser.floaty(&value);
                (Some(value), vec![signature(name, Defines::Constant(kind, float))])
            }
            Top::Function(func) => {
                let params = helper_params(func, &analyser).map_err(above)?;
                let name = func.name.to_string();
                let float = analyser.float_returns(func);
                let theme = themed.contains(&name);
                (None, vec![Signature { name, params, returns: None, single: false, defines: Defines::Function(float, theme), class: None }])
            }
            // Run by `spidder test`, not called.
            Top::Test(func) => (None, vec![signature(func.name.as_str(), Defines::Test)]),
            // A call to the class is checked as a helper's: against its
            // `__init__`, or a record's fields.
            Top::Class(top) => {
                let (info, params, made) = analyser.resolve_class(top).map_err(above)?;
                let defines = if info.form == classes::Form::Record { Defines::Record } else { Defines::Class };
                class_values.push(Some(made));
                let name = top.class.name.to_string();
                (None, vec![Signature { name, params, returns: None, single: false, defines, class: Some(info) }])
            }
            Top::NamedTuple { name, call, .. } => {
                let (info, params, made) = analyser.resolve_namedtuple(name, call).map_err(above)?;
                class_values.push(Some(made));
                (None, vec![Signature { name: name.clone(), params, returns: None, single: false, defines: Defines::Record, class: Some(info) }])
            }
            Top::TypedDict { name, call, .. } => {
                let info = classes::functional_typed_dict(name, call)?;
                class_values.push(Some(classes::ClassValues::default()));
                (None, vec![Signature { name: name.clone(), params: Vec::new(), returns: None, single: false, defines: Defines::Class, class: Some(info) }])
            }
            Top::Js { func, .. } => {
                let mut params = helper_params(func, &analyser).map_err(above)?;
                // `report: Callable[[int], None]` takes a handler, as an event does.
                let hints = func.parameters.posonlyargs.iter().chain(&func.parameters.args).chain(&func.parameters.kwonlyargs);
                for hinted in hints {
                    let Some(hint) = hinted.parameter.annotation.as_deref().filter(|hint| signature::is_callable(hint)) else { continue };
                    if let Some(param) = params.iter_mut().find(|param| param.name == hinted.parameter.name.as_str()) {
                        param.role = PropRole::Callback;
                        param.arity = signature::callable_arity(hint);
                    }
                }
                let name = func.name.to_string();
                // `-> list` says what it returns, so `+` and `if` on its
                // result follow Python without asking at run time.
                let kind = func.returns.as_deref().map_or(Kind::Unknown, annotation_kind);
                let says = func.returns.is_some();
                (None, vec![Signature { name, params, returns: None, single: false, defines: Defines::Js(kind, says), class: None }])
            }
            Top::Shared { name, setter, call, saves: true, .. } => {
                let (_, start) = saved_parts(call)?;
                let initial = analyser.expr(start).map_err(above)?;
                let kind = if initial == Expr::None { Kind::Unknown } else { analyser.kind(&initial) };
                saved_kind(kind, start)?;
                (
                    Some(initial),
                    vec![signature(name, Defines::SharedValue(kind)), signature(setter, Defines::SharedSetter)],
                )
            }
            Top::Shared { name, setter, call, at, .. } => {
                if call.arguments.args.len() != 1 || !call.arguments.keywords.is_empty() {
                    let found = call.arguments.args.len() + call.arguments.keywords.len();
                    return Err(CompileError::new(ErrorKind::StateArity { found }, *at));
                }
                let initial = analyser.expr(&call.arguments.args[0]).map_err(above)?;
                // `None` at first says nothing about later values.
                let kind = if initial == Expr::None { Kind::Unknown } else { analyser.kind(&initial) };
                (
                    Some(initial),
                    vec![signature(name, Defines::SharedValue(kind)), signature(setter, Defines::SharedSetter)],
                )
            }
        };
        defined += made.len();
        if class_values.len() == values.len() {
            class_values.push(None);
        }
        values.push(value);
        first.push(signatures.len());
        signatures.extend(made);
    }

    // Shared state, from this file or imported: every component sees it, as
    // a signal of its own would be seen. A component's own names come later
    // in its list, so they shadow these, as in Python.
    let shared: Vec<Signal> = signatures
        .iter()
        .filter_map(|signature| match signature.defines {
            Defines::SharedValue(kind) => Some(Signal {
                name: signature.name.clone(),
                setter: String::new(),
                origin: Origin::Shared,
                initial: stand_in(kind),
                saved: None,
                at: 0,
            }),
            Defines::SharedSetter => Some(Signal {
                name: String::new(),
                setter: signature.name.clone(),
                origin: Origin::Shared,
                initial: Expr::None,
                saved: None,
                at: 0,
            }),
            _ => None,
        })
        .collect();

    Ok(FirstPass {
        imported,
        functions,
        tops,
        signatures,
        imported_count,
        library,
        constants,
        modules,
        dataclasses,
        testing,
        tests,
        waiting,
        values,
        class_values,
        first,
        shared,
        unresolved,
        packages,
    })
}

/// `name` is not one spidder compiles from the standard-library `module`:
/// an error listing what it does compile, with the closest as a suggestion.
/// `time.sleep()`, wherever it is written: in a handler, the body or a
/// helper. What runs later is started by a component that appears.
pub(super) fn sleep_error(at: TextSize) -> CompileError {
    CompileError::new(
        ErrorKind::LibraryCall {
            function: "time.sleep".into(),
            problem: "would freeze the page, so it is not compiled. To run something later, \
                      `after(seconds, lambda: ...)` goes on a line of a component's body; to run it a while \
                      after a click, have the handler show a component with `after()` in its body: \
                      `UndoBar(on_done=finish) if pending else None`"
                .into(),
        },
        at,
    )
}

pub(super) fn unsupported_library_name(module: &str, name: &str, at: TextSize) -> CompileError {
    // Endless, so no list holds them, and spidder gives itertools' results as lists.
    if module == "itertools" && matches!(name, "count" | "cycle") {
        return CompileError::new(
            ErrorKind::LibraryCall {
                function: name.to_string(),
                problem: "never ends, and spidder gives itertools' results as lists: use `range()`, or `repeat(x, times)`".into(),
            },
            at,
        );
    }
    // A page never waits: the browser would freeze.
    if module == "time" && name == "sleep" {
        return sleep_error(at);
    }
    let supported: Vec<String> = library_names(module).map(|name| format!("`{name}`")).collect();
    let suggestion = crate::error::closest(name, library_names(module));
    CompileError::new(
        ErrorKind::UnsupportedLibraryName {
            module: module.to_string(),
            name: name.to_string(),
            supported: supported.join(", "),
        },
        at,
    )
    .suggest(suggestion)
}

impl FirstPass<'_> {
    /// Pass 2: every body, and every error in them.
    fn bodies(self) -> (Analysis, Vec<CompileError>) {
        let FirstPass {
            imported,
            functions,
            tops,
            mut signatures,
            imported_count,
            library,
            constants,
            modules,
            dataclasses,
            testing,
            tests,
            waiting,
            values,
            class_values,
            first,
            shared,
            unresolved,
            packages,
        } = self;
        let mut errors = Vec::new();
        let warnings = RefCell::new(Vec::new());
        let analyser = || {
            let mut analyser = Analyser::new(&signatures);
            analyser.warnings = Some(&warnings);
            analyser.unresolved = &unresolved;
            analyser.packages = &packages;
            analyser.library = &library;
            analyser.constants = &constants;
            analyser.modules = &modules;
            analyser.dataclasses = &dataclasses;
            analyser.testing = &testing;
            analyser.test_file = tests;
            analyser.waiting = &waiting;
            analyser
        };
        let local = &signatures[imported_count..imported_count + functions.len()];
        let mut components = Vec::new();
        for (func, signature) in functions.iter().zip(local) {
            let mut analyser = analyser();
            analyser.signals = shared.clone();
            match analyser.component(func, signature) {
                Ok(component) => components.push(component),
                Err(error) => errors.push(error),
            }
        }
        // `global COUNT` in a helper: a constant of this file, which it sets.
        let mut globals = Vec::new();
        for top in &tops {
            if let Top::Function(func) = top {
                statements::global_names(&func.body, &mut globals);
            }
        }
        for (name, at) in &globals {
            let own = tops.iter().any(|top| matches!(top, Top::Constant { name: constant, .. } if constant == name));
            if !own {
                errors.push(CompileError::new(
                    ErrorKind::HelperStatement {
                        found: "a `global` name that is not a constant set at the top of this file: set `NAME = ...` there first",
                    },
                    *at,
                ));
            }
        }
        let mut definitions = Vec::new();
        for (index, ((top, value), at)) in tops.iter().zip(values).zip(first).enumerate() {
            match (top, value) {
                (Top::Constant { .. }, Some(value)) => {
                    let name = signatures[at].name.clone();
                    let changes = globals.iter().any(|(global, _)| *global == name);
                    definitions.push(Definition::Constant { name, value, changes });
                }
                (Top::Function(func), _) => match analyser().helper(func, &signatures[at]) {
                    Ok(helper) => definitions.push(helper),
                    Err(error) => errors.push(error),
                },
                (Top::Test(func), _) => match analyser().test_function(func) {
                    Ok(test) => definitions.push(test),
                    Err(error) => errors.push(error),
                },
                (Top::Class(top), _) => {
                    let signature = &signatures[at];
                    let info = signature.class.clone().expect("a class's signature");
                    let made = class_values[index].clone().expect("a class's values");
                    match info.form {
                        // Nothing at run time: a dict.
                        classes::Form::TypedDict => {}
                        // A `@dataclass` of fields only, as before classes had methods.
                        classes::Form::Record if info.plain_record() => definitions.push(Definition::Record {
                            name: signature.name.clone(),
                            fields: info.fields.clone(),
                            defaults: made.defaults,
                        }),
                        _ => match analyser().class_definition(top, signature, made) {
                            Ok(class) => definitions.push(class),
                            Err(error) => errors.push(error),
                        },
                    }
                }
                // Nothing at run time: a dict.
                (Top::TypedDict { .. }, _) => {}
                (Top::NamedTuple { name, at: offset, .. }, _) => {
                    let info = signatures[at].class.clone().expect("a named tuple's signature");
                    let made = class_values[index].clone().expect("a named tuple's values");
                    definitions.push(Definition::Class(Box::new(crate::ir::ClassDef {
                        name: name.clone(),
                        kind: crate::ir::ClassKind::Record,
                        base: None,
                        fields: info.fields.clone(),
                        defaults: made.defaults,
                        attrs: Vec::new(),
                        members: Vec::new(),
                        methods: Vec::new(),
                        frozen: true,
                        order: true,
                        tuple: true,
                        parent_error: None,
                        at: offset.to_u32(),
                    })));
                }
                (Top::Js { func, module, export }, _) => {
                    definitions.push(Definition::Js {
                        name: func.name.to_string(),
                        module: module.clone(),
                        export: export.clone(),
                        at: func.range().start().to_u32(),
                    });
                }
                (Top::Shared { name, setter, call, saves, at }, Some(initial)) => {
                    // The first pass refused a call that has no name.
                    let saved = if *saves { saved_parts(call).ok().map(|(key, _)| key) } else { None };
                    definitions.push(Definition::SharedValue { name: name.clone(), initial, saved, at: at.to_u32() });
                    definitions.push(Definition::SharedSetter { name: setter.clone(), value: name.clone() });
                }
                _ => unreachable!("a constant and shared state always have a value"),
            }
        }

        // One import per module, for the code generator.
        let mut imports: Vec<ModuleImport> = Vec::new();
        for import in imported {
            // A TypedDict is a dict when it runs: nothing to import.
            if import.signature.class.as_ref().is_some_and(|class| class.form == classes::Form::TypedDict) {
                continue;
            }
            let pair = (import.name.clone(), import.local.clone());
            match imports.iter_mut().find(|existing| existing.module == import.module) {
                Some(existing) => existing.names.push(pair),
                None => imports.push(ModuleImport { module: import.module.clone(), names: vec![pair] }),
            }
        }

        // Components are read before helpers, and a piece of the view may be
        // read more than once: each warning once, in the order of the file.
        let mut warnings = warnings.into_inner();
        warnings.sort_by_key(|warning: &Warning| warning.at);
        warnings.dedup();
        let own = signatures.split_off(imported_count);
        (Analysis { ir: ModuleIR { imports, definitions, components }, signatures: own, warnings }, errors)
    }
}

/// A value of `kind`, standing in for shared state's initial value in a
/// component's analysis, where only its kind matters: the value itself is
/// made once, by the file that defines it.
fn stand_in(kind: Kind) -> Expr {
    match kind {
        Kind::Scalar => Expr::Num("0".to_string()),
        Kind::List => Expr::List(Vec::new()),
        Kind::Tuple => Expr::Call { function: "tuple".into(), args: vec![Expr::List(Vec::new())] },
        Kind::Set => Expr::Call { function: "set".into(), args: vec![Expr::List(Vec::new())] },
        Kind::Dict => Expr::Dict(Vec::new()),
        Kind::Unknown => Expr::None,
    }
}

/// Whether the component at `index` renders exactly one element, so it can be
/// a list row. Follows components that return another component.
fn renders_one_element(signatures: &[Signature], index: usize, visited: &mut Vec<usize>) -> bool {
    if visited.contains(&index) {
        return false;
    }
    visited.push(index);
    let signature = &signatures[index];
    match signature.returns.as_deref() {
        // An imported component: already decided in its own file. A local
        // component that does not return a call is not one element either.
        None => signature.single,
        // An element, unless a later one's name is one of the app's own.
        Some(callee)
            if ELEMENTS.contains(&callee)
                && !(YIELDING_ELEMENTS.contains(&callee) && signatures.iter().any(|other| other.name == callee)) =>
        {
            true
        }
        Some(callee) => signatures
            .iter()
            .position(|other| other.name == callee)
            .is_some_and(|next| renders_one_element(signatures, next, visited)),
    }
}

/// What is in scope while walking one component: its props, signals and
/// loop variables, and the signatures of every component it may call.
#[derive(Clone)]
struct Analyser<'a> {
    components: &'a [Signature],
    /// The component being analysed, whose parameters are its props.
    current: Option<&'a Signature>,
    signals: Vec<Signal>,
    /// Innermost last, so inner loop variables shadow outer names.
    locals: Vec<(String, LocalKind)>,
    /// Names imported from modules that were not compiled with this file:
    /// (local name, module).
    unresolved: &'a [(String, String)],
    /// Packages imported whole, as `import pandas as pd`, which can't run in
    /// the browser: (the name this file reaches it by, the module).
    packages: &'a [(String, String)],
    /// Functions imported from Python's standard library: (local name,
    /// index in `LIBRARY`).
    library: &'a [(String, usize)],
    /// Values imported from Python's standard library, as `from math import
    /// pi`: (local name, index in `LIBRARY_CONSTANTS`).
    constants: &'a [(String, usize)],
    /// Modules of Python's standard library imported whole, as `import
    /// math`: (the name this file reaches it by, the module).
    modules: &'a [(String, String)],
    /// Names imported from `dataclasses`: (local name, name there).
    dataclasses: &'a [(String, String)],
    /// Functions the body defines, callable from handlers, with the most
    /// arguments each takes: `reload` from `fetch` takes none, `create`
    /// from `post` an optional body.
    functions: Vec<(String, usize)>,
    /// The functions `post`, `put`, `patch` and `delete` gave, which can be
    /// cancelled: `upload.cancel()`.
    senders: Vec<String>,
    /// The functions `clipboard()` gave, which need the text to copy.
    copiers: Vec<String>,
    /// Names imported from `spidder.testing`: (local name, name there).
    testing: &'a [(String, String)],
    /// Whether the file is a test file, where `assert` is known.
    test_file: bool,
    /// Whether the body being read is test code, which may wait: a test,
    /// or a helper in a test file.
    in_test: bool,
    /// The helpers of a test file that wait, so are awaited.
    waiting: &'a [String],
    /// Whether the body being read is a helper function's.
    in_helper: bool,
    /// In a helper, the lists, dicts and sets it made itself, which it may change.
    owned: Vec<(String, statements::Made)>,
    /// Locals known to hold a list, dict or set wherever they are read: a
    /// helper's `parts = text.split()`, a drop's files. `xs[0]` on one needs
    /// no check of what it is.
    kinds_here: Vec<(String, Kind)>,
    /// A function's parameters, and what the types written for them say they
    /// hold, innermost last. For what an error suggests, not for what is
    /// compiled: Python doesn't check a type.
    hinted: Vec<(String, Kind)>,
    /// A helper's locals that hold a float wherever they are read, so a
    /// whole one is shown as `2.0`.
    floats_here: Vec<String>,
    /// In a method: its class, the name its first parameter gives the
    /// object or class (`self`, `cls`), and how the method is reached.
    this_class: Option<std::sync::Arc<classes::ClassInfo>>,
    this: Option<String>,
    this_kind: Option<classes::MethodKind>,
    /// Locals and parameters of a known class: `stack = Stack()`, `s: Stack`.
    typed: Vec<(String, std::sync::Arc<classes::ClassInfo>)>,
    /// Inside a `def` inside a function, where `super()` cannot reach.
    nested_def: bool,
    /// Set while compiling a builtin method's call as the fallback of an
    /// object's: the object's methods are not looked for again.
    plain_methods: bool,
    /// Where its warnings go. None while a signature is worked out.
    warnings: Option<&'a RefCell<Vec<Warning>>>,
    /// The functions a helper defines inside itself, and their parameters,
    /// innermost last.
    nested: Vec<(String, std::rc::Rc<Vec<Param>>)>,
    /// How many of `locals`, from the first, are a helper's own parameters
    /// and variables, which `:=` may set. None outside a helper's body.
    assignable: usize,
    /// The functions a component defines in its body.
    own: Vec<own::Own>,
    /// A component's values set more than once, `total += tax`: each name
    /// and the JavaScript name of its latest value, `total$2`.
    versions: Vec<(String, String)>,
    /// Names a block of a component's body sets on some paths only, and
    /// where the block is: reading one after it is an error.
    partial: Vec<(String, TextSize)>,
    /// The functions made of a component's own `def`s and blocks so far.
    own_made: Vec<crate::ir::OwnFunction>,
    /// While reading the body of a function a component defines: its name.
    /// Its lines may set state, as a handler does.
    own_function: Option<String>,
    /// While reading a block of a component's body, which works out values.
    in_block: bool,
    /// While reading what a handler's `lambda` does.
    in_lambda: bool,
    /// In a function outside every component: a call to it, for errors:
    /// `load()`, or `load(...)` when it takes something.
    helper_call: Option<String>,
    /// The body's values set to a constant, `groups = {}`, by JavaScript
    /// name, with the line that sets them: a block that changes or sets one
    /// again starts from that line, as a function of its own would.
    constants_set: Vec<(String, Stmt)>,
}

impl<'a> Analyser<'a> {
    fn new(components: &'a [Signature]) -> Self {
        Self {
            components,
            current: None,
            signals: Vec::new(),
            locals: Vec::new(),
            unresolved: &[],
            packages: &[],
            library: &[],
            constants: &[],
            modules: &[],
            dataclasses: &[],
            functions: Vec::new(),
            senders: Vec::new(),
            copiers: Vec::new(),
            testing: &[],
            test_file: false,
            in_test: false,
            waiting: &[],
            in_helper: false,
            owned: Vec::new(),
            kinds_here: Vec::new(),
            hinted: Vec::new(),
            floats_here: Vec::new(),
            this_class: None,
            this: None,
            this_kind: None,
            typed: Vec::new(),
            nested_def: false,
            plain_methods: false,
            warnings: None,
            nested: Vec::new(),
            assignable: 0,
            own: Vec::new(),
            versions: Vec::new(),
            partial: Vec::new(),
            own_made: Vec::new(),
            own_function: None,
            in_block: false,
            in_lambda: false,
            helper_call: None,
            constants_set: Vec::new(),
        }
    }

    /// The current component's prop with this name, unless a loop variable
    /// shadows it.
    fn prop(&self, name: &str) -> Option<&'a Param> {
        if self.local(name).is_some() {
            return None;
        }
        self.current?.param(name)
    }

    /// Whether `name` is a function the body defined (`reload`), not
    /// shadowed by a loop variable or lambda parameter.
    fn is_function(&self, name: &str) -> bool {
        self.function_arity(name).is_some()
    }

    /// Whether `name` is a state setter, not shadowed by a local name.
    /// A setter is a function of one argument, so it can be passed where a
    /// callback goes: `on_change=set_size` is `lambda v: set_size(v)`.
    fn is_setter(&self, name: &str) -> bool {
        self.local(name).is_none()
            && !name.is_empty()
            && self.signals.iter().any(|signal| signal.setter == name)
    }

    /// Whether `name` is the function a `clipboard()` gave. Like a setter, it
    /// takes one value.
    fn is_copier(&self, name: &str) -> bool {
        self.local(name).is_none() && self.copiers.iter().any(|copier| copier == name)
    }

    /// The most arguments a function the body defined takes.
    fn function_arity(&self, name: &str) -> Option<usize> {
        if self.local(name).is_some() {
            return None;
        }
        self.functions.iter().find(|(function, _)| function == name).map(|(_, arity)| *arity)
    }

    /// The component with this name.
    fn signature(&self, name: &str) -> Option<&'a Signature> {
        self.components.iter().find(|signature| signature.name == name && signature.is_component())
    }

    /// Whether `name` (`unique_id`, `focus`) is spidder's own: the app
    /// neither defines it (at the top of a file, or as a `def` of the
    /// component's), imports it from elsewhere, nor has a prop or a value by
    /// that name. An app that has one keeps it.
    fn spidders(&self, name: &str) -> bool {
        self.local(name).is_none()
            && self.definition(name).is_none()
            && self.own_fn(name).is_none()
            && !self.unresolved.iter().any(|(local, _)| local == name)
            && !self.signals.iter().any(|signal| signal.name == name || signal.setter == name)
            && !self.is_function(name)
            && self.current.is_none_or(|current| current.param(name).is_none())
    }

    /// Whether a call to `name` builds an element. The first elements always
    /// do. A later one (`progress`, `time`, `text`) gives way to a name the
    /// app can call by itself: a helper or constant of this file or one it
    /// imports, a function from the standard library or one the body made,
    /// or a callback or builder prop. A loop variable or a value prop
    /// can't be called, so `for line in lines` leaves `line(...)` an element.
    fn is_element(&self, name: &str) -> bool {
        if !ELEMENTS.contains(&name) {
            return false;
        }
        if !YIELDING_ELEMENTS.contains(&name) {
            return true;
        }
        let callable_prop = self.current.is_some_and(|current| {
            current.param(name).is_some_and(|param| matches!(param.role, PropRole::Callback | PropRole::Builder))
        });
        !(callable_prop || self.app_names(name))
    }

    /// Whether the app gives this name to something of its own: a helper,
    /// a constant, an import, a dataclass or a JavaScript function.
    fn app_names(&self, name: &str) -> bool {
        self.definition(name).is_some()
            || self.unresolved.iter().any(|(local, _)| local == name)
            || self.library.iter().any(|(local, _)| local == name)
            || self.constants.iter().any(|(local, _)| local == name)
            || self.modules.iter().any(|(local, _)| local == name)
            || self.dataclasses.iter().any(|(local, _)| local == name)
            || self.functions.iter().any(|(function, _)| function == name)
    }

    /// What an unknown name is not defined in: "function" in a helper or test.
    fn place(&self) -> &'static str {
        if self.in_helper { "function" } else { "component" }
    }

    /// Whether `name` is a builtin added since apps could define their own
    /// function by that name, and this app does: the app's own one wins.
    fn builtin_yields(&self, name: &str) -> bool {
        YIELDING_BUILTINS.contains(&name)
            && (self.local(name).is_some()
                || self.app_names(name)
                || self.current.is_some_and(|current| current.param(name).is_some())
                // `theme, set_theme = state("light")`, an app's own from before
                // spidder had them.
                || (matches!(name, "theme" | "theme_choice" | "set_theme")
                    && self.signals.iter().any(|signal| signal.name == name || signal.setter == name)))
    }

    /// The helper or constant with this name, defined at the top of this
    /// file or imported.
    fn definition(&self, name: &str) -> Option<&'a Signature> {
        self.components.iter().find(|signature| signature.name == name && !signature.is_component())
    }

    /// Whether a component's view is exactly one element, so it can be a
    /// list row. Worked out once per component, in its own file.
    fn single_element(&self, name: &str) -> bool {
        self.signature(name).is_some_and(|signature| signature.single)
    }

    /// A copy of this scope with one more loop variable.
    fn with_local(&self, name: &str, kind: LocalKind) -> Self {
        let mut inner = self.clone();
        inner.locals.push((name.to_string(), kind));
        inner
    }

    /// The parameters of the function a helper defined inside itself by
    /// this name, when that is what the name is here.
    fn nested_function(&self, name: &str) -> Option<std::rc::Rc<Vec<Param>>> {
        if self.local(name) != Some(LocalKind::Function) {
            return None;
        }
        self.nested.iter().rev().find(|(nested, _)| nested == name).map(|(_, params)| params.clone())
    }

    fn local(&self, name: &str) -> Option<LocalKind> {
        self.locals.iter().rev().find(|(local, _)| local == name).map(|(_, kind)| kind.clone())
    }

    /// Every name a value can be read by here, nearest first: loop
    /// variables, props, state and its setters, functions the body
    /// defined, then what the file defines or imports. For suggesting one
    /// in place of a name that is not defined.
    fn names_in_scope(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.locals.iter().rev().map(|(name, _)| name.as_str()).collect();
        if let Some(current) = self.current {
            names.extend(current.params.iter().map(|param| param.name.as_str()));
        }
        for signal in &self.signals {
            names.push(signal.name.as_str());
            names.push(signal.setter.as_str());
        }
        names.extend(self.functions.iter().map(|(name, _)| name.as_str()));
        names.extend(self.components.iter().filter(|signature| !signature.is_component()).map(Signature::name));
        names.extend(self.library.iter().map(|(name, _)| name.as_str()));
        names.extend(self.constants.iter().map(|(name, _)| name.as_str()));
        names.extend(self.modules.iter().map(|(name, _)| name.as_str()));
        names.extend(self.dataclasses.iter().map(|(name, _)| name.as_str()));
        names.extend(self.testing.iter().map(|(name, _)| name.as_str()));
        names
    }

}

/// Where `value` calls `theme()` or `theme_choice()`, outside a lambda,
/// which runs later, and which of the two.
fn theme_read(value: &PyExpr) -> Option<(TextSize, &'static str)> {
    use ruff_python_ast::visitor::{self, Visitor};
    struct Find(Option<(TextSize, &'static str)>);
    impl<'a> Visitor<'a> for Find {
        fn visit_expr(&mut self, expr: &'a PyExpr) {
            let called = |name: &str| match name {
                "theme" => Some("theme"),
                "theme_choice" => Some("theme_choice"),
                _ => None,
            };
            match expr {
                _ if self.0.is_some() => {}
                PyExpr::Lambda(_) => {}
                PyExpr::Call(call) if matches!(call.func.as_ref(), PyExpr::Name(name) if called(name.id.as_str()).is_some()) => {
                    let PyExpr::Name(name) = call.func.as_ref() else { unreachable!("checked") };
                    self.0 = called(name.id.as_str()).map(|function| (call.range().start(), function));
                }
                _ => visitor::walk_expr(self, expr),
            }
        }
    }
    let mut find = Find(None);
    find.visit_expr(value);
    find.0
}
