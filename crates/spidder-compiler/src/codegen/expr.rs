//! Expressions: the JavaScript for each IR `Expr`, and the helpers that
//! spell names and strings safely.

use super::*;

/// Whether an expression always produces a string, so it needs no `str()`.
pub(super) fn is_text(expr: &Expr) -> bool {
    matches!(expr, Expr::Str(_) | Expr::Format { .. })
        || matches!(expr, Expr::Call { function, .. } if function == "str" || function == "floatStr")
}

/// Render an expression for display in a text node, formatted like Python's
/// `str()`.
///
/// A concatenation containing a string literal is already a string with each
/// part formatted, so it skips the outer `__rt.str` call.
pub(super) fn display(expr: &Expr) -> String {
    match expr {
        other if is_text(other) => js(other),
        Expr::Concat(parts) if parts.iter().any(|part| matches!(part, Expr::Str(_))) => js(expr),
        other => format!("__rt.str({})", js(other)),
    }
}

/// Render a static text value, folding literals to their Python spelling.
pub(super) fn static_text(expr: &Expr) -> String {
    match expr {
        Expr::Str(text) | Expr::Num(text) => js_string(text),
        Expr::Bool(value) => js_string(if *value { "True" } else { "False" }),
        Expr::None => js_string("None"),
        other => display(other),
    }
}

