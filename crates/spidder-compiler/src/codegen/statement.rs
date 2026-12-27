//! A helper's statements as JavaScript. The analyser has decided what each
//! one means; this spells it out.

use super::expr::{js, js_ident, js_string, pattern, with_caught};
use crate::ir::{Assertion, Change, Except, Statement};

/// Write `statements` at `depth` levels of indentation. `errors` holds the
/// names of the errors being handled, innermost last, for a bare `raise`.
pub(super) fn emit_statements(statements: &[Statement], depth: usize, errors: &mut Vec<String>, out: &mut String) {
    for statement in statements {
        emit_statement(statement, depth, errors, out);
    }
}

fn emit_statement(statement: &Statement, depth: usize, errors: &mut Vec<String>, out: &mut String) {
    let pad = "  ".repeat(depth);
    match statement {
        // At the start of the line the next statement writes.
        Statement::Mark(at) => out.push_str(&crate::sourcemap::marker(*at)),
        Statement::Assign { target, value } => {
            out.push_str(&format!("{pad}{} = {};\n", js_ident(target), js(value)));
        }
        Statement::Action(action) => out.push_str(&format!("{pad}{};\n", super::view::action_js(action))),
        Statement::Unpack { targets, value, written_out } => {
            let names: Vec<String> = targets.iter().map(|name| js_ident(name)).collect();
            let value = if *written_out {
                js(value)
            } else {
                format!("__rt.pyUnpack({}, {})", js(value), targets.len())
            };
            out.push_str(&format!("{pad}[{}] = {value};\n", names.join(", ")));
        }
        Statement::If { .. } => {
            out.push_str(&pad);
            emit_if(statement, depth, errors, out);
        }
        Statement::For { var, unpack, source, body, otherwise, label } => {
            let head = format!("for ({} of {})", pattern(var, unpack), js(source));
            emit_loop(&head, body, otherwise, *label, depth, errors, out);
        }
        Statement::While { test, body, otherwise, label } => {
            let head = format!("while ({})", js(test));
            emit_loop(&head, body, otherwise, *label, depth, errors, out);
        }
        Statement::Function { name, params, locals, body } => {
            let params: Vec<String> = params
                .iter()
                .map(|(param, default)| match default {
                    Some(default) => format!("{} = {}", js_ident(param), js(default)),
                    None => js_ident(param),
                })
                .collect();
            // A generator function is marked, so what it makes is never read as a dict.
            let generator = Statement::yields(body);
            let kind = if generator { "__rt.generating(function*" } else { "function" };
            out.push_str(&format!("{pad}{} = {kind} ({}) {{\n", js_ident(name), params.join(", ")));
            if !locals.is_empty() {
                let locals: Vec<String> = locals.iter().map(|local| js_ident(local)).collect();
                out.push_str(&format!("{pad}  let {};\n", locals.join(", ")));
            }
            // A function of its own: an `except` around it is not its to re-raise.
            emit_statements(body, depth + 1, &mut Vec::new(), out);
            if falls_through(body) {
                out.push_str(&format!("{pad}  return null;\n"));
            }
            out.push_str(&format!("{pad}}}{};\n", if generator { ")" } else { "" }));
        }
        Statement::Yield(value) => out.push_str(&format!("{pad}yield {};\n", js(value))),
        Statement::YieldFrom(values) => out.push_str(&format!("{pad}yield* __rt.iterate({});\n", js(values))),
        Statement::Block(statements) => emit_statements(statements, depth, errors, out),
        Statement::Break(None) => out.push_str(&format!("{pad}break;\n")),
        // Out of the loop and past its `else`.
        Statement::Break(Some(label)) => out.push_str(&format!("{pad}break __loop{label};\n")),
        Statement::Continue => out.push_str(&format!("{pad}continue;\n")),
        Statement::Return(value) => out.push_str(&format!("{pad}return {};\n", js(value))),
        Statement::Call(call) => out.push_str(&format!("{pad}{};\n", js(call))),
        Statement::Change { target, change } => {
            let target = js(target);
            let line = match change {
                Change::Append(value) => format!("{target}.push({})", js(value)),
                Change::Extend(values) => format!("{target}.push(...__rt.list({}))", js(values)),
                Change::Insert(at, value) => format!("__rt.pyInsert({target}, {}, {})", js(at), js(value)),
                Change::Pop { dict: false, at: None } => format!("__rt.pyPop({target})"),
                Change::Pop { dict: false, at: Some(at) } => format!("__rt.pyPop({target}, {})", js(at)),
                Change::Pop { dict: true, at } => {
                    format!("__rt.pyDictPop({target}, {})", at.as_ref().map_or("undefined".into(), js))
                }
                Change::Remove(value) => format!("__rt.pyRemove({target}, {})", js(value)),
                Change::Clear => format!("__rt.pyClear({target})"),
                Change::Update(other) => format!("__rt.pyUpdate({target}, {})", js(other)),
                Change::Subtract(other) => format!("__rt.pyMethod({target}, \"subtract\", [{}], {{}})", js(other)),
                Change::Add(item) => format!("__rt.pySetAdd({target}, {})", js(item)),
                Change::Discard(item) => format!("__rt.pySetDiscard({target}, {})", js(item)),
                Change::SetRemove(item) => format!("__rt.pySetRemove({target}, {})", js(item)),
                Change::SetUpdate(items) => format!("__rt.pySetUpdate({target}, {})", js(items)),
                Change::SetItem { at, value } => format!("__rt.pySetAt({target}, {}, {})", js(at), js(value)),
                Change::DeleteItem(at) => format!("__rt.pyDelAt({target}, {})", js(at)),
                Change::SetAttr { name, value } => format!("{target}.{name} = {}", js(value)),
            };
            out.push_str(&format!("{pad}{line};\n"));
        }
        Statement::Try { body, handlers, finally, otherwise, label } => match label {
            None => emit_try(body, handlers, finally, None, depth, errors, out),
            // `try ... except ... else ... finally`: the `try` and its
            // handlers in a labelled block, the `else` after them in it, and
            // the `finally` around it all. A handled error leaves the block,
            // so the `else` runs only when the body raised nothing, and what
            // the `else` raises is not caught by the handlers.
            Some(label) => {
                let wrapped = !finally.is_empty();
                if wrapped {
                    out.push_str(&format!("{pad}try {{\n"));
                }
                let level = if wrapped { depth + 1 } else { depth };
                let inner = "  ".repeat(level);
                out.push_str(&format!("{inner}__else{label}: {{\n"));
                emit_try(body, handlers, &[], Some(*label), level + 1, errors, out);
                emit_statements(otherwise, level + 1, errors, out);
                out.push_str(&format!("{inner}}}\n"));
                if wrapped {
                    out.push_str(&format!("{pad}}} finally {{\n"));
                    emit_statements(finally, depth + 1, errors, out);
                    out.push_str(&format!("{pad}}}\n"));
                }
            }
        },
        Statement::Raise(Some(raised)) => {
            out.push_str(&format!(
                "{pad}throw __rt.pyRaise({}, {});\n",
                js_string(&raised.name),
                js(&raised.message)
            ));
        }
        Statement::Raise(None) => {
            let error = errors.last().expect("the analyser allows a bare `raise` only in an `except`");
            out.push_str(&format!("{pad}throw {error};\n"));
        }
        Statement::At(at) => out.push_str(&format!("{pad}__t.at({at});\n")),
        // `__exit__` runs however the body ends; told of an error, it may
        // stop it by returning a true value.
        Statement::With { manager, name, body, id } => {
            let (cm, failed) = (format!("__cm{id}"), format!("__failed{id}"));
            out.push_str(&format!("{pad}{{\n{pad}  const {cm} = {};\n", js(manager)));
            let entered = format!("{cm}.__enter__()");
            match name {
                Some(name) => out.push_str(&format!("{pad}  {} = {entered};\n", js_ident(name))),
                None => out.push_str(&format!("{pad}  {entered};\n")),
            }
            out.push_str(&format!("{pad}  let {failed} = false;\n{pad}  try {{\n"));
            emit_statements(body, depth + 2, errors, out);
            out.push_str(&format!("{pad}  }} catch (__x{id}) {{\n"));
            out.push_str(&format!("{pad}    {failed} = true;\n"));
            out.push_str(&format!(
                "{pad}    if (!__rt.truthy({cm}.__exit__(__rt.pyErrorName(__x{id}), __rt.pyMessage(__x{id}), null))) throw __x{id};\n"
            ));
            out.push_str(&format!("{pad}  }} finally {{\n{pad}    if (!{failed}) {cm}.__exit__(null, null, null);\n{pad}  }}\n{pad}}}\n"));
        }
        // Each side worked out once, as Python does; the message only if it
        // fails. `$left` and `$right` are names no Python code can write.
        Statement::Assert { check, message } => {
            let message = message.as_ref().map_or("null".to_string(), js);
            out.push_str(&format!("{pad}{{\n"));
            match check {
                Assertion::Truthy(value) => {
                    out.push_str(&format!("{pad}  const $left = {};\n", js(value)));
                    out.push_str(&format!(
                        "{pad}  if (!__rt.truthy($left)) throw __t.failed(null, $left, null, {message});\n"
                    ));
                }
                Assertion::Compare { left, right, op, test } => {
                    out.push_str(&format!("{pad}  const $left = {};\n", js(left)));
                    out.push_str(&format!("{pad}  const $right = {};\n", js(right)));
                    out.push_str(&format!(
                        "{pad}  if (!{}) throw __t.failed({}, $left, $right, {message});\n",
                        js(test),
                        js_string(op)
                    ));
                }
            }
            out.push_str(&format!("{pad}}}\n"));
        }
    }
}

