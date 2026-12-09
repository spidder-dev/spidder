//! Stage 2 — component analysis.
//!
//! Walks the Python AST and produces a `ComponentIR`: which values are
//! reactive, which DOM node each one feeds, and which handlers write back. The
//! compile-time dependency discovery done here is what lets the runtime skip
//! both a virtual tree and dependency arrays.

use ruff_python_ast::{self as ast, Expr as PyExpr, Stmt};
use ruff_text_size::{Ranged, TextSize};

use crate::error::{CompileError, ErrorKind};
use crate::ir::{CompareOp, ComponentIR, Expr, Handler, LogicalOp, Node, Signal};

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

/// Tracks the signals in scope while walking one component.
struct Analyser {
    signals: Vec<Signal>,
}

impl Analyser {
    fn new() -> Self {
        Self { signals: Vec::new() }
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

    /// Analyse a view expression into a `Node`.
    fn node(&self, expr: &PyExpr) -> Result<Node, CompileError> {
        match expr {
            PyExpr::Call(call) => self.element(call),
            // When both branches are plain values (`"On" if x else "Off"`),
            // keep one text node and rewrite it, rather than swapping nodes.
            PyExpr::If(cond) if is_text_value(&cond.body) && is_text_value(&cond.orelse) => {
                Ok(Node::Text(self.expr(expr)?))
            }
            // Otherwise `a if test else b` in child position swaps subtrees.
            PyExpr::If(cond) => Ok(Node::Show {
                test: self.expr(&cond.test)?,
                then: self.branch(&cond.body)?,
                otherwise: self.branch(&cond.orelse)?,
            }),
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

    /// Analyse `div(...)`, `button(...)` and friends.
    fn element(&self, call: &ast::ExprCall) -> Result<Node, CompileError> {
        let offset = call.range().start();
        let PyExpr::Name(callee) = call.func.as_ref() else {
            return Err(CompileError::new(
                ErrorKind::UnsupportedExpr { found: "call" },
                offset,
            ));
        };

        let tag = callee.id.to_string();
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
                "children" => {
                    let PyExpr::List(list) = &keyword.value else {
                        return Err(CompileError::new(
                            ErrorKind::UnsupportedExpr { found: "non-list children" },
                            keyword.range().start(),
                        ));
                    };
                    for child in &list.elts {
                        children.push(self.node(child)?);
                    }
                }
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

        Ok(Node::Element { tag, class_name, attrs, handlers, children })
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

    /// Analyse a value expression, resolving names to signal reads.
    fn expr(&self, expr: &PyExpr) -> Result<Expr, CompileError> {
        let offset = expr.range().start();
        match expr {
            PyExpr::StringLiteral(lit) => Ok(Expr::Str(lit.value.to_str().to_string())),
            PyExpr::NumberLiteral(lit) => Ok(Expr::Num(match &lit.value {
                ast::Number::Int(int) => int.to_string(),
                ast::Number::Float(float) => float.to_string(),
                ast::Number::Complex { .. } => {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedExpr { found: "complex number" },
                        offset,
                    ));
                }
            })),
            PyExpr::BooleanLiteral(lit) => Ok(Expr::Bool(lit.value)),
            PyExpr::NoneLiteral(_) => Ok(Expr::None),

            PyExpr::Name(name) => {
                let id = name.id.to_string();
                if self.signals.iter().any(|signal| signal.name == id) {
                    // A read inside a dynamic position is what creates the
                    // subscription — this is the whole dependency graph.
                    Ok(Expr::SignalRead(id))
                } else if self.signals.iter().any(|signal| signal.setter == id) {
                    Ok(Expr::VarRead(id))
                } else {
                    Err(CompileError::new(ErrorKind::UnknownName { name: id }, offset))
                }
            }

            // `"Hello " + name` and `count + 1`.
            PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::Add) => {
                let mut parts = Vec::new();
                self.flatten_add(binop, &mut parts)?;
                Ok(Expr::Concat(parts))
            }

            // `count > 0`, `a == b`, and chains like `0 < x < 10`.
            PyExpr::Compare(compare) => {
                let mut pairs = Vec::new();
                // ruff stores every operand in one slice; `operands[0]` is the left side.
                let mut left = self.expr(&compare.operands[0])?;
                for (op, right) in compare.ops.iter().zip(compare.comparators()) {
                    let right = self.expr(right)?;
                    pairs.push(Expr::Compare {
                        left: Box::new(left),
                        op: compare_op(*op, offset)?,
                        right: Box::new(right.clone()),
                    });
                    left = right;
                }
                // Python's `a < b < c` means `a < b and b < c`.
                Ok(if pairs.len() == 1 {
                    pairs.pop().expect("one comparison")
                } else {
                    Expr::Logical { op: LogicalOp::And, operands: pairs }
                })
            }

            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::Not) => {
                Ok(Expr::Not(Box::new(self.expr(&unary.operand)?)))
            }

            PyExpr::BoolOp(boolop) => Ok(Expr::Logical {
                op: match boolop.op {
                    ast::BoolOp::And => LogicalOp::And,
                    ast::BoolOp::Or => LogicalOp::Or,
                },
                operands: boolop
                    .values
                    .iter()
                    .map(|value| self.expr(value))
                    .collect::<Result<_, _>>()?,
            }),

            PyExpr::If(cond) => Ok(Expr::Cond {
                test: Box::new(self.expr(&cond.test)?),
                then: Box::new(self.expr(&cond.body)?),
                otherwise: Box::new(self.expr(&cond.orelse)?),
            }),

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
                Ok(Expr::Concat(parts))
            }

            other => Err(CompileError::new(
                ErrorKind::UnsupportedExpr { found: expr_label(other) },
                offset,
            )),
        }
    }

    /// Flatten nested `+` so `a + b + c` yields one concat, not a tree.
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
}