/// Render any expression as JavaScript.
pub(super) fn js(expr: &Expr) -> String {
    match expr {
        Expr::Handler(callback) => format!("({})", super::view::callback_js(callback)),
        Expr::Str(text) => js_string(text),
        Expr::Num(text) => text.clone(),
        Expr::Bool(true) => "true".into(),
        Expr::Bool(false) => "false".into(),
        Expr::None => "null".into(),
        Expr::SignalRead(name) => format!("{}.get()", js_ident(name)),
        Expr::VarRead(name) => js_ident(name),
        Expr::PropRead(name) => format!("{}()", js_ident(name)),

        Expr::Concat(parts) => {
            // Mirrors Python's `+`: if any part is a string the result is a
            // string, so numeric-only addition still adds.
            let any_string = parts.iter().any(|part| matches!(part, Expr::Str(_)));
            let rendered: Vec<String> = parts
                .iter()
                .filter(|part| !matches!(part, Expr::Str(text) if text.is_empty()) || !any_string)
                .map(|part| {
                    if any_string && !is_text(part) {
                        format!("__rt.str({})", js(part))
                    } else {
                        js(part)
                    }
                })
                .collect();
            match rendered.as_slice() {
                [] => "\"\"".into(),
                // `f"{x}"` reduces to one formatted part, already a string.
                [single] if any_string && (single.starts_with("__rt.str(") || single.starts_with("__rt.floatStr(")) => {
                    single.clone()
                }
                _ => format!("({})", rendered.join(" + ")),
            }
        }

        Expr::ListConcat(parts) => {
            let rendered: Vec<String> = parts
                .iter()
                .flat_map(|part| match part {
                    // Inline literal items instead of spreading a fresh array.
                    Expr::List(items) => items.iter().map(js).collect::<Vec<_>>(),
                    other => vec![format!("...{}", js(other))],
                })
                .collect();
            format!("[{}]", rendered.join(", "))
        }

        Expr::Compare { left, op, right } => match op.as_js() {
            Some(op) => format!("({} {op} {})", js(left), js(right)),
            None => {
                let call = format!("__rt.eq({}, {})", js(left), js(right));
                if *op == CompareOp::DeepNotEq { format!("(!{call})") } else { call }
            }
        },

        Expr::Not(inner) => format!("(!{})", js(inner)),
        Expr::Truthy(inner) => format!("__rt.truthy({})", js(inner)),

        Expr::Logical { op, operands, native: true } => {
            let parts: Vec<String> = operands.iter().map(js).collect();
            format!("({})", parts.join(&format!(" {} ", op.as_js())))
        }
        Expr::Logical { op, operands, native: false } => {
            // Python's `and` / `or` with Python truthiness, still
            // short-circuiting: later operands are thunks, so a guard like
            // `item and item["name"]` never evaluates the right side on None.
            let func = match op {
                LogicalOp::And => "__rt.and",
                LogicalOp::Or => "__rt.or",
            };
            // In a test, a later operand that waits is an async thunk, and
            // what it gives is awaited: `screen.has(...) and screen.has(...)`.
            let waits = operands.iter().skip(1).any(Expr::waits);
            let thunk = if waits { "async () =>" } else { "() =>" };
            let mut rendered = js(operands.last().expect("at least two operands"));
            for operand in operands.iter().rev().skip(1) {
                rendered = format!("{func}({}, {thunk} {rendered})", js(operand));
            }
            if waits { format!("(await {rendered})") } else { rendered }
        }

        Expr::Cond { test, then, otherwise } => {
            format!("({} ? {} : {})", js(test), js(then), js(otherwise))
        }

        Expr::List(items) => {
            let rendered: Vec<String> = items.iter().map(js).collect();
            format!("[{}]", rendered.join(", "))
        }

        Expr::Dict(entries) => {
            let rendered: Vec<String> = entries
                .iter()
                .map(|entry| match entry {
                    DictEntry::Pair(key, value) => format!("{}: {}", js_string(key), js(value)),
                    DictEntry::Spread(value) => format!("...{}", js(value)),
                })
                .collect();
            // Parenthesised so it is an expression, not a block.
            format!("({{{}}})", rendered.join(", "))
        }

        Expr::Index { base, index } => match index {
            // Checked, so a missing key raises KeyError, not gives `None`.
            // `__proto__` reads as an object on every dict, so it takes the
            // full check.
            Index::Key(key) if key == "__proto__" => format!("__rt.pyAt({}, {})", js(base), js_string(key)),
            Index::Key(key) => format!("__rt.pyKey({}, {})", js(base), js_string(key)),
            Index::Position(position) => format!("__rt.pyPosition({}, {position})", js(base)),
            Index::Field(key) => format!("{}[{}]", js(base), js_string(key)),
            // `.at()` handles negative positions the way Python does.
            Index::Part(position) => format!("{}.at({position})", js(base)),
            // Checked at run time: an integer position, or a dict key.
            Index::Dynamic(index) => format!("__rt.pyAt({}, {})", js(base), js(index)),
        },
        Expr::Slice { base, start, stop, step } => {
            let part = |part: &Option<Box<Expr>>| part.as_deref().map_or("null".to_string(), js);
            format!("__rt.pySlice({}, {}, {}, {})", js(base), part(start), part(stop), part(step))
        }
        Expr::Arith { op, left, right } => format!("__rt.{}({}, {})", op.function(), js(left), js(right)),
        Expr::Neg(inner) => format!("__rt.pyNeg({})", js(inner)),
        // `[x for row in rows for x in row]`: each item of the outer list is
        // a list; `flatMap` joins them as it goes.
        Expr::Call { function, args } if function == "pyFlat" => match args.as_slice() {
            [Expr::Comprehension { elt, var, unpack, source, conditions }]
                if !elt.waits() && !conditions.iter().any(Expr::waits) =>
            {
                comprehension(elt, var, unpack, source, conditions, true)
            }
            _ => format!("__rt.pyFlat({})", args.iter().map(js).collect::<Vec<_>>().join(", ")),
        },

        // `repr(e)` in `except KeyError as e`: `KeyError('price')`, from the
        // error itself, since `e` holds its message.
        Expr::Call { function, args } if function == "pyRepr" && args.len() == 1 && caught_error(&args[0]).is_some() => {
            format!("__rt.pyErrorRepr({}, {})", js(&args[0]), caught_error(&args[0]).expect("checked"))
        }
        Expr::Format { value, spec, repr: true, float: false } if caught_error(value).is_some() => {
            let shown = format!("__rt.pyErrorRepr({}, {})", js(value), caught_error(value).expect("checked"));
            format!("__rt.pyFormat({shown}, {}, false)", js_string(spec))
        }
        Expr::Call { function, args } => {
            let args: Vec<String> = args.iter().map(js).collect();
            format!("__rt.{function}({})", args.join(", "))
        }
        Expr::Format { value, spec, repr, float: false } => {
            format!("__rt.pyFormat({}, {}, {repr})", js(value), js_string(spec))
        }
        Expr::Format { value, spec, repr, float: true } => {
            format!("__rt.pyFormat({}, {}, {repr}, true)", js(value), js_string(spec))
        }
        // A left-out argument in the middle is `undefined`, so JavaScript
        // uses the parameter's default, as Python would.
        Expr::Helper { name, args, .. } | Expr::Own { name, args } => {
            let args: Vec<String> =
                args.iter().map(|arg| arg.as_ref().map_or("undefined".into(), js)).collect();
            format!("{}({})", js_ident(name), args.join(", "))
        }

        Expr::Comprehension { elt, var, unpack, source, conditions } => {
            comprehension(elt, var, unpack, source, conditions, false)
        }
        Expr::Builtin { func, arg } => {
            let name = match func {
                Builtin::Len => "len",
                Builtin::List => "list",
                Builtin::Reversed => "reversed",
                Builtin::Sorted => "sorted",
            };
            format!("__rt.{name}({})", js(arg))
        }

        Expr::Contains { item, container, negated } => {
            let call = format!("__rt.contains({}, {})", js(container), js(item));
            if *negated { format!("(!{call})") } else { call }
        }
        Expr::Lambda { param, body } => format!("(({}) => {})", js_ident(param), js(body)),
        Expr::Function { params, body } => {
            let params: Vec<String> = params.iter().map(|param| js_ident(param)).collect();
            format!("(({}) => {})", params.join(", "), js(body))
        }

        // `testing.js`, imported as `__t`. What waits is awaited: the test
        // is an async function.
        Expr::Test(call) => {
            let mut parts = Vec::new();
            if let Some(view) = &call.view {
                parts.push(super::view::closure("", Some(view), &mut Counter::default()));
            }
            parts.extend(call.args.iter().map(js));
            if !call.options.is_empty() {
                let pairs: Vec<String> =
                    call.options.iter().map(|(name, value)| format!("{}: {}", js_string(name), js(value))).collect();
                parts.push(format!("{{{}}}", pairs.join(", ")));
            }
            let called = format!("__t.{}({})", call.function, parts.join(", "));
            if call.waits { format!("(await {called})") } else { called }
        }
        Expr::Await { value, .. } => format!("(await {})", js(value)),
        Expr::Walrus { name, value } => format!("({} = {})", js_ident(name), js(value)),
        Expr::Bind { name, value } => format!("(({} = {}), true)", js_ident(name), js(value)),
        Expr::New { class, args } => format!("new {}({})", receiver(class), call_args(args)),
        Expr::Method { target: None, method, args, .. } => format!("super.{method}({})", call_args(args)),
        Expr::Method { target: Some(target), method, args, fallback: None, .. } => {
            format!("{}.{method}({})", receiver(target), call_args(args))
        }
        // A method whose name a builtin value's method has too: the
        // object's when it has one, else the builtin's.
        Expr::Method { target: Some(target), method, args, fallback: Some(fallback), bound } => {
            let name = js_string(method);
            if *bound {
                format!(
                    "((__o) => __rt.hasMethod(__o, {name}) ? __o.{method}({}) : {})({})",
                    call_args(args),
                    js(fallback),
                    js(target)
                )
            } else {
                let target = receiver(target);
                format!("(__rt.hasMethod({target}, {name}) ? {target}.{method}({}) : {})", call_args(args), js(fallback))
            }
        }
    }
}