/// `try { ... } catch (...) { ... } finally { ... }`. `leave` names the
/// block of a `try`'s `else`, left once an error is handled.
fn emit_try(
    body: &[Statement],
    handlers: &[Except],
    finally: &[Statement],
    leave: Option<u32>,
    depth: usize,
    errors: &mut Vec<String>,
    out: &mut String,
) {
    let pad = "  ".repeat(depth);
    out.push_str(&format!("{pad}try {{\n"));
    emit_statements(body, depth + 1, errors, out);
    if !handlers.is_empty() {
        // `__e1`, `__e2` inside it: names no Python code can write.
        let error = format!("__e{}", errors.len() + 1);
        out.push_str(&format!("{pad}}} catch ({error}) {{\n"));
        let inner = "  ".repeat(depth + 1);
        errors.push(error.clone());
        let mut caught_all = false;
        for (index, handler) in handlers.iter().enumerate() {
            let opening = if index == 0 { inner.clone() } else { " else ".to_string() };
            if handler.catches.is_empty() {
                caught_all = true;
                out.push_str(&format!("{opening}{{\n"));
            } else {
                let names: Vec<String> = handler.catches.iter().map(|name| js_string(name)).collect();
                out.push_str(&format!("{opening}if (__rt.pyCatches({error}, [{}])) {{\n", names.join(", ")));
            }
            match &handler.name {
                Some(name) => {
                    out.push_str(&format!("{inner}  {} = __rt.pyMessage({error});\n", js_ident(name)));
                    with_caught(name, &error, || emit_statements(&handler.body, depth + 2, errors, out));
                }
                None => emit_statements(&handler.body, depth + 2, errors, out),
            }
            out.push_str(&format!("{inner}}}"));
        }
        if !caught_all {
            out.push_str(&format!(" else {{\n{inner}  throw {error};\n{inner}}}"));
        }
        out.push('\n');
        // Handled: past the `else`.
        if let Some(label) = leave {
            out.push_str(&format!("{inner}break __else{label};\n"));
        }
        errors.pop();
    }
    if !finally.is_empty() {
        out.push_str(&format!("{pad}}} finally {{\n"));
        emit_statements(finally, depth + 1, errors, out);
    }
    out.push_str(&format!("{pad}}}\n"));
}

