//! The finished file, read back.
//!
//! This is the last guard: whatever a description did to the parts before
//! it, a file that holds anything but types and address functions is not
//! written. It parses the file as Python and allows only the few shapes
//! `write` uses. It takes nothing on trust from the other parts but the text
//! of the two helpers.

use std::collections::BTreeSet;

use ruff_python_ast::{self as ast, Expr, Stmt};

use super::write::{PART, QUERY};

type Check = Result<(), String>;

pub fn verify(file: &str) -> Check {
    if let Some(bad) = file.chars().find(|c| *c != '\n' && !(' '..='~').contains(c)) {
        return Err(format!("the character U+{:04X}", bad as u32));
    }
    let suite = ruff_python_parser::parse_module(file).map_err(|err| format!("it isn't Python: {err}"))?.into_suite();
    let mut classes: BTreeSet<&str> = BTreeSet::new();
    let mut names: BTreeSet<&str> = BTreeSet::new();
    for stmt in &suite {
        let name = match stmt {
            Stmt::ClassDef(class) => class.name.as_str(),
            Stmt::Assign(ast::StmtAssign { targets, .. }) => match targets.as_slice() {
                [Expr::Name(name)] => name.id.as_str(),
                _ => return Err("an assignment".to_string()),
            },
            Stmt::FunctionDef(function) => {
                if !names.insert(function.name.as_str()) {
                    return Err("two functions with one name".to_string());
                }
                continue;
            }
            _ => continue,
        };
        if !names.insert(name) || !classes.insert(name) {
            return Err("two classes with one name".to_string());
        }
    }
    let used: BTreeSet<&str> = ["Any", "NotRequired", "TypedDict", "quote", "urlencode"].into();
    if names.iter().any(|name| used.contains(name) || BUILT_IN.contains(name)) {
        return Err("a name that hides one the file uses".to_string());
    }
    let mut stmts = suite.iter();
    if !stmts.next().is_some_and(|first| text_of(first) == Some("The types and addresses of your backend.")) {
        return Err("no first line".to_string());
    }
    for stmt in stmts {
        match stmt {
            Stmt::ImportFrom(import) => imports(import)?,
            Stmt::ClassDef(class) => class_def(class, &classes)?,
            Stmt::Assign(assign) => call_form(assign, &classes)?,
            Stmt::FunctionDef(function) => {
                use ruff_text_size::Ranged;
                let whole = &file[function.range()];
                match function.name.as_str() {
                    "_part" if whole == PART.trim_end() => {}
                    "_query" if whole == QUERY.trim_end() => {}
                    _ => address(function, &classes)?,
                }
            }
            _ => return Err("a statement of another kind".to_string()),
        }
    }
    Ok(())
}

const BUILT_IN: &[&str] = &["ValueError", "bool", "dict", "float", "int", "isinstance", "list", "str", "tuple"];

fn text_of(stmt: &Stmt) -> Option<&str> {
    let Stmt::Expr(expr) = stmt else { return None };
    string(&expr.value)
}

fn string(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::StringLiteral(text) if !text.value.is_implicit_concatenated() => Some(text.value.to_str()),
        _ => None,
    }
}

fn name(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Name(name) => Some(name.id.as_str()),
        _ => None,
    }
}

fn imports(import: &ast::StmtImportFrom) -> Check {
    let allowed: &[&str] = match import.module.as_ref().map(ast::Identifier::as_str) {
        Some("__future__") => &["annotations"],
        Some("typing") => &["Any", "NotRequired", "TypedDict"],
        Some("urllib.parse") => &["quote", "urlencode"],
        _ => return Err("an import".to_string()),
    };
    let fits = |alias: &ast::Alias| alias.asname.is_none() && allowed.contains(&alias.name.as_str());
    if import.level == 0 && import.names.iter().all(fits) { Ok(()) } else { Err("an import".to_string()) }
}