/// Whether a branch is a plain value that renders as text.
///
/// Excludes element calls, nested conditionals, and `None` — a `None` branch
/// means "render nothing", which a text node cannot express.
fn is_text_value(expr: &PyExpr) -> bool {
    !matches!(expr, PyExpr::Call(_) | PyExpr::If(_) | PyExpr::NoneLiteral(_))
}

/// Map a Python comparison operator, rejecting the ones we cannot honour.
fn compare_op(op: ast::CmpOp, offset: TextSize) -> Result<CompareOp, CompileError> {
    Ok(match op {
        ast::CmpOp::Eq => CompareOp::Eq,
        ast::CmpOp::NotEq => CompareOp::NotEq,
        ast::CmpOp::Lt => CompareOp::Lt,
        ast::CmpOp::LtE => CompareOp::LtE,
        ast::CmpOp::Gt => CompareOp::Gt,
        ast::CmpOp::GtE => CompareOp::GtE,
        ast::CmpOp::Is => CompareOp::Is,
        ast::CmpOp::IsNot => CompareOp::IsNot,
        ast::CmpOp::In | ast::CmpOp::NotIn => {
            return Err(CompileError::new(
                ErrorKind::UnsupportedExpr { found: "`in` (membership tests arrive with lists)" },
                offset,
            ));
        }
    })
}

fn stmt_label(stmt: &Stmt) -> &'static str {
    match stmt {
        Stmt::If(_) => {
            "an `if` statement. A component body runs once, so branch in the view \
             instead: `p(\"Open\") if is_open else p(\"Closed\")`"
        }
        Stmt::For(_) => "`for` (list rendering lands in V2)",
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
        PyExpr::Attribute(_) => "an attribute access",
        PyExpr::Subscript(_) => "an index",
        PyExpr::List(_) => "a list",
        PyExpr::Dict(_) => "a dict",
        PyExpr::Lambda(_) => "a lambda",
        PyExpr::BinOp(_) => "an operator other than `+`",
        _ => "this expression",
    }
}
