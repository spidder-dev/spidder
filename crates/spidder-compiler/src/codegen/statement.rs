//! A helper's statements as JavaScript. The analyser has decided what each
//! one means; this spells it out.

use super::expr::{js, js_ident, js_string, pattern};
use crate::ir::{Assertion, Change, Statement};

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
        Statement::For { var, unpack, source, body } => {
            out.push_str(&format!("{pad}for ({} of {}) {{\n", pattern(var, unpack), js(source)));
            emit_statements(body, depth + 1, errors, out);
            out.push_str(&format!("{pad}}}\n"));
        }
        Statement::While { test, body } => {
            out.push_str(&format!("{pad}while ({}) {{\n", js(test)));
            emit_statements(body, depth + 1, errors, out);
            out.push_str(&format!("{pad}}}\n"));
        }
        Statement::Break => out.push_str(&format!("{pad}break;\n")),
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
            };
            out.push_str(&format!("{pad}{line};\n"));
        }
        Statement::Try { body, handlers, finally } => {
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
                    if let Some(name) = &handler.name {
                        out.push_str(&format!("{inner}  {} = __rt.pyMessage({error});\n", js_ident(name)));
                    }
                    emit_statements(&handler.body, depth + 2, errors, out);
                    out.push_str(&format!("{inner}}}"));
                }
                if !caught_all {
                    out.push_str(&format!(" else {{\n{inner}  throw {error};\n{inner}}}"));
                }
                out.push('\n');
                errors.pop();
            }
            if !finally.is_empty() {
                out.push_str(&format!("{pad}}} finally {{\n"));
                emit_statements(finally, depth + 1, errors, out);
            }
            out.push_str(&format!("{pad}}}\n"));
        }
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