fn class_def(class: &ast::StmtClassDef, classes: &BTreeSet<&str>) -> Check {
    let bases = class.arguments.as_deref().map(|given| (&*given.args, given.keywords.is_empty()));
    let plain = class.decorator_list.is_empty() && class.type_params.is_none();
    if !plain || !matches!(bases, Some(([base], true)) if name(base) == Some("TypedDict")) {
        return Err("a class that isn't a TypedDict".to_string());
    }
    for stmt in &class.body {
        match stmt {
            Stmt::AnnAssign(field) if field.value.is_none() && name(&field.target).is_some() => {
                hint(&field.annotation, classes)?;
            }
            Stmt::Pass(_) => {}
            _ => return Err("a class with more than fields".to_string()),
        }
    }
    Ok(())
}

/// `Line = TypedDict("Line", {"class": str})`.
fn call_form(assign: &ast::StmtAssign, classes: &BTreeSet<&str>) -> Check {
    let wrong = || Err("an assignment that isn't a TypedDict".to_string());
    let Expr::Call(call) = &*assign.value else { return wrong() };
    let [title, Expr::Dict(fields)] = &*call.arguments.args else { return wrong() };
    if name(&call.func) != Some("TypedDict") || !call.arguments.keywords.is_empty() || string(title) != name(&assign.targets[0]) {
        return wrong();
    }
    for item in &fields.items {
        if item.key.as_ref().and_then(string).is_none() {
            return wrong();
        }
        hint(&item.value, classes)?;
    }
    Ok(())
}

/// A type: names the file knows, `|`, `list[...]`, `dict[str, ...]`.
fn hint(expr: &Expr, classes: &BTreeSet<&str>) -> Check {
    let wrong = || Err("a type that isn't one".to_string());
    match expr {
        Expr::NoneLiteral(_) => Ok(()),
        Expr::Name(name) => {
            let known = ["Any", "bool", "float", "int", "str"].contains(&name.id.as_str());
            if known || classes.contains(name.id.as_str()) { Ok(()) } else { wrong() }
        }
        Expr::BinOp(either) if either.op == ast::Operator::BitOr => {
            hint(&either.left, classes)?;
            hint(&either.right, classes)
        }
        Expr::Subscript(of) => match (name(&of.value), &*of.slice) {
            (Some("list" | "NotRequired"), inner) => hint(inner, classes),
            (Some("dict"), Expr::Tuple(pair)) => match pair.elts.as_slice() {
                [key, inner] if name(key) == Some("str") => hint(inner, classes),
                _ => wrong(),
            },
            _ => wrong(),
        },
        // A type written before its class. Python reads it as code too.
        Expr::StringLiteral(_) => match string(expr).map(ruff_python_parser::parse_expression) {
            Some(Ok(parsed)) if !matches!(&*parsed.syntax().body, Expr::StringLiteral(_)) => hint(&parsed.syntax().body, classes),
            _ => wrong(),
        },
        _ => wrong(),
    }
}

