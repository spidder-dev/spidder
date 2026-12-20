//! Error messages that need to look at what was written, to say what is
//! wrong and what to write instead.

use super::*;

pub(super) fn stmt_label(stmt: &Stmt) -> &'static str {
    match stmt {
        Stmt::If(_) => {
            "an `if` statement. A component body runs once, so branch in the view \
             instead: `p(\"Open\") if is_open else p(\"Closed\")`"
        }
        Stmt::For(_) => {
            "a `for` loop. A component body runs once, so render lists in the view \
             with a comprehension instead: `ul([li(t) for t in todos])`"
        }
        Stmt::While(_) => "`while`",
        Stmt::FunctionDef(_) => "a nested function",
        Stmt::ClassDef(_) => "a class",
        Stmt::Assign(_) => "an assignment that is not `state(...)`",
        Stmt::Import(_) | Stmt::ImportFrom(_) => "an import inside a component",
        _ => "this statement",
    }
}

pub(super) fn expr_label(expr: &PyExpr) -> &'static str {
    match expr {
        PyExpr::Call(_) => "a function call",
        PyExpr::Attribute(_) => "an attribute access (use `item[\"field\"]` for dicts)",
        PyExpr::Lambda(_) => "a lambda",
        PyExpr::Set(_) | PyExpr::SetComp(_) => "a set",
        PyExpr::DictComp(_) => "a dict comprehension",
        PyExpr::Generator(_) => "a generator expression (use a list comprehension)",
        PyExpr::Tuple(_) => "a tuple",
        PyExpr::BinOp(_) => "an operator other than `+`",
        PyExpr::BytesLiteral(_) => "a bytes literal: strings here are text, `\"...\"`",
        PyExpr::NumberLiteral(_) => "a complex number",
        PyExpr::Await(_) => "`await`: a request's value arrives by itself, as `data, loading, error = fetch(url)`",
        PyExpr::Yield(_) | PyExpr::YieldFrom(_) => "`yield`",
        PyExpr::Starred(_) => "`*` here: spread a list inside a list, `[*items, item]`",
        PyExpr::Slice(_) => "a slice outside `[...]`",
        PyExpr::EllipsisLiteral(_) => "`...`",
        PyExpr::FString(_) | PyExpr::TString(_) => "this f-string",
        _ => "this expression",
    }
}

impl<'a> Analyser<'a> {
    /// If `call` mutates a value in place, explain the immutable alternative.
    pub(super) fn mutation_error(&self, call: &ast::ExprCall) -> Option<CompileError> {
        let PyExpr::Attribute(attribute) = call.func.as_ref() else {
            return None;
        };
        let method = attribute.attr.as_str();
        if !MUTATORS.contains(&method) {
            return None;
        }
        let target = match attribute.value.as_ref() {
            PyExpr::Name(name) => name.id.to_string(),
            _ => "value".to_string(),
        };
        // A test changes a list it made as a line of its own; in a lambda,
        // what it wants is most likely a callback's calls.
        if self.in_test {
            return Some(CompileError::new(
                ErrorKind::MutationInTest { target, method: method.to_string() },
                call.range().start(),
            ));
        }
        // In a helper there is no setter: a value it did not make is the caller's.
        if self.in_helper {
            let copy = match method {
                "add" | "discard" => format!("mine = set({target})"),
                "update" | "setdefault" | "popitem" | "subtract" => format!("mine = {{**{target}}}"),
                _ => format!("mine = list({target})"),
            };
            return Some(CompileError::new(
                ErrorKind::ChangeOutside { what: format!("{target}.{method}()"), target, copy },
                call.range().start(),
            ));
        }
        // Shared state's setter is a signal of its own, so a value without
        // one here falls back to the usual name.
        let setter = self
            .signals
            .iter()
            .rev()
            .find(|signal| signal.name == target)
            .map(|signal| signal.setter.clone())
            .filter(|setter| !setter.is_empty())
            .unwrap_or_else(|| format!("set_{target}"));
        // A set's changes have set operators; a dict's, a dict written out.
        let is_set = self.signals.iter().rev().find(|signal| signal.name == target).is_some_and(|signal| self.kind(&signal.initial) == Kind::Set);
        let hint = match method {
            "add" => format!("`{setter}({target} | {{item}})`"),
            "update" if is_set => format!("`{setter}({target} | more)`"),
            "discard" | "remove" if is_set => format!("`{setter}({target} - {{item}})`"),
            "clear" if is_set => format!("`{setter}(set())`"),
            "append" => format!("`{setter}({target} + [item])`"),
            "extend" => format!("`{setter}({target} + more)`"),
            "remove" | "pop" | "discard" => {
                format!("`{setter}([x for x in {target} if x != item])`")
            }
            "sort" => format!("`{setter}(sorted({target}))`"),
            "reverse" => format!("`{setter}(list(reversed({target})))`"),
            "update" => format!("`{setter}({{**{target}, \"key\": value}})`"),
            "setdefault" => format!("`{setter}({{\"key\": value, **{target}}})`"),
            "clear" => format!("`{setter}([])`"),
            _ => format!("`{setter}(new_value)`"),
        };
        Some(CompileError::new(
            ErrorKind::Mutation { target, method: method.to_string(), hint },
            call.range().start(),
        ))
    }

    /// The error for a call that is neither an element nor a builtin.
    pub(super) fn call_error(&self, call: &ast::ExprCall) -> CompileError {
        let offset = call.range().start();
        match call.func.as_ref() {
            // `str(cell(row))`: what a builder builds goes in the view, not in a value.
            PyExpr::Name(name) if self.builder_prop(name.id.as_str()).is_some() => {
                CompileError::new(ErrorKind::BuilderAsValue { name: name.id.to_string() }, offset)
            }
            // `set_cart(...)` in a helper: only a component sets shared state.
            PyExpr::Name(name)
                if self.local(name.id.as_str()).is_none()
                    && self
                        .definition(name.id.as_str())
                        .is_some_and(|definition| matches!(definition.defines, Defines::SharedSetter)) =>
            {
                CompileError::new(ErrorKind::SharedOutsideComponent { name: name.id.to_string() }, offset)
            }
            // `input(id=unique_id())`: made once, on a line of the body.
            PyExpr::Name(name) if name.id.as_str() == "unique_id" && self.spidders("unique_id") => {
                CompileError::new(ErrorKind::UniqueIdPlace, offset)
            }
            // `focus(...)` outside a handler: it moves focus when something happens.
            PyExpr::Name(name) if name.id.as_str() == "focus" && self.spidders("focus") => {
                CompileError::new(ErrorKind::FocusPlace, offset)
            }
            PyExpr::Name(name) => {
                CompileError::new(ErrorKind::UnsupportedCall { name: name.id.to_string() }, offset)
            }
            PyExpr::Attribute(attribute) => CompileError::new(
                ErrorKind::UnsupportedCall { name: format!(".{}", attribute.attr) },
                offset,
            ),
            _ => CompileError::new(ErrorKind::UnsupportedExpr { found: "a function call" }, offset),
        }
    }
}
