//! Stage 2 — component analysis.
//!
//! Walks the Python AST and produces a `ComponentIR`: which values are
//! reactive, which DOM node each one feeds, and which handlers write back. The
//! compile-time dependency discovery done here is what lets the runtime skip
//! both a virtual tree and dependency arrays.
//!
//! The analyser also decides where Python and JavaScript semantics differ —
//! truthiness, equality, the meaning of `+` — using a small kind inference:
//! a signal's kind comes from its initial value, so `state([])` holds a list.

use ruff_python_ast::{self as ast, Expr as PyExpr, Stmt};
use ruff_text_size::{Ranged, TextSize};

use crate::error::{CompileError, ErrorKind};
use crate::ir::{
    Builtin, CompareOp, ComponentIR, DictEntry, Expr, Handler, Index, LogicalOp, Node, Signal,
};

/// HTML elements supported in V1.
const ELEMENTS: &[&str] = &[
    "div", "span", "p", "h1", "h2", "h3", "h4", "h5", "h6", "button", "input", "textarea", "label",
    "a", "ul", "ol", "li", "section", "header", "footer", "nav", "main", "form", "img", "table",
    "thead", "tbody", "tr", "td", "th",
];

/// Attribute names that are not children, classes or handlers.
const PASSTHROUGH_ATTRS: &[&str] = &[
    "placeholder", "type", "value", "href", "src", "alt", "id", "name", "disabled", "checked",
    "rows", "cols", "target", "rel", "for_", "aria_label",
];

/// Builtins callable from a view.
const BUILTINS: &[&str] = &["len", "list", "reversed", "sorted"];

/// Python builtins we do not support yet. Named so a call to one is reported
/// as an unsupported function, not as an unknown HTML element.
const OTHER_PYTHON_BUILTINS: &[&str] = &[
    "abs", "all", "any", "bool", "dict", "enumerate", "filter", "float", "format", "int",
    "isinstance", "map", "max", "min", "print", "range", "repr", "round", "set", "str", "sum",
    "tuple", "type", "zip",
];

/// Methods that change a list, dict or set in place.
const MUTATORS: &[&str] = &[
    "append", "extend", "insert", "remove", "pop", "clear", "sort", "reverse", "update",
    "setdefault", "popitem", "add", "discard",
];

/// Parse `source` and analyse the first `@component` function it contains.
pub fn analyse(source: &str) -> Result<ComponentIR, CompileError> {
    let parsed = ruff_python_parser::parse_module(source).map_err(|err| {
        CompileError::new(ErrorKind::Syntax(err.error.to_string()), err.location.start())
    })?;

    let suite = parsed.into_suite();
    for stmt in &suite {
        if let Some(func) = component_function(stmt)? {
            return Analyser::new().component(func);
        }
    }
    Err(CompileError::new(ErrorKind::NoComponent, TextSize::new(0)))
}

/// If `stmt` carries an `@component` decorator, return the function it decorates.
fn component_function(stmt: &Stmt) -> Result<Option<&ast::StmtFunctionDef>, CompileError> {
    match stmt {
        Stmt::FunctionDef(func) if has_component_decorator(&func.decorator_list) => Ok(Some(func)),
        Stmt::ClassDef(class) if has_component_decorator(&class.decorator_list) => Err(
            CompileError::new(
                ErrorKind::ComponentNotFunction { found: "class" },
                class.range().start(),
            ),
        ),
        _ => Ok(None),
    }
}

/// Whether an assignment's right-hand side is a `state(...)` call.
fn is_state_call(value: &PyExpr) -> bool {
    matches!(
        value,
        PyExpr::Call(call)
            if matches!(call.func.as_ref(), PyExpr::Name(name) if name.id.as_str() == "state")
    )
}

fn has_component_decorator(decorators: &[ast::Decorator]) -> bool {
    decorators.iter().any(|decorator| {
        matches!(
            &decorator.expression,
            PyExpr::Name(name) if name.id.as_str() == "component"
        )
    })
}

/// What the analyser knows statically about a value's type.
///
/// Coarse on purpose: it only needs to answer "do JavaScript and Python agree
/// here?". They agree on truthiness and `==` for scalars (strings, numbers,
/// booleans, `None`) and disagree for lists and dicts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Scalar,
    List,
    Dict,
    Unknown,
}