/// A function that puts text, `_part(...)` and `_query([...])` together,
/// and starts at the root of the page's own server.
fn address(function: &ast::StmtFunctionDef, classes: &BTreeSet<&str>) -> Check {
    let wrong = |why: &str| Err(format!("a function {why}"));
    let given = &function.parameters;
    let plain = function.decorator_list.is_empty() && !function.is_async && function.type_params.is_none();
    if !plain || !function.name.ends_with("_url") || function.returns.as_deref().and_then(name) != Some("str") {
        return wrong("that isn't an address");
    }
    if given.vararg.is_some() || given.kwarg.is_some() || !given.kwonlyargs.is_empty() || !given.posonlyargs.is_empty() {
        return wrong("that takes something else");
    }
    let mut takes: BTreeSet<&str> = BTreeSet::new();
    for one in &given.args {
        if !one.default.as_deref().is_none_or(Expr::is_none_literal_expr) {
            return wrong("with a default");
        }
        hint(one.parameter.annotation.as_deref().ok_or("a function without types")?, classes)?;
        takes.insert(one.parameter.name.as_str());
    }
    if takes.iter().any(|name| BUILT_IN.contains(name) || ["_part", "_query", "quote", "urlencode"].contains(name)) {
        return wrong("that hides a name it uses");
    }
    let [about, Stmt::Return(ast::StmtReturn { value: Some(value), .. })] = function.body.as_slice() else {
        return wrong("that does more than return");
    };
    if text_of(about).is_none() {
        return wrong("that does more than return");
    }
    // `a + b + c` is `(a + b) + c`: the parts come off its end. `path` is
    // what they make, with `x` where a value goes.
    let mut whole: &Expr = value;
    let mut path = String::new();
    loop {
        let (before, part) = match whole {
            Expr::BinOp(sum) if sum.op == ast::Operator::Add => (Some(&*sum.left), &*sum.right),
            first => (None, first),
        };
        if let Some(text) = string(part) {
            path.insert_str(0, text);
        }
        let Some(before) = before else {
            let own = string(part).is_some() && path.starts_with('/') && !path.starts_with("//");
            let plain = !path.contains(['\\', '?', '#', '%']) && !path.split('/').any(|one| one == "." || one == "..");
            return if own && plain { Ok(()) } else { wrong("that could leave the page's own server") };
        };
        let fits = match part {
            Expr::StringLiteral(_) => true,
            Expr::Call(call) if call.arguments.keywords.is_empty() => match (name(&call.func), &*call.arguments.args) {
                (Some("_part"), [value, said]) => {
                    path.insert(0, 'x');
                    name(value).is_some_and(|name| takes.contains(name) && string(said) == Some(name))
                }
                // The end of the address: nothing may come after it.
                (Some("_query"), [Expr::List(options)]) => path.is_empty() && options.elts.iter().all(|option| match option {
                    Expr::Tuple(pair) => matches!(pair.elts.as_slice(), [wire, value]
                        if string(wire).is_some() && name(value).is_some_and(|name| takes.contains(name))),
                    _ => false,
                }),
                _ => false,
            },
            _ => false,
        };
        if !fits {
            return wrong("that puts something else in an address");
        }
        whole = before;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TOP: &str = "\"\"\"The types and addresses of your backend.\"\"\"\n\nfrom typing import Any, NotRequired, TypedDict\nfrom urllib.parse import quote, urlencode\n\n\n";

    fn check(rest: &str) -> Check {
        verify(&format!("{TOP}{PART}\n\n{QUERY}\n\n{rest}"))
    }

    #[test]
    fn types_and_addresses_pass() {
        for good in [
            "class A(TypedDict):\n    a: int\n    b: NotRequired[list[A | None]]\n    c: dict[str, Any]\n",
            "class A(TypedDict):\n    pass\n",
            "A = TypedDict(\"A\", {\"a-b\": NotRequired[\"A | None\"], \"c\": str})\n",
            "def a_url() -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n",
            "def a_url(b: int, c: list[str] | None = None) -> str:\n    \"\"\"x\"\"\"\n    return \"/a/\" + _part(b, \"b\") + \"/d\" + _query([(\"c\", c)])\n",
        ] {
            assert_eq!(check(good), Ok(()), "{good}");
        }
    }

    #[test]
    fn anything_else_is_refused() {
        let url = |line: &str| format!("def a_url(b: str) -> str:\n    \"\"\"x\"\"\"\n    return {line}\n");
        let bad = [
            // Code.
            "import os\n",
            "from os import system\n",
            "from typing import Any as str\n",
            "from .typing import Any\n",
            "from typing import *\n",
            "print(1)\n",
            "\"text\"\n",
            "x = 1\n",
            "x: int = 1\n",
            "if True:\n    pass\n",
            "async def a_url() -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n",
            // Classes.
            "class A:\n    a: int\n",
            "class A(dict):\n    a: int\n",
            "class A(TypedDict, total=False):\n    a: int\n",
            "@Any\nclass A(TypedDict):\n    a: int\n",
            "class A(TypedDict):\n    a: int = 1\n",
            "class A(TypedDict):\n    a = 1\n",
            "class A(TypedDict):\n    a: print(1)\n",
            "class A(TypedDict):\n    a: B\n",
            "class A(TypedDict):\n    a: quote\n",
            "class A(TypedDict):\n    a: \"print(1)\"\n",
            "class A(TypedDict):\n    a: \"'int'\"\n",
            "class A(TypedDict):\n    a: list[int, str]\n",
            "class A(TypedDict):\n    a: dict[int, str]\n",
            "class A(TypedDict):\n    a: int\n\n\nclass A(TypedDict):\n    a: str\n",
            "class str(TypedDict):\n    a: int\n",
            "class quote(TypedDict):\n    a: int\n",
            "A = TypedDict(\"B\", {\"a\": int})\n",
            "A = TypedDict(\"A\", {\"a\": int}, total=False)\n",
            "A = TypedDict(\"A\", {\"a\": print(1)})\n",
            "A = TypedDict(\"A\", {**print(1)})\n",
            "A = Any(\"A\", {\"a\": int})\n",
            // Functions.
            "def a() -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n",
            "def a_url():\n    \"\"\"x\"\"\"\n    return \"/a\"\n",
            "@quote\ndef a_url() -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n",
            "def a_url(b) -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n",
            "def a_url(b: str = \"secret\") -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n",
            "def a_url(*b: str) -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n",
            "def a_url(**b: str) -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n",
            "def a_url(_part: str) -> str:\n    \"\"\"x\"\"\"\n    return \"/a/\" + _part(_part, \"_part\")\n",
            "def a_url() -> str:\n    print(1)\n    return \"/a\"\n",
            "def a_url() -> str:\n    \"\"\"x\"\"\"\n    print(1)\n    return \"/a\"\n",
            "def a_url() -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n\n\ndef a_url() -> str:\n    \"\"\"x\"\"\"\n    return \"/b\"\n",
            "def _part(value: Any, name: str) -> str:\n    return value\n",
            // A character that can't be seen, or that turns the line around.
            "class A(TypedDict):\n    a: int  # \u{202e}\n",
            "class A(TypedDict):\n    a: int  # \r\n",
            "class A(TypedDict):\n\ta: int\n",
        ];
        for bad in bad {
            assert!(check(bad).is_err(), "passed: {bad}");
        }
        for line in [
            "b", "_part(b, \"b\")", "\"/a/\" + b", "\"/a/\" + quote(b)", "\"/a/\" + _part(c, \"c\")",
            "\"/a/\" + _part(b)", "\"/a/\" + _part(b, b)", "\"/a/\" + _part(b, \"c\")", "\"/a/\" + _part(b.x, \"b\")", "f\"/a/{b}\"",
            "\"/a/\" - _part(b, \"b\")", "\"/a\" + _query([(b, b)])", "\"/a\" + _query(b)", "\"/a\" + _query([(\"b\", quote(b))])",
            "\"/a\" + _query([(\"b\", b)]) + \"/c\"", "\"//evil.example\"", "\"/\" + \"/evil.example\"", "\"https://evil.example\"",
            "\"\"", "\"a\"", "\"/\\\\evil.example\"", "\"/a/../b\"", "\"/a/.\" + \"./b\"", "\"/a?b=1\"", "\"/a#b\"", "\"/a%2e\"",
        ] {
            assert!(check(&url(line)).is_err(), "passed: {line}");
        }
        let empty = "def a_url(b: str) -> str:\n    \"\"\"x\"\"\"\n    return \"/a\"\n";
        assert!(verify(empty).is_err(), "a file with no first line passed");
    }
}