/// A loop, and its `else` after it in a labelled block, so that a `break`
/// of this loop leaves the block too and skips the `else`. `__loop1` is a
/// name no Python code can write.
fn emit_loop(
    head: &str,
    body: &[Statement],
    otherwise: &[Statement],
    label: Option<u32>,
    depth: usize,
    errors: &mut Vec<String>,
    out: &mut String,
) {
    let pad = "  ".repeat(depth);
    // With no `break` to skip it, a loop's `else` simply follows the loop.
    let Some(label) = label.filter(|&label| crate::ir::Statement::breaks_to(body, label)) else {
        out.push_str(&format!("{pad}{head} {{\n"));
        emit_statements(body, depth + 1, errors, out);
        out.push_str(&format!("{pad}}}\n"));
        emit_statements(otherwise, depth, errors, out);
        return;
    };
    out.push_str(&format!("{pad}__loop{label}: {{\n"));
    let inner = "  ".repeat(depth + 1);
    out.push_str(&format!("{inner}{head} {{\n"));
    emit_statements(body, depth + 2, errors, out);
    out.push_str(&format!("{inner}}}\n"));
    emit_statements(otherwise, depth + 1, errors, out);
    out.push_str(&format!("{pad}}}\n"));
}

/// `if (...) { ... } else if (...) { ... } else { ... }`, the indentation of
/// its first line already written.
fn emit_if(statement: &Statement, depth: usize, errors: &mut Vec<String>, out: &mut String) {
    let Statement::If { test, then, otherwise } = statement else { unreachable!("an if") };
    let pad = "  ".repeat(depth);
    out.push_str(&format!("if ({}) {{\n", js(test)));
    emit_statements(then, depth + 1, errors, out);
    match otherwise.as_slice() {
        [] => out.push_str(&format!("{pad}}}\n")),
        [elif @ Statement::If { .. }] => {
            out.push_str(&format!("{pad}}} else "));
            emit_if(elif, depth, errors, out);
        }
        // An `elif`, marked where it is in the Python.
        [Statement::Mark(at), elif @ Statement::If { .. }] => {
            out.push_str(&format!("{pad}}} else {}", crate::sourcemap::marker(*at)));
            emit_if(elif, depth, errors, out);
        }
        _ => {
            out.push_str(&format!("{pad}}} else {{\n"));
            emit_statements(otherwise, depth + 1, errors, out);
            out.push_str(&format!("{pad}}}\n"));
        }
    }
}

/// Whether control can fall off the end of `statements`, so the function
/// needs Python's implicit `return None`.
pub(super) fn falls_through(statements: &[Statement]) -> bool {
    !matches!(statements.last(), Some(Statement::Return(_) | Statement::Raise(_)))
}