/// How a loop variable is bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LocalKind {
    /// A list row's item, which is reactive: reading it subscribes.
    Row,
    /// A plain value: a value-position comprehension or a key function.
    Value,
}

/// The signals and loop variables in scope while walking one component.
#[derive(Clone)]
struct Analyser {
    signals: Vec<Signal>,
    /// Innermost last, so inner loop variables shadow outer names.
    locals: Vec<(String, LocalKind)>,
}

impl Analyser {
    fn new() -> Self {
        Self { signals: Vec::new(), locals: Vec::new() }
    }

    /// A copy of this scope with one more loop variable.
    fn with_local(&self, name: &str, kind: LocalKind) -> Self {
        let mut inner = self.clone();
        inner.locals.push((name.to_string(), kind));
        inner
    }

    fn local(&self, name: &str) -> Option<LocalKind> {
        self.locals.iter().rev().find(|(local, _)| local == name).map(|(_, kind)| *kind)
    }

    fn component(mut self, func: &ast::StmtFunctionDef) -> Result<ComponentIR, CompileError> {
        let mut root = None;

        for stmt in &func.body {
            match stmt {
                // `count, set_count = state(0)` declares a signal.
                Stmt::Assign(assign) if is_state_call(&assign.value) => {
                    let signal = self.signal(assign)?;
                    self.signals.push(signal);
                }
                Stmt::Return(ret) => {
                    let value = ret.value.as_ref().ok_or_else(|| {
                        CompileError::new(
                            ErrorKind::MissingReturn { name: func.name.to_string() },
                            ret.range().start(),
                        )
                    })?;
                    root = Some(self.node(value)?);
                }
                // A docstring or other bare literal is harmless; skip it.
                Stmt::Expr(expr) if matches!(expr.value.as_ref(), PyExpr::StringLiteral(_)) => {}
                other => {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedStatement { found: stmt_label(other) },
                        other.range().start(),
                    ));
                }
            }
        }

        let root = root.ok_or_else(|| {
            CompileError::new(
                ErrorKind::MissingReturn { name: func.name.to_string() },
                func.range().start(),
            )
        })?;

        Ok(ComponentIR { name: func.name.to_string(), signals: self.signals, root })
    }

    /// Analyse `value, setter = state(initial)`.
    fn signal(&self, assign: &ast::StmtAssign) -> Result<Signal, CompileError> {
        let offset = assign.range().start();

        let [PyExpr::Tuple(target)] = assign.targets.as_slice() else {
            return Err(CompileError::new(ErrorKind::StateBinding, offset));
        };
        let [PyExpr::Name(value), PyExpr::Name(setter)] = target.elts.as_slice() else {
            return Err(CompileError::new(ErrorKind::StateBinding, offset));
        };

        let PyExpr::Call(call) = assign.value.as_ref() else {
            return Err(CompileError::new(ErrorKind::StateBinding, offset));
        };
        if call.arguments.args.len() != 1 {
            return Err(CompileError::new(
                ErrorKind::StateArity { found: call.arguments.args.len() },
                offset,
            ));
        }

        Ok(Signal {
            name: value.id.to_string(),
            setter: setter.id.to_string(),
            initial: self.expr(&call.arguments.args[0])?,
        })
    }

    // --- View nodes -----------------------------------------------------

    /// Analyse a view expression into a `Node`.
    fn node(&self, expr: &PyExpr) -> Result<Node, CompileError> {
        match expr {
            // `len(items)` and friends in child position are text.
            PyExpr::Call(call) if builtin_name(call).is_some() => Ok(Node::Text(self.expr(expr)?)),
            PyExpr::Call(call) => {
                let (node, key) = self.element(call)?;
                if let Some(key) = key {
                    return Err(CompileError::new(ErrorKind::KeyOutsideList, key.range().start()));
                }
                Ok(node)
            }
            // When both branches are plain values (`"On" if x else "Off"`),
            // keep one text node and rewrite it, rather than swapping nodes.
            PyExpr::If(cond) if is_text_value(&cond.body) && is_text_value(&cond.orelse) => {
                Ok(Node::Text(self.expr(expr)?))
            }
            // Otherwise `a if test else b` in child position swaps subtrees.
            PyExpr::If(cond) => Ok(Node::Show {
                test: self.truthy(self.expr(&cond.test)?),
                then: self.branch(&cond.body)?,
                otherwise: self.branch(&cond.orelse)?,
            }),
            // `[li(t) for t in todos]` in child position renders a keyed list.
            PyExpr::ListComp(comp) => self.each(comp),
            // A bare literal or name in child position is text.
            _ => Ok(Node::Text(self.expr(expr)?)),
        }
    }

    /// Analyse one branch of a conditional. `None` means "render nothing".
    fn branch(&self, expr: &PyExpr) -> Result<Option<Box<Node>>, CompileError> {
        match expr {
            PyExpr::NoneLiteral(_) => Ok(None),
            other => Ok(Some(Box::new(self.node(other)?))),
        }
    }

    /// Analyse `[row for var in source if cond]` in child position.
    fn each(&self, comp: &ast::ExprListComp) -> Result<Node, CompileError> {
        let (var, source, conditions) = self.generator(comp)?;

        // Filters run over plain items as part of computing the visible list.
        let source = if conditions.is_empty() {
            source
        } else {
            Expr::Comprehension {
                elt: Box::new(Expr::VarRead(var.clone())),
                var: var.clone(),
                source: Box::new(self.iterable(source)),
                conditions,
            }
        };

        // The row's item is reactive inside the row, so a replaced item updates
        // only the nodes that read it.
        let row_scope = self.with_local(&var, LocalKind::Row);
        let (row, key) = match comp.elt.as_ref() {
            PyExpr::Call(call) if builtin_name(call).is_none() => row_scope.element(call)?,
            PyExpr::If(_) => {
                return Err(CompileError::new(
                    ErrorKind::RowRoot { found: "a conditional" },
                    comp.elt.range().start(),
                ));
            }
            PyExpr::ListComp(_) => {
                return Err(CompileError::new(
                    ErrorKind::RowRoot { found: "a nested list" },
                    comp.elt.range().start(),
                ));
            }
            other => (Node::Text(row_scope.expr(other)?), None),
        };

        // The key is computed from the plain item, before any row exists.
        let key = match key {
            None => None,
            Some(keyword) => {
                let key = self.with_local(&var, LocalKind::Value).expr(&keyword.value)?;
                if key.is_dynamic() {
                    return Err(CompileError::new(
                        ErrorKind::KeyReadsState,
                        keyword.range().start(),
                    ));
                }
                Some(key)
            }
        };

        Ok(Node::Each { source, var, key, row: Box::new(row) })
    }

    /// Validate a comprehension's single `for` clause.
    ///
    /// Returns the loop variable, the source, and the `if` filters analysed
    /// with the loop variable bound to a plain value.
    fn generator(
        &self,
        comp: &ast::ExprListComp,
    ) -> Result<(String, Expr, Vec<Expr>), CompileError> {
        let offset = comp.range().start();
        let [generator] = comp.generators.as_slice() else {
            return Err(CompileError::new(
                ErrorKind::ComprehensionShape { found: "more than one `for` clause" },
                offset,
            ));
        };
        if generator.is_async {
            return Err(CompileError::new(
                ErrorKind::ComprehensionShape { found: "`async for`" },
                offset,
            ));
        }
        let PyExpr::Name(target) = &generator.target else {
            return Err(CompileError::new(
                ErrorKind::ComprehensionShape {
                    found: "unpacking the loop variable (use a single name)",
                },
                generator.target.range().start(),
            ));
        };

        let var = target.id.to_string();
        let source = self.expr(&generator.iter)?;
        let filter_scope = self.with_local(&var, LocalKind::Value);
        let conditions = generator
            .ifs
            .iter()
            .map(|condition| Ok(filter_scope.truthy(filter_scope.expr(condition)?)))
            .collect::<Result<_, CompileError>>()?;
        Ok((var, source, conditions))
    }

    /// Analyse `div(...)`, `button(...)` and friends.
    ///
    /// Returns the node and, separately, any `key=` keyword: only a list's
    /// row may carry one, and the caller decides whether that is the case.
    fn element<'a>(
        &self,
        call: &'a ast::ExprCall,
    ) -> Result<(Node, Option<&'a ast::Keyword>), CompileError> {
        let offset = call.range().start();
        let PyExpr::Name(callee) = call.func.as_ref() else {
            return Err(self.call_error(call));
        };

        let tag = callee.id.to_string();
        if OTHER_PYTHON_BUILTINS.contains(&tag.as_str()) {
            return Err(self.call_error(call));
        }
        if !ELEMENTS.contains(&tag.as_str()) {
            return Err(CompileError::new(
                ErrorKind::UnknownElement { tag, supported: ELEMENTS.join(", ") },
                offset,
            ));
        }

        let mut class_name = None;
        let mut attrs = Vec::new();
        let mut handlers = Vec::new();
        let mut children = Vec::new();
        let mut key = None;

        // Positional arguments are children: `button("Click me")`.
        for arg in &call.arguments.args {
            children.push(self.node(arg)?);
        }

        for keyword in &call.arguments.keywords {
            let Some(name) = keyword.arg.as_ref().map(|id| id.as_str()) else {
                return Err(CompileError::new(
                    ErrorKind::UnsupportedExpr { found: "**kwargs" },
                    keyword.range().start(),
                ));
            };

            match name {
                "key" => key = Some(keyword),
                "className" | "class_name" => {
                    // Classes are static in V1, so they are written once at
                    // construction and never become an effect.
                    class_name = Some(match self.expr(&keyword.value)? {
                        Expr::Str(text) => text,
                        _ => {
                            return Err(CompileError::new(
                                ErrorKind::UnsupportedExpr { found: "dynamic className" },
                                keyword.range().start(),
                            ));
                        }
                    });
                }
                "children" => match &keyword.value {
                    PyExpr::List(list) => {
                        for child in &list.elts {
                            children.push(self.node(child)?);
                        }
                    }
                    comp @ PyExpr::ListComp(_) => children.push(self.node(comp)?),
                    _ => {
                        return Err(CompileError::new(
                            ErrorKind::UnsupportedExpr { found: "non-list children" },
                            keyword.range().start(),
                        ));
                    }
                },
                handler if handler.starts_with("on_") => {
                    handlers.push(self.handler(handler, &keyword.value)?);
                }
                attr if PASSTHROUGH_ATTRS.contains(&attr) => {
                    if let Expr::Str(text) = self.expr(&keyword.value)? {
                        // `for_` exists because `for` is a Python keyword.
                        let rendered = attr.trim_end_matches('_').replace('_', "-");
                        attrs.push((rendered, text));
                    }
                }
                _ => {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedExpr { found: "unknown attribute" },
                        keyword.range().start(),
                    ));
                }
            }
        }

        Ok((Node::Element { tag, class_name, attrs, handlers, children }, key))
    }

    /// Analyse `on_click=lambda: set_count(count + 1)`.
    fn handler(&self, name: &str, value: &PyExpr) -> Result<Handler, CompileError> {
        let offset = value.range().start();
        let event = name.trim_start_matches("on_").to_string();
        let unsupported =
            || CompileError::new(ErrorKind::UnsupportedHandler { event: event.clone() }, offset);

        let PyExpr::Lambda(lambda) = value else {
            return Err(unsupported());
        };
        let PyExpr::Call(call) = lambda.body.as_ref() else {
            return Err(unsupported());
        };
        // `lambda: todos.append(x)` is the classic bug; explain it.
        if let Some(err) = self.mutation_error(call) {
            return Err(err);
        }
        let PyExpr::Name(callee) = call.func.as_ref() else {
            return Err(unsupported());
        };
        if call.arguments.args.len() != 1 {
            return Err(unsupported());
        }

        let setter = callee.id.to_string();
        if !self.signals.iter().any(|signal| signal.setter == setter) {
            return Err(CompileError::new(ErrorKind::UnknownSetter { setter }, offset));
        }

        Ok(Handler { event, setter, arg: self.expr(&call.arguments.args[0])? })
    }

    // --- Values ---------------------------------------------------------

    /// Analyse a value expression, resolving names to signal reads.
    fn expr(&self, expr: &PyExpr) -> Result<Expr, CompileError> {
        let offset = expr.range().start();
        match expr {
            PyExpr::StringLiteral(lit) => Ok(Expr::Str(lit.value.to_str().to_string())),
            PyExpr::NumberLiteral(lit) => number(&lit.value, false, offset),
            PyExpr::BooleanLiteral(lit) => Ok(Expr::Bool(lit.value)),
            PyExpr::NoneLiteral(_) => Ok(Expr::None),

            // `-1`. Only literals: general arithmetic is a later milestone.
            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::USub) => {
                match unary.operand.as_ref() {
                    PyExpr::NumberLiteral(lit) => number(&lit.value, true, offset),
                    _ => Err(CompileError::new(
                        ErrorKind::UnsupportedExpr { found: "negation of a non-literal" },
                        offset,
                    )),
                }
            }

            PyExpr::Name(name) => {
                let id = name.id.to_string();
                match self.local(&id) {
                    // A row's item is reactive; a plain loop value is not.
                    Some(LocalKind::Row) => Ok(Expr::SignalRead(id)),
                    Some(LocalKind::Value) => Ok(Expr::VarRead(id)),
                    None if self.signals.iter().any(|signal| signal.name == id) => {
                        // A read inside a dynamic position is what creates
                        // the subscription — this is the whole dependency graph.
                        Ok(Expr::SignalRead(id))
                    }
                    None if self.signals.iter().any(|signal| signal.setter == id) => {
                        Ok(Expr::VarRead(id))
                    }
                    None => Err(CompileError::new(ErrorKind::UnknownName { name: id }, offset)),
                }
            }

            // `"Hello " + name`, `count + 1`, `todos + [new]`.
            PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::Add) => {
                let mut parts = Vec::new();
                self.flatten_add(binop, &mut parts)?;
                self.addition(parts, offset)
            }

            PyExpr::FString(fstring) => {
                let mut parts = Vec::new();
                for element in fstring.value.elements() {
                    match element {
                        ast::InterpolatedStringElement::Literal(literal) => {
                            parts.push(Expr::Str(literal.value.to_string()));
                        }
                        ast::InterpolatedStringElement::Interpolation(interpolation) => {
                            parts.push(self.expr(&interpolation.expression)?);
                        }
                    }
                }
                // Guarantees the result is a string even for `f"{count}"`.
                if !parts.iter().any(|part| matches!(part, Expr::Str(_))) {
                    parts.insert(0, Expr::Str(String::new()));
                }
                Ok(Expr::Concat(parts))
            }

            // `count > 0`, `a == b`, `x in items`, and chains like `0 < x < 10`.
            PyExpr::Compare(compare) => {
                let mut pairs = Vec::new();
                // ruff stores every operand in one slice; `operands[0]` is the left side.
                let mut left = self.expr(&compare.operands[0])?;
                for (op, right) in compare.ops.iter().zip(compare.comparators()) {
                    let right = self.expr(right)?;
                    pairs.push(self.comparison(left, *op, right.clone()));
                    left = right;
                }
                // Python's `a < b < c` means `a < b and b < c`.
                Ok(if pairs.len() == 1 {
                    pairs.pop().expect("one comparison")
                } else {
                    self.logical(LogicalOp::And, pairs)
                })
            }

            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::Not) => {
                let operand = self.expr(&unary.operand)?;
                Ok(Expr::Not(Box::new(self.truthy(operand))))
            }

            PyExpr::BoolOp(boolop) => {
                let operands = boolop
                    .values
                    .iter()
                    .map(|value| self.expr(value))
                    .collect::<Result<_, _>>()?;
                let op = match boolop.op {
                    ast::BoolOp::And => LogicalOp::And,
                    ast::BoolOp::Or => LogicalOp::Or,
                };
                Ok(self.logical(op, operands))
            }

            PyExpr::If(cond) => {
                let test = self.expr(&cond.test)?;
                Ok(Expr::Cond {
                    test: Box::new(self.truthy(test)),
                    then: Box::new(self.expr(&cond.body)?),
                    otherwise: Box::new(self.expr(&cond.orelse)?),
                })
            }

            PyExpr::List(list) => Ok(Expr::List(
                list.elts.iter().map(|elt| self.expr(elt)).collect::<Result<_, _>>()?,
            )),

            PyExpr::Dict(dict) => {
                let mut entries = Vec::new();
                for item in &dict.items {
                    let value = self.expr(&item.value)?;
                    match &item.key {
                        None => entries.push(DictEntry::Spread(value)),
                        Some(PyExpr::StringLiteral(key)) => {
                            entries.push(DictEntry::Pair(key.value.to_str().to_string(), value));
                        }
                        Some(other) => {
                            return Err(CompileError::new(
                                ErrorKind::UnsupportedExpr { found: "a non-string dict key" },
                                other.range().start(),
                            ));
                        }
                    }
                }
                Ok(Expr::Dict(entries))
            }

            PyExpr::Subscript(subscript) => Ok(Expr::Index {
                base: Box::new(self.expr(&subscript.value)?),
                index: index(&subscript.slice)?,
            }),

            PyExpr::ListComp(comp) => {
                let (var, source, conditions) = self.generator(comp)?;
                let elt = self.with_local(&var, LocalKind::Value).expr(&comp.elt)?;
                Ok(Expr::Comprehension {
                    elt: Box::new(elt),
                    var,
                    source: Box::new(self.iterable(source)),
                    conditions,
                })
            }

            PyExpr::Call(call) => {
                if let Some(err) = self.mutation_error(call) {
                    return Err(err);
                }
                let Some(func) = builtin_name(call) else {
                    return Err(self.call_error(call));
                };
                if call.arguments.args.len() != 1 || !call.arguments.keywords.is_empty() {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedCall { name: format!("{} with these arguments", func.name()) },
                        offset,
                    ));
                }
                let arg = self.expr(&call.arguments.args[0])?;
                Ok(Expr::Builtin { func, arg: Box::new(arg) })
            }

            other => Err(CompileError::new(
                ErrorKind::UnsupportedExpr { found: expr_label(other) },
                offset,
            )),
        }
    }

    /// Flatten nested `+` so `a + b + c` yields one list of parts, not a tree.
    fn flatten_add(
        &self,
        binop: &ast::ExprBinOp,
        parts: &mut Vec<Expr>,
    ) -> Result<(), CompileError> {
        for side in [binop.left.as_ref(), binop.right.as_ref()] {
            match side {
                PyExpr::BinOp(nested) if matches!(nested.op, ast::Operator::Add) => {
                    self.flatten_add(nested, parts)?;
                }
                other => parts.push(self.expr(other)?),
            }
        }
        Ok(())
    }

    /// Decide what `+` means from the operands' kinds, as Python would.
    fn addition(&self, parts: Vec<Expr>, offset: TextSize) -> Result<Expr, CompileError> {
        let kinds: Vec<Kind> = parts.iter().map(|part| self.kind(part)).collect();
        if kinds.contains(&Kind::List) {
            // `todos + [new]`. Python rejects `[1] + "a"`, and so do we.
            if kinds.iter().any(|kind| matches!(kind, Kind::Scalar | Kind::Dict)) {
                return Err(CompileError::new(ErrorKind::MixedConcat, offset));
            }
            return Ok(Expr::ListConcat(parts));
        }
        Ok(Expr::Concat(parts))
    }

    /// Build one comparison, choosing value equality where Python uses it.
    fn comparison(&self, left: Expr, op: ast::CmpOp, right: Expr) -> Expr {
        let op = match op {
            ast::CmpOp::In | ast::CmpOp::NotIn => {
                return Expr::Contains {
                    item: Box::new(left),
                    container: Box::new(right),
                    negated: matches!(op, ast::CmpOp::NotIn),
                };
            }
            ast::CmpOp::Eq | ast::CmpOp::NotEq => {
                let negated = matches!(op, ast::CmpOp::NotEq);
                // Strict equality is exact when either side is a scalar
                // literal or both are known scalars. Otherwise compare by
                // value, as Python does for lists and dicts.
                let strict = is_scalar_literal(&left)
                    || is_scalar_literal(&right)
                    || (self.kind(&left) == Kind::Scalar && self.kind(&right) == Kind::Scalar);
                match (strict, negated) {
                    (true, false) => CompareOp::Eq,
                    (true, true) => CompareOp::NotEq,
                    (false, false) => CompareOp::DeepEq,
                    (false, true) => CompareOp::DeepNotEq,
                }
            }
            ast::CmpOp::Lt => CompareOp::Lt,
            ast::CmpOp::LtE => CompareOp::LtE,
            ast::CmpOp::Gt => CompareOp::Gt,
            ast::CmpOp::GtE => CompareOp::GtE,
            ast::CmpOp::Is => CompareOp::Is,
            ast::CmpOp::IsNot => CompareOp::IsNot,
        };
        Expr::Compare { left: Box::new(left), op, right: Box::new(right) }
    }

    /// Build `and` / `or`, using JavaScript's operators only where they agree
    /// with Python's truthiness.
    fn logical(&self, op: LogicalOp, operands: Vec<Expr>) -> Expr {
        let native = operands.iter().all(|operand| self.kind(operand) == Kind::Scalar);
        Expr::Logical { op, operands, native }
    }

    /// Wrap `expr` so it is tested with Python's truthiness, unless it is a
    /// scalar, where JavaScript already agrees.
    fn truthy(&self, expr: Expr) -> Expr {
        if self.kind(&expr) == Kind::Scalar {
            expr
        } else {
            Expr::Truthy(Box::new(expr))
        }
    }

    /// Ensure a comprehension source is a list, converting strings and dicts
    /// the way Python iterates them.
    fn iterable(&self, source: Expr) -> Expr {
        if self.kind(&source) == Kind::List {
            source
        } else {
            Expr::Builtin { func: Builtin::List, arg: Box::new(source) }
        }
    }

    /// Infer the kind of an analysed expression.
    fn kind(&self, expr: &Expr) -> Kind {
        match expr {
            Expr::Str(_)
            | Expr::Num(_)
            | Expr::Bool(_)
            | Expr::None
            | Expr::Concat(_)
            | Expr::Compare { .. }
            | Expr::Not(_)
            | Expr::Truthy(_)
            | Expr::Contains { .. }
            | Expr::Builtin { func: Builtin::Len, .. } => Kind::Scalar,
            Expr::List(_)
            | Expr::ListConcat(_)
            | Expr::Comprehension { .. }
            | Expr::Builtin { func: Builtin::List | Builtin::Reversed | Builtin::Sorted, .. } => {
                Kind::List
            }
            Expr::Dict(_) => Kind::Dict,
            Expr::SignalRead(name) => {
                if self.local(name).is_some() {
                    return Kind::Unknown;
                }
                match self.signals.iter().find(|signal| &signal.name == name) {
                    // `None` initially says nothing about later values.
                    Some(signal) if signal.initial == Expr::None => Kind::Unknown,
                    Some(signal) => self.kind(&signal.initial),
                    None => Kind::Unknown,
                }
            }
            Expr::Logical { native: true, .. } => Kind::Scalar,
            Expr::Cond { then, otherwise, .. } => {
                let (then, otherwise) = (self.kind(then), self.kind(otherwise));
                if then == otherwise { then } else { Kind::Unknown }
            }
            Expr::VarRead(_) | Expr::Index { .. } | Expr::Logical { .. } => Kind::Unknown,
        }
    }

    // --- Diagnostics ----------------------------------------------------

    /// If `call` mutates a value in place, explain the immutable alternative.
    fn mutation_error(&self, call: &ast::ExprCall) -> Option<CompileError> {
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
        let setter = self
            .signals
            .iter()
            .find(|signal| signal.name == target)
            .map(|signal| signal.setter.clone())
            .unwrap_or_else(|| format!("set_{target}"));
        let hint = match method {
            "append" => format!("`{setter}({target} + [item])`"),
            "extend" => format!("`{setter}({target} + more)`"),
            "remove" | "pop" | "discard" => {
                format!("`{setter}([x for x in {target} if x != item])`")
            }
            "sort" => format!("`{setter}(sorted({target}))`"),
            "reverse" => format!("`{setter}(list(reversed({target})))`"),
            "update" => format!("`{setter}({{**{target}, \"key\": value}})`"),
            "clear" => format!("`{setter}([])`"),
            _ => format!("build the new value, then call `{setter}(...)`"),
        };
        Some(CompileError::new(
            ErrorKind::Mutation { target, method: method.to_string(), hint },
            call.range().start(),
        ))
    }

    /// The error for a call that is neither an element nor a builtin.
    fn call_error(&self, call: &ast::ExprCall) -> CompileError {
        let offset = call.range().start();
        match call.func.as_ref() {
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

/// The builtin a call refers to, if it is one we support.
fn builtin_name(call: &ast::ExprCall) -> Option<Builtin> {
    let PyExpr::Name(name) = call.func.as_ref() else {
        return None;
    };
    if !BUILTINS.contains(&name.id.as_str()) {
        return None;
    }
    Some(match name.id.as_str() {
        "len" => Builtin::Len,
        "list" => Builtin::List,
        "reversed" => Builtin::Reversed,
        _ => Builtin::Sorted,
    })
}

/// Convert a numeric literal, optionally negated.
fn number(value: &ast::Number, negate: bool, offset: TextSize) -> Result<Expr, CompileError> {
    let text = match value {
        ast::Number::Int(int) => int.to_string(),
        ast::Number::Float(float) => float.to_string(),
        ast::Number::Complex { .. } => {
            return Err(CompileError::new(
                ErrorKind::UnsupportedExpr { found: "complex number" },
                offset,
            ));
        }
    };
    Ok(Expr::Num(if negate { format!("-{text}") } else { text }))
}

/// Convert a subscript index. Literals only, so mistakes surface at compile time.
fn index(slice: &PyExpr) -> Result<Index, CompileError> {
    let offset = slice.range().start();
    let position = |value: &ast::Number, negate: bool| match value {
        ast::Number::Int(int) => int
            .as_i64()
            .map(|n| Index::Position(if negate { -n } else { n }))
            .ok_or_else(|| {
                CompileError::new(ErrorKind::UnsupportedIndex { found: "an oversized integer" }, offset)
            }),
        _ => Err(CompileError::new(
            ErrorKind::UnsupportedIndex { found: "a non-integer number" },
            offset,
        )),
    };
    match slice {
        PyExpr::StringLiteral(key) => Ok(Index::Key(key.value.to_str().to_string())),
        PyExpr::NumberLiteral(lit) => position(&lit.value, false),
        PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::USub) => {
            match unary.operand.as_ref() {
                PyExpr::NumberLiteral(lit) => position(&lit.value, true),
                _ => Err(CompileError::new(ErrorKind::UnsupportedIndex { found: "an expression" }, offset)),
            }
        }
        PyExpr::Slice(_) => {
            Err(CompileError::new(ErrorKind::UnsupportedIndex { found: "a slice" }, offset))
        }
        _ => Err(CompileError::new(ErrorKind::UnsupportedIndex { found: "an expression" }, offset)),
    }
}

/// Whether an expression is a literal string, number, boolean or `None`.
fn is_scalar_literal(expr: &Expr) -> bool {
    matches!(expr, Expr::Str(_) | Expr::Num(_) | Expr::Bool(_) | Expr::None)
}

/// Whether a branch is a plain value that renders as text.
///
/// Excludes element calls, nested conditionals, lists and `None` — a `None`
/// branch means "render nothing", which a text node cannot express.
fn is_text_value(expr: &PyExpr) -> bool {
    !matches!(
        expr,
        PyExpr::Call(_) | PyExpr::If(_) | PyExpr::NoneLiteral(_) | PyExpr::ListComp(_)
    )
}

fn stmt_label(stmt: &Stmt) -> &'static str {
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

fn expr_label(expr: &PyExpr) -> &'static str {
    match expr {
        PyExpr::Call(_) => "a function call",
        PyExpr::Attribute(_) => "an attribute access (use `item[\"field\"]` for dicts)",
        PyExpr::Lambda(_) => "a lambda",
        PyExpr::Set(_) | PyExpr::SetComp(_) => "a set",
        PyExpr::DictComp(_) => "a dict comprehension",
        PyExpr::Generator(_) => "a generator expression (use a list comprehension)",
        PyExpr::Tuple(_) => "a tuple",
        PyExpr::BinOp(_) => "an operator other than `+`",
        _ => "this expression",
    }
}