/// A call's arguments; one left out in the middle is `undefined`, so
/// JavaScript uses the parameter's default, as Python would.
fn call_args(args: &[Option<Expr>]) -> String {
    args.iter().map(|arg| arg.as_ref().map_or("undefined".into(), js)).collect::<Vec<_>>().join(", ")
}

/// What a method is called on or `new` makes, in brackets unless it is
/// one name or call.
fn receiver(target: &Expr) -> String {
    match target {
        Expr::VarRead(_)
        | Expr::PropRead(_)
        | Expr::SignalRead(_)
        | Expr::Index { .. }
        | Expr::Call { .. }
        | Expr::Helper { .. }
        | Expr::Own { .. }
        | Expr::Method { target: Some(_), fallback: None, .. } => js(target),
        _ => format!("({})", js(target)),
    }
}

/// `source.filter(...).map(...)`, or `.flatMap(...)` when each item is a
/// list to join.
fn comprehension(elt: &Expr, var: &str, unpack: &[String], source: &Expr, conditions: &[Expr], flat: bool) -> String {
    // `for i, t in ...` destructures the item: `([i, t]) => ...`.
    let param = pattern(var, unpack);
    // In a test, an item or condition that waits: one item at a
    // time, in order, as Python runs it.
    if elt.waits() || conditions.iter().any(Expr::waits) {
        let test = if conditions.is_empty() {
            "null".to_string()
        } else {
            let tests: Vec<String> = conditions.iter().map(js).collect();
            format!("async ({param}) => {}", tests.join(" && "))
        };
        return format!("(await __t.comprehension({}, {test}, async ({param}) => {}))", js(source), js(elt));
    }
    let mut out = js(source);
    if !conditions.is_empty() {
        let tests: Vec<String> = conditions.iter().map(js).collect();
        out.push_str(&format!(".filter(({param}) => {})", tests.join(" && ")));
    }
    if flat {
        out.push_str(&format!(".flatMap(({param}) => {})", js(elt)));
    } else if !matches!(elt, Expr::VarRead(name) if name == var) {
        // `[t for t in items if ...]` keeps items as they are.
        out.push_str(&format!(".map(({param}) => {})", js(elt)));
    }
    out
}

