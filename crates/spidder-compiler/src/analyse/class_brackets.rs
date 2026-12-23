//! `div["flex gap-3"](...)`: an element's classes first, in brackets after
//! its name, read as `div(..., className="flex gap-3")` before anything else
//! reads the file. Python allows no positional argument after a keyword, so
//! with the children in the call, `className=` can only come last; the
//! brackets put a container's layout above what it holds.
//!
//! Only element names are read this way, and only where the file doesn't
//! bind the name to something of its own: `handlers[0](value)` is indexing,
//! as ever. Everything after this pass sees a plain `className=`, so the
//! checks on classes, `spidder explain` and the generated code are the same.

use std::cell::RefCell;
use std::collections::HashSet;

use ruff_python_ast::visitor::source_order::{self, SourceOrderVisitor};
use ruff_python_ast::visitor::transformer::{Transformer, walk_expr};
use ruff_python_ast::{self as ast, AtomicNodeIndex, Expr as PyExpr, ExprContext, Stmt};
use ruff_text_size::Ranged;

use super::names::ELEMENTS;
use crate::error::{CompileError, ErrorKind};

/// Rewrite every `element["classes"](...)` in `suite` as `element(..., className="classes")`.
pub(super) fn rewrite(suite: &mut [Stmt]) -> Result<(), CompileError> {
    let mut bindings = Bindings::default();
    for stmt in suite.iter() {
        bindings.visit_stmt(stmt);
    }
    let rewriter = Rewriter { bound: bindings.names, error: RefCell::new(None) };
    for stmt in suite.iter_mut() {
        rewriter.visit_stmt(stmt);
    }
    match rewriter.error.into_inner() {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

/// Every name the file binds to something of its own: assigned, a
/// parameter, a `def` or a class, or imported from anywhere but `spidder`.
#[derive(Default)]
struct Bindings {
    names: HashSet<String>,
}

impl<'a> SourceOrderVisitor<'a> for Bindings {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(func) => {
                self.names.insert(func.name.to_string());
            }
            Stmt::ClassDef(class) => {
                self.names.insert(class.name.to_string());
            }
            // `from spidder import div` names the element itself.
            Stmt::ImportFrom(import) if import.module.as_ref().is_some_and(|module| module.as_str() == "spidder") => {
                for alias in &import.names {
                    if let Some(asname) = &alias.asname
                        && asname.as_str() != alias.name.as_str()
                    {
                        self.names.insert(asname.to_string());
                    }
                }
            }
            Stmt::ImportFrom(import) => {
                for alias in &import.names {
                    self.names.insert(alias.asname.as_ref().unwrap_or(&alias.name).to_string());
                }
            }
            Stmt::Import(import) => {
                for alias in &import.names {
                    let name = alias.asname.as_ref().map(|name| name.to_string());
                    self.names.insert(name.unwrap_or_else(|| alias.name.split('.').next().unwrap_or("").to_string()));
                }
            }
            _ => {}
        }
        source_order::walk_stmt(self, stmt);
    }

    fn visit_expr(&mut self, expr: &'a PyExpr) {
        if let PyExpr::Name(name) = expr
            && name.ctx == ExprContext::Store
        {
            self.names.insert(name.id.to_string());
        }
        source_order::walk_expr(self, expr);
    }

    fn visit_parameter(&mut self, parameter: &'a ast::Parameter) {
        self.names.insert(parameter.name.to_string());
        source_order::walk_parameter(self, parameter);
    }
}

struct Rewriter {
    bound: HashSet<String>,
    error: RefCell<Option<CompileError>>,
}

impl Rewriter {
    fn fail(&self, error: CompileError) {
        self.error.borrow_mut().get_or_insert(error);
    }

    /// The element `expr` names, unless the file binds the name itself.
    fn element(&self, expr: &PyExpr) -> Option<String> {
        let PyExpr::Name(name) = expr else { return None };
        let tag = name.id.as_str();
        (ELEMENTS.contains(&tag) && !self.bound.contains(tag)).then(|| tag.to_string())
    }

    /// `div["classes"](...)` as `div(..., className="classes")`.
    fn rewrite(&self, call: &mut ast::ExprCall) {
        let PyExpr::Subscript(subscript) = call.func.as_ref() else { return };
        let PyExpr::Name(name) = subscript.value.as_ref() else { return };
        let tag = name.id.to_string();
        // One string, or an expression that gives one: not `div["a", "b"]` or `div[1:2]`.
        if matches!(subscript.slice.as_ref(), PyExpr::Tuple(_) | PyExpr::Slice(_)) {
            self.fail(CompileError::new(ErrorKind::ClassesNotOneString { tag }, subscript.slice.range().start()));
            return;
        }
        let twice = call.arguments.keywords.iter().find(|keyword| {
            keyword.arg.as_ref().is_some_and(|arg| matches!(arg.as_str(), "className" | "class_name"))
        });
        if let Some(keyword) = twice {
            self.fail(CompileError::new(ErrorKind::ClassesTwice { tag }, keyword.range().start()));
            return;
        }
        let classes = (*subscript.slice).clone();
        let element = PyExpr::Name(name.clone());
        let range = classes.range();
        *call.func = element;
        call.arguments.keywords.push(ast::Keyword {
            range,
            node_index: AtomicNodeIndex::default(),
            arg: Some(ast::Identifier::new("className", range)),
            value: classes,
        });
    }
}

impl Transformer for Rewriter {
    fn visit_expr(&self, expr: &mut PyExpr) {
        if let PyExpr::Call(call) = expr {
            let classes_first = matches!(call.func.as_ref(), PyExpr::Subscript(subscript) if self.element(&subscript.value).is_some());
            if classes_first {
                // The brackets are the call's own: read what is in them, and the arguments.
                if let PyExpr::Subscript(subscript) = call.func.as_mut() {
                    self.visit_expr(&mut subscript.slice);
                }
                for arg in call.arguments.args.iter_mut() {
                    self.visit_expr(arg);
                }
                for keyword in call.arguments.keywords.iter_mut() {
                    self.visit_expr(&mut keyword.value);
                }
                self.rewrite(call);
                return;
            }
        }
        // `div["flex"]` on its own: the classes, without the call that places it.
        if let PyExpr::Subscript(subscript) = expr
            && subscript.ctx == ExprContext::Load
            && let Some(tag) = self.element(&subscript.value)
        {
            self.fail(CompileError::new(ErrorKind::ClassesNotCalled { tag }, subscript.range().start()));
            return;
        }
        walk_expr(self, expr);
    }
}