/// The JavaScript parameter for a loop variable: `todo`, or `[i, todo]`
/// when the item is unpacked.
pub(super) fn pattern(var: &str, unpack: &[String]) -> String {
    if unpack.is_empty() {
        return js_ident(var);
    }
    // `for _, (_, b) in ...`: Python binds a name given twice to the last
    // value. A parameter can't be named twice, so earlier ones are holes.
    let names: Vec<String> = unpack
        .iter()
        .enumerate()
        .map(|(at, name)| if unpack[at + 1..].contains(name) { String::new() } else { js_ident(name) })
        .collect();
    format!("[{}]", names.join(", "))
}

pub(super) fn next_var(counter: &mut Counter, prefix: &str) -> String {
    counter.next += 1;
    format!("__{prefix}{}", counter.next)
}

/// The JavaScript name a Python identifier is emitted as.
pub fn js_name(name: &str) -> String {
    js_ident(name)
}

/// Keep generated identifiers from colliding with JS reserved words.
///
/// A clashing name gets a `$` suffix. Python identifiers cannot contain `$`,
/// so the renamed identifier can never collide with another Python name
/// (`new` becomes `new$`, which no Python `new_` can produce).
pub(super) fn js_ident(name: &str) -> String {
    const RESERVED: &[&str] = &[
        // Reserved words, including those reserved only in strict mode,
        // which ES modules always are.
        "break", "case", "catch", "class", "const", "continue", "debugger", "default", "delete",
        "do", "else", "enum", "export", "extends", "false", "finally", "for", "function", "if",
        "implements", "import", "in", "instanceof", "interface", "let", "new", "null", "package",
        "private", "protected", "public", "return", "static", "super", "switch", "this", "throw",
        "true", "try", "typeof", "var", "void", "while", "with", "yield", "await", "of",
        // Not assignable in strict mode.
        "eval", "arguments",
        // Globals the generated code itself uses. A state named `document`
        // would otherwise break every `document.createElement` after it.
        "document", "window", "globalThis", "undefined",
    ];
    if RESERVED.contains(&name) {
        format!("{name}$")
    } else {
        name.to_string()
    }
}

/// Encode a Rust string as a JS string literal.
pub(super) fn js_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            // Escape line separators, which are literal newlines in JS source.
            '\u{2028}' => out.push_str("\\u2028"),
            '\u{2029}' => out.push_str("\\u2029"),
            // Escape `<` so generated code is safe inside a <script> tag.
            '<' => out.push_str("\\u003c"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

thread_local! {
    /// While an `except ... as e` body is emitted: (`e`, the JavaScript name
    /// of the error it caught), innermost last.
    static CAUGHT: std::cell::RefCell<Vec<(String, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Emit `body` with `name` known to hold the message of the error `error`.
pub(super) fn with_caught(name: &str, error: &str, body: impl FnOnce()) {
    CAUGHT.with(|caught| caught.borrow_mut().push((name.to_string(), error.to_string())));
    body();
    CAUGHT.with(|caught| caught.borrow_mut().pop());
}

/// The JavaScript name of the error `value` holds the message of: `value`
/// being the read of an `except ... as e` name, inside that `except`.
fn caught_error(value: &Expr) -> Option<String> {
    let Expr::VarRead(name) = value else { return None };
    CAUGHT.with(|caught| caught.borrow().iter().rev().find(|(caught, _)| caught == name).map(|(_, error)| error.clone()))
}
