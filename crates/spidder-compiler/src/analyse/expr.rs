//! Expressions: Python values, operators, f-strings, comprehensions and
//! builtin calls, turned into the IR's `Expr` with Python's meaning kept.

use super::*;

/// Convert a numeric literal, optionally negated.
pub(super) fn number(value: &ast::Number, negate: bool, offset: TextSize) -> Result<Expr, CompileError> {
    let text = match value {
        ast::Number::Int(int) => int.to_string(),
        // Spelled with its `.0`, which JavaScript reads as the same number,
        // so the analyser knows a float when it shows one: `2.0`, not `2`.
        // `{:?}` keeps the `.0` (`2.0`) and an exponent short (`1e300`); a
        // literal too big for a float is `inf` in Python.
        ast::Number::Float(float) if float.is_infinite() => "Infinity".to_string(),
        ast::Number::Float(float) => format!("{float:?}"),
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
pub(super) fn index(slice: &PyExpr) -> Result<Index, CompileError> {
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

impl Analyser<'_> {
    /// What a value indexed by a literal int is: as `kind` knows it, or, for
    /// a helper's local, as every assignment to it makes it (`xs = []`).
    fn index_kind(&self, base: &Expr) -> Kind {
        if let Expr::VarRead(name) = base
            && self.local(name).is_some()
        {
            // Not that local when a comprehension's or lambda's name hides it.
            if !self.sole_local(name) {
                return Kind::Unknown;
            }
            return self.kinds_here.iter().find(|(local, _)| local == name).map_or(Kind::Unknown, |(_, kind)| *kind);
        }
        self.kind(base)
    }
}

/// Whether an expression is a literal string, number, boolean or `None`.
pub(super) fn is_scalar_literal(expr: &Expr) -> bool {
    matches!(expr, Expr::Str(_) | Expr::Num(_) | Expr::Bool(_) | Expr::None)
}

impl Analyser<'_> {
    /// Whether a call's name is the file's own: a local, a prop, or a
    /// function or constant the file defines or imports.
    pub(super) fn shadowed(&self, call: &ast::ExprCall) -> bool {
        let PyExpr::Name(name) = call.func.as_ref() else { return false };
        let id = name.id.as_str();
        self.local(id).is_some()
            || self.current.is_some_and(|current| current.param(id).is_some())
            || self.definition(id).is_some()
    }
}

/// The arithmetic operator a Python operator is, other than `+`.
pub(super) fn arith_op(op: ast::Operator) -> Option<ArithOp> {
    Some(match op {
        ast::Operator::Sub => ArithOp::Sub,
        ast::Operator::Mult => ArithOp::Mul,
        ast::Operator::Div => ArithOp::Div,
        ast::Operator::FloorDiv => ArithOp::FloorDiv,
        ast::Operator::Mod => ArithOp::Mod,
        ast::Operator::Pow => ArithOp::Pow,
        _ => return None,
    })
}

/// Add text written out to an f-string's parts, as one piece with the text
/// before it. `"flex gr" f"id {x}"` holds the class `grid`: Tailwind finds
/// it in the compiled app only if it is whole there.
fn push_text(parts: &mut Vec<Expr>, text: &str) {
    match parts.last_mut() {
        Some(Expr::Str(before)) => before.push_str(text),
        _ if text.is_empty() => {}
        _ => parts.push(Expr::Str(text.to_string())),
    }
}

/// What `{n = }` in an f-string shows before the value: the code as it is
/// written, `n = `, without its comments.
fn self_documenting(debug: &ast::DebugText) -> String {
    let code = debug.as_str();
    let mut text = String::new();
    let mut from = 0;
    // A `#` is most likely in a string, `{tags["#1"]=}`: only the lexer tells.
    if code.contains('#') {
        let mode = ruff_python_parser::Mode::ParenthesizedExpression;
        for token in ruff_python_parser::parse_unchecked(code, mode.into()).tokens() {
            if token.kind() == ast::token::TokenKind::Comment {
                text.push_str(&code[from..token.range().start().to_usize()]);
                from = token.range().end().to_usize();
            }
        }
    }
    text.push_str(&code[from..]);
    text
}

/// Whether an f-string format spec is one the runtime understands:
/// `[[fill]align][sign][0][width][,][.precision][type]`, with type one of
/// `d f e % s` or none.
pub(super) fn valid_format_spec(spec: &str) -> bool {
    let chars: Vec<char> = spec.chars().collect();
    let mut i = 0;
    let align = |c: char| matches!(c, '<' | '>' | '^' | '=');
    if chars.len() >= 2 && align(chars[1]) {
        i = 2;
    } else if !chars.is_empty() && align(chars[0]) {
        i = 1;
    }
    if i < chars.len() && matches!(chars[i], '+' | '-' | ' ') {
        i += 1;
    }
    while i < chars.len() && chars[i].is_ascii_digit() {
        i += 1;
    }
    if i < chars.len() && chars[i] == ',' {
        i += 1;
    }
    if i < chars.len() && chars[i] == '.' {
        i += 1;
        let start = i;
        while i < chars.len() && chars[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            return false;
        }
    }
    if i < chars.len() && matches!(chars[i], 'd' | 'f' | 'e' | '%' | 's') {
        i += 1;
    }
    i == chars.len()
}

impl<'a> Analyser<'a> {
    /// Analyse a value expression, resolving names to signal reads.
    pub(super) fn expr(&self, expr: &PyExpr) -> Result<Expr, CompileError> {
        let offset = expr.range().start();
        // `spidder.testing`, and in a test what is found on the page.
        if let Some(found) = self.testing_expr(expr) {
            return found;
        }
        match expr {
            PyExpr::StringLiteral(lit) => Ok(Expr::Str(lit.value.to_str().to_string())),
            PyExpr::NumberLiteral(lit) => number(&lit.value, false, offset),
            PyExpr::BooleanLiteral(lit) => Ok(Expr::Bool(lit.value)),
            PyExpr::NoneLiteral(_) => Ok(Expr::None),

            // `-1` is a literal; `-x` negates at run time.
            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::USub) => {
                match unary.operand.as_ref() {
                    PyExpr::NumberLiteral(lit) => number(&lit.value, true, offset),
                    other => Ok(Expr::Neg(Box::new(self.expr(other)?))),
                }
            }
            // `+x` is `x` for a number; `pos` checks it is one.
            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::UAdd) => Ok(Expr::Call {
                function: "pyPos".into(),
                args: vec![self.expr(&unary.operand)?],
            }),

            // `a - b`, `a * b`, `a / b`, `a // b`, `a % b`, `a ** b`.
            PyExpr::BinOp(binop) if arith_op(binop.op).is_some() => Ok(Expr::Arith {
                op: arith_op(binop.op).expect("checked"),
                left: Box::new(self.expr(&binop.left)?),
                right: Box::new(self.expr(&binop.right)?),
            }),

            PyExpr::Name(name) => {
                let id = name.id.to_string();
                match self.local(&id) {
                    // A row's item is reactive; a plain loop value is not.
                    Some(LocalKind::Row) => Ok(Expr::SignalRead(id)),
                    Some(LocalKind::Value | LocalKind::Recorder | LocalKind::Function) => Ok(Expr::VarRead(id)),
                    Some(LocalKind::RowPart(item, position)) => Ok(Expr::Index {
                        base: Box::new(Expr::SignalRead(item)),
                        index: Index::Part(position as i64),
                    }),
                    None if self.current.and_then(|current| current.param(&id)).is_some() => {
                        let prop = self.prop(&id).expect("not shadowed");
                        match prop.role {
                            PropRole::Value => Ok(Expr::PropRead(id)),
                            PropRole::Callback => {
                                Err(CompileError::new(ErrorKind::CallbackAsValue { name: id }, offset))
                            }
                            PropRole::Children => {
                                Err(CompileError::new(ErrorKind::ChildrenAsValue { name: id }, offset))
                            }
                            PropRole::Builder => {
                                Err(CompileError::new(ErrorKind::BuilderAsValue { name: id }, offset))
                            }
                        }
                    }
                    // A value the body set more than once: its latest.
                    None if self.version_of(&id).is_some() => Ok(Expr::SignalRead(self.version_of(&id).expect("checked"))),
                    // A function the component defines, given as a value.
                    None if self.own_fn(&id).is_some() => {
                        if self.own_fn(&id).expect("checked").changes {
                            return Err(CompileError::new(ErrorKind::OwnChangesState { name: id }, offset));
                        }
                        Ok(Expr::VarRead(id))
                    }
                    None if self.signals.iter().any(|signal| signal.name == id) => {
                        // A read inside a dynamic position is what creates
                        // the subscription — this is the whole dependency graph.
                        Ok(Expr::SignalRead(id))
                    }
                    None if self.signals.iter().any(|signal| signal.setter == id) => {
                        Ok(Expr::VarRead(id))
                    }
                    None if self.is_function(&id) => {
                        Err(CompileError::new(ErrorKind::CallbackAsValue { name: id }, offset))
                    }
                    // A constant from the top of this file, or imported.
                    None if self.definition(&id).is_some() => {
                        let definition = self.definition(&id).expect("checked");
                        if let Some(class) = &definition.class {
                            return match class.form {
                                // A plain dataclass has no class hooks of its own: read
                                // as a value, it keeps the runtime's (`str()` of it).
                                classes::Form::Record if class.plain_record() => {
                                    Ok(Expr::Call { function: "pyClassValue".into(), args: vec![Expr::VarRead(id)] })
                                }
                                classes::Form::Plain | classes::Form::Record | classes::Form::Enum => Ok(Expr::VarRead(id)),
                                classes::Form::TypedDict => Err(CompileError::new(
                                    ErrorKind::ClassUse { problem: format!("`{id}` is a TypedDict, which is a dict when it runs: call it, `{id}(...)`, to make one") },
                                    offset,
                                )),
                                classes::Form::Error => Err(CompileError::new(
                                    ErrorKind::ClassUse { problem: format!("`{id}` is an error: raise it, `raise {id}(\"...\")`, or catch it, `except {id}:`") },
                                    offset,
                                )),
                            };
                        }
                        match definition.defines {
                            Defines::Constant(..) => Ok(Expr::VarRead(id)),
                            // Seen here only outside a component.
                            Defines::SharedValue(_) | Defines::SharedSetter => {
                                Err(CompileError::new(ErrorKind::SharedOutsideComponent { name: id }, offset))
                            }
                            _ => Err(CompileError::new(ErrorKind::HelperAsValue { name: id }, offset)),
                        }
                    }
                    // `pi`, after `from math import pi`.
                    None if self.constants.iter().any(|(local, _)| *local == id) => {
                        let (_, index) = self.constants.iter().find(|(local, _)| *local == id).expect("checked");
                        constant_expr(&LIBRARY_CONSTANTS[*index], &id, offset)
                    }
                    // `sqrt` given as a value, after `from math import sqrt`.
                    None if self.library.iter().any(|(local, _)| *local == id) => {
                        let (_, index) = self.library.iter().find(|(local, _)| *local == id).expect("checked");
                        Err(library_function_as_value(&id, &LIBRARY[*index], offset))
                    }
                    // Set by a block above, but not on every path.
                    None if self.partial.iter().any(|(name, _)| *name == id) => {
                        Err(CompileError::new(ErrorKind::SetOnSomePaths { name: id }, offset))
                    }
                    None if self.import_error(expr).is_some() => Err(self.import_error(expr).expect("checked")),
                    None => {
                        let suggestion = crate::error::closest(&id, self.names_in_scope());
                        Err(CompileError::new(ErrorKind::UnknownName { name: id, place: self.place() }, offset).suggest(suggestion))
                    }
                }
            }

            // `"Hello " + name`, `count + 1`, `todos + [new]`.
            PyExpr::BinOp(binop) if matches!(binop.op, ast::Operator::Add) => {
                let mut parts = Vec::new();
                self.flatten_add(binop, &mut parts)?;
                self.addition(parts, offset)
            }

            // `f"{n} items"`, and strings beside each other, which Python joins
            // into one: `"grid " f"gap-{n}"`.
            PyExpr::FString(fstring) => {
                let mut parts = Vec::new();
                for part in fstring.value.iter() {
                    match part {
                        ast::FStringPartRef::Literal(literal) => push_text(&mut parts, &literal.value),
                        ast::FStringPartRef::FString(fstring) => {
                            for element in fstring.elements.iter() {
                                match element {
                                    ast::InterpolatedStringElement::Literal(literal) => {
                                        push_text(&mut parts, &literal.value);
                                    }
                                    ast::InterpolatedStringElement::Interpolation(interpolation) => {
                                        // `{n=}` shows its own code too: `n=2`.
                                        if let Some(debug) = &interpolation.debug_text {
                                            push_text(&mut parts, &self_documenting(debug));
                                        }
                                        parts.push(self.interpolation(interpolation)?);
                                    }
                                }
                            }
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
                Ok(Expr::Cond {
                    test: Box::new(self.condition(&cond.test)?),
                    then: Box::new(self.expr(&cond.body)?),
                    otherwise: Box::new(self.expr(&cond.orelse)?),
                })
            }

            // `[a, b]`, and `[*a, b]`, which spreads `a`'s items.
            PyExpr::List(list) => self.items(&list.elts),

            // `{"a", "b"}`: a set. (`{}` is a dict, as in Python.)
            PyExpr::Set(set) => Ok(Expr::Call { function: "set".into(), args: vec![self.items(&set.elts)?] }),

            // `{tag for tag in tags}`: a set, made like a list comprehension.
            PyExpr::SetComp(comp) => {
                let as_list = PyExpr::ListComp(ast::ExprListComp {
                    node_index: comp.node_index.clone(),
                    range: comp.range,
                    elt: comp.elt.clone(),
                    generators: comp.generators.clone(),
                });
                Ok(Expr::Call { function: "set".into(), args: vec![self.expr(&as_list)?] })
            }

            // `a | b`, `a & b`, `a ^ b`: sets, dicts (`|` only), or integers' bits.
            PyExpr::BinOp(binop)
                if matches!(binop.op, ast::Operator::BitOr | ast::Operator::BitAnd | ast::Operator::BitXor) =>
            {
                let function = match binop.op {
                    ast::Operator::BitOr => "pyBitOr",
                    ast::Operator::BitAnd => "pyBitAnd",
                    _ => "pyBitXor",
                };
                Ok(Expr::Call { function: function.into(), args: vec![self.expr(&binop.left)?, self.expr(&binop.right)?] })
            }

            // `(x, y)`, `(item,)`, `()`, and `return a, b`: a tuple.
            PyExpr::Tuple(tuple) => Ok(Expr::Call { function: "tuple".into(), args: vec![self.items(&tuple.elts)?] }),

            PyExpr::Dict(dict) => {
                // Str keys only: a JavaScript object literal, as it runs.
                if dict.items.iter().all(|item| matches!(item.key, None | Some(PyExpr::StringLiteral(_)))) {
                    let mut entries = Vec::new();
                    for item in &dict.items {
                        let value = self.held(&item.value)?;
                        match &item.key {
                            Some(PyExpr::StringLiteral(key)) => entries.push(DictEntry::Pair(key.value.to_str().to_string(), value)),
                            _ => entries.push(DictEntry::Spread(value)),
                        }
                    }
                    return Ok(Expr::Dict(entries));
                }
                // `{1: "a", (0, 0): "x", key: value, **rest}`: built at run time,
                // in order, from `[key, value]` pairs and `[dict]`s to spread.
                let mut parts = Vec::new();
                for item in &dict.items {
                    let value = self.held(&item.value)?;
                    parts.push(Expr::List(match &item.key {
                        None => vec![value],
                        Some(key) => vec![self.expr(key)?, value],
                    }));
                }
                Ok(Expr::Call { function: "pyDictOf".into(), args: parts })
            }

            // `items[1:3]`, `text[:20]`, `xs[::-1]`.
            PyExpr::Subscript(subscript) if matches!(subscript.slice.as_ref(), PyExpr::Slice(_)) => {
                let PyExpr::Slice(slice) = subscript.slice.as_ref() else { unreachable!("checked") };
                let part = |part: &Option<Box<PyExpr>>| -> Result<Option<Box<Expr>>, CompileError> {
                    part.as_deref().map(|part| self.expr(part).map(Box::new)).transpose()
                };
                Ok(Expr::Slice {
                    base: Box::new(self.expr(&subscript.value)?),
                    start: part(&slice.lower)?,
                    stop: part(&slice.upper)?,
                    step: part(&slice.step)?,
                })
            }
            // `Color["RED"]`, and `deck[0]` on an object with `__getitem__`.
            PyExpr::Subscript(subscript) if self.class_subscript(subscript).is_some() => {
                self.class_subscript(subscript).expect("checked")
            }
            // `item["name"]` and `items[0]` as before; `items[i]` at run time.
            PyExpr::Subscript(subscript) => {
                let base = self.expr(&subscript.value)?;
                let index = match index(&subscript.slice) {
                    // `xs[0]`: `.at(0)` on a list, tuple or str; on a dict,
                    // its key `0`; on a value of unknown kind, either.
                    Ok(Index::Position(position)) => match self.index_kind(&base) {
                        Kind::List | Kind::Tuple | Kind::Scalar => Index::Position(position),
                        Kind::Dict | Kind::Set => Index::Dynamic(Box::new(Expr::Num(position.to_string()))),
                        Kind::Unknown => {
                            return Ok(Expr::Call { function: "pyItem".into(), args: vec![base, Expr::Num(position.to_string())] });
                        }
                    },
                    Ok(index) => index,
                    Err(_) => Index::Dynamic(Box::new(self.expr(&subscript.slice)?)),
                };
                Ok(Expr::Index { base: Box::new(base), index })
            }

            PyExpr::ListComp(comp) => self.comprehension(&comp.generators, &|scope| scope.expr(&comp.elt)),
            // `sum(x for x in xs)`: the list, made at once.
            PyExpr::Generator(generator) => {
                self.comprehension(&generator.generators, &|scope| scope.expr(&generator.elt))
            }
            // `{k: v for k, v in pairs}`: a dict made from key and value pairs.
            PyExpr::DictComp(comp) => {
                let pairs = self.comprehension(&comp.generators, &|scope| {
                    let key = comp.key.as_deref().ok_or_else(|| {
                        CompileError::new(ErrorKind::UnsupportedExpr { found: "`**` in a dict comprehension" }, offset)
                    })?;
                    Ok(Expr::List(vec![scope.expr(key)?, scope.expr(&comp.value)?]))
                })?;
                Ok(Expr::Call { function: "pyDictFrom".into(), args: vec![pairs] })
            }
            // `(n := len(items)) > 3`: sets a helper's local name.
            PyExpr::Named(named) => {
                let PyExpr::Name(name) = named.target.as_ref() else {
                    unreachable!("Python's parser allows only a name before `:=`")
                };
                let name = name.id.as_str();
                let own = self.locals.iter().rposition(|(local, _)| local == name).is_some_and(|at| at < self.assignable);
                if !own {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedExpr {
                            found: "`:=` here: it sets a name only in a helper function's body",
                        },
                        offset,
                    ));
                }
                Ok(Expr::Walrus { name: name.to_string(), value: Box::new(self.expr(&named.value)?) })
            }

            // `dict.fromkeys(keys, value)`: a dict of those keys, each with `value`.
            PyExpr::Call(call)
                if matches!(call.func.as_ref(), PyExpr::Attribute(attribute)
                    if attribute.attr.as_str() == "fromkeys"
                        && matches!(attribute.value.as_ref(), PyExpr::Name(name) if name.id.as_str() == "dict"))
                    && self.local("dict").is_none()
                    && self.definition("dict").is_none() =>
            {
                if !call.arguments.keywords.is_empty() || !(1..=2).contains(&call.arguments.args.len()) {
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedExpr { found: "`dict.fromkeys()` with other than keys and a value: `dict.fromkeys(keys, 0)`" },
                        offset,
                    ));
                }
                let args = call.arguments.args.iter().map(|arg| self.expr(arg)).collect::<Result<Vec<_>, _>>()?;
                Ok(Expr::Call { function: "pyDictFromkeys".into(), args })
            }
            // `stack.push(x)`: a method of one of the app's classes.
            PyExpr::Call(call) if self.object_method(call).is_some() => {
                let how = self.object_method(call).expect("checked");
                self.object_call(expr, call, how)
            }
            // `cls(...)` in a class method.
            PyExpr::Call(call) if self.this_class_call(call).is_some() => self.this_class_call(call).expect("checked"),
            // `Stack()`, `Color("red")`, `Movie(title="Up")`.
            PyExpr::Call(call)
                if self.class_call(call).is_some_and(|class| class.form != classes::Form::Record) =>
            {
                self.class_construct(call)
            }
            // `name.upper()`, `", ".join(tags)`, `user.get("name", "-")`.
            PyExpr::Call(call) if is_method_call(call) => {
                // `stack.pop()`, `counts.setdefault(key, 0)`: a helper's own list or dict.
                if let Some(change) = self.owned_change(call) {
                    return change;
                }
                if let Some(err) = self.mutation_error(call) {
                    return Err(err);
                }
                let PyExpr::Attribute(attribute) = call.func.as_ref() else { unreachable!("checked") };
                let method = attribute.attr.as_str();
                // `date.today()`, `datetime.now(timezone.utc)`: a class method.
                if let Some((module, class)) = self.library_class(&attribute.value) {
                    let name = format!("{class}.{method}");
                    if let Some(function) = LIBRARY.iter().find(|f| f.module == module && f.name == name) {
                        return self.library_call(call, function);
                    }
                    if LIBRARY_CONSTANTS.iter().any(|c| c.module == module && c.name == name) {
                        return Err(CompileError::new(
                            ErrorKind::LibraryCall { function: name, problem: "is a value, not a function: leave out the `()`".into() },
                            offset,
                        ));
                    }
                    return Err(unsupported_library_name(module, &name, offset));
                }
                // `math.sqrt(x)`, after `import math`.
                if let Some(module) = self.module_of(&attribute.value) {
                    let found = LIBRARY.iter().find(|function| function.module == module && function.name == method);
                    return match found {
                        Some(function) => self.library_call(call, function),
                        None if LIBRARY_CONSTANTS.iter().any(|c| c.module == module && c.name == method) => {
                            Err(CompileError::new(
                                ErrorKind::LibraryCall {
                                    function: format!("{module}.{method}"),
                                    problem: "is a number, not a function: leave out the `()`".into(),
                                },
                                offset,
                            ))
                        }
                        None => Err(unsupported_library_name(&module, method, offset)),
                    };
                }
                // `urllib.parse.quote(text)`, without `import urllib.parse`.
                if let Some(module) = dotted(&attribute.value).filter(|module| is_library_module(module)) {
                    return Err(CompileError::new(
                        ErrorKind::LibraryModuleCall { module, name: method.to_string() },
                        offset,
                    ));
                }
                // `pd.read_csv(url)`, after `import pandas as pd`: not in the browser.
                if let Some(err) = self.import_error(&call.func) {
                    return Err(err);
                }
                // `day.strftime("%d %b")`, `day.replace(day=1)`: a method of a library record.
                // `.replace()` is a str's with two or three positional arguments, a date's otherwise.
                let str_replace = method == "replace" && call.arguments.keywords.is_empty() && (2..=3).contains(&call.arguments.args.len());
                if LIBRARY_METHODS.contains(&method) && !str_replace {
                    return self.library_method(attribute, call);
                }
                // `"{} of {total}".format(n, total=t)`: any arguments, by position and by name.
                if method == "format" {
                    let args = call.arguments.args.iter().map(|arg| self.expr(arg)).collect::<Result<_, _>>()?;
                    let mut named = Vec::new();
                    for keyword in &call.arguments.keywords {
                        let value = self.expr(&keyword.value)?;
                        named.push(match keyword.arg.as_ref() {
                            Some(name) => DictEntry::Pair(name.to_string(), value),
                            None => DictEntry::Spread(value),
                        });
                    }
                    return Ok(Expr::Call {
                        function: "pyStrFormat".into(),
                        args: vec![self.expr(&attribute.value)?, Expr::List(args), Expr::Dict(named)],
                    });
                }
                let Some((_, function, fewest, most)) = METHODS.iter().find(|(name, ..)| *name == method) else {
                    let supported: Vec<&str> = METHODS.iter().map(|(name, ..)| *name).collect();
                    return Err(CompileError::new(
                        ErrorKind::UnsupportedMethod { name: method.to_string(), supported: supported.join(", ") },
                        offset,
                    ));
                };
                let given = self.with_keywords(&format!(".{method}"), call)?;
                if given.len() < *fewest || given.len() > *most {
                    return Err(CompileError::new(
                        ErrorKind::CallArguments { name: format!(".{method}()"), fewest: *fewest, most: *most, given: given.len() },
                        offset,
                    ));
                }
                let mut args = vec![self.expr(&attribute.value)?];
                for arg in given {
                    args.push(arg.map_or(Ok(Expr::None), |arg| self.expr(arg))?);
                }
                Ok(Expr::Call { function: function.to_string(), args })
            }

            // `quote(text, safe="")`, imported from Python's standard library.
            PyExpr::Call(call) if self.library_of(call).is_some() => {
                let index = self.library_of(call).expect("checked");
                self.library_call(call, &LIBRARY[index])
            }

            // `dict(a=1)`, `dict(pairs)`, `dict(other, a=1)`.
            PyExpr::Call(call) if builtin_named(call, "dict") && !self.builtin_yields("dict") => self.dict_call(call),
            // `print(a, b, sep=", ")`, to the browser's console.
            PyExpr::Call(call) if builtin_named(call, "print") && !self.builtin_yields("print") => {
                self.print_call(call)
            }
            // `max(words, key=len)`, `min(xs, default=0)`.
            PyExpr::Call(call)
                if (builtin_named(call, "min") || builtin_named(call, "max")) && !call.arguments.keywords.is_empty() =>
            {
                self.extreme_by(call)
            }

            // `round(x, 2)`, `range(10)`, `int(text)` and the rest.
            PyExpr::Call(call)
                if matches!(call.func.as_ref(), PyExpr::Name(name)
                    if FUNCTIONS.iter().any(|(python, ..)| *python == name.id.as_str())
                        && !self.builtin_yields(name.id.as_str())) =>
            {
                let PyExpr::Name(name) = call.func.as_ref() else { unreachable!("checked") };
                let python = name.id.as_str();
                let (_, function, fewest, most) =
                    FUNCTIONS.iter().find(|(candidate, ..)| *candidate == python).expect("checked");
                let positions = self.with_keywords(python, call)?;
                let given = positions.len();
                if given < *fewest || given > *most {
                    return Err(CompileError::new(
                        ErrorKind::CallArguments { name: format!("{python}()"), fewest: *fewest, most: *most, given },
                        offset,
                    ));
                }
                // `str()`, `int()`, `float()`, `bool()`, `tuple()` with nothing are
                // constants. `theme()` and `theme_choice()` are read each time.
                if given == 0 && !matches!(python, "theme" | "theme_choice") {
                    return Ok(match python {
                        "str" => Expr::Str(String::new()),
                        "int" => Expr::Num("0".into()),
                        "float" => Expr::Num("0.0".into()),
                        "tuple" => Expr::Call { function: "tuple".into(), args: vec![Expr::List(Vec::new())] },
                        // A new, empty set each time: it can change.
                        "set" => Expr::Call { function: "set".into(), args: vec![Expr::List(Vec::new())] },
                        _ => Expr::Bool(false),
                    });
                }
                let args: Vec<Expr> = positions
                    .into_iter()
                    .map(|arg| arg.map_or(Ok(Expr::None), |arg| self.expr(arg)))
                    .collect::<Result<_, _>>()?;
                // `str(2.0)` and `repr(2.0)` are `"2.0"`. A float's repr is its
                // str; what turns out not to be a number has its own repr.
                if matches!(python, "str" | "repr") && args.len() == 1 && self.floaty(&args[0]) {
                    let value = args.into_iter().next().expect("one");
                    if python == "str" {
                        return Ok(self.shown(value));
                    }
                    return Ok(Expr::Format { value: Box::new(value), spec: String::new(), repr: true, float: true });
                }
                // `set_theme("blue")`: said now, not when the button is pressed.
                if python == "set_theme"
                    && let Some(PyExpr::StringLiteral(choice)) = call.arguments.args.first()
                    && !matches!(choice.value.to_str(), "light" | "dark" | "auto")
                {
                    return Err(CompileError::new(
                        ErrorKind::LibraryCall {
                            function: "set_theme".into(),
                            problem: format!(
                                "takes \"light\", \"dark\" or \"auto\" (follow the device), not {:?}",
                                choice.value.to_str()
                            ),
                        },
                        offset,
                    ));
                }
                // `preview(files)`: the list a file input's `on_change` gives,
                // where one picked file goes. Said now, not once a file is picked.
                if python == "preview" && self.kind(&args[0]) == Kind::List {
                    let given = match call.arguments.args.first() {
                        Some(PyExpr::Name(list)) => list.id.to_string(),
                        _ => "files".to_string(),
                    };
                    return Err(CompileError::new(
                        ErrorKind::LibraryCall {
                            function: "preview".into(),
                            problem: format!(
                                "takes one picked file, and `{given}` is a list, as a file input's `on_change` \
                                 gives: `preview({given}[0])`, or one each, `[img(src=preview(f)) for f in {given}]`"
                            ),
                        },
                        offset,
                    ));
                }
                Ok(Expr::Call { function: function.to_string(), args })
            }

            // `Todo(1, "milk")`, `Todo(**row)`: a `@dataclass` record.
            PyExpr::Call(call) if self.record_of(call).is_some() => {
                let record = self.record_of(call).expect("checked");
                self.record_call(call, record)
            }
            // `replace(todo, done=True)`, `asdict(todo)`.
            PyExpr::Call(call) if self.dataclass_function(call).is_some() => {
                let function = self.dataclass_function(call).expect("checked");
                self.dataclass_call(call, function)
            }
            // `timezone.utc`; `date.today` given as a value.
            PyExpr::Attribute(attribute) if self.library_class(&attribute.value).is_some() => {
                let (module, class) = self.library_class(&attribute.value).expect("checked");
                let name = format!("{class}.{}", attribute.attr);
                if let Some(constant) = LIBRARY_CONSTANTS.iter().find(|c| c.module == module && c.name == name) {
                    return constant_expr(constant, &name, offset);
                }
                if let Some(function) = LIBRARY.iter().find(|function| function.module == module && function.name == name) {
                    return Err(library_function_as_value(&name, function, offset));
                }
                Err(unsupported_library_name(module, &name, offset))
            }
            // `math.pi`, after `import math`.
            PyExpr::Attribute(attribute) if self.module_of(&attribute.value).is_some() => {
                let module = self.module_of(&attribute.value).expect("checked");
                let name = attribute.attr.as_str();
                if let Some(constant) = LIBRARY_CONSTANTS.iter().find(|c| c.module == module && c.name == name) {
                    return constant_expr(constant, &format!("{module}.{name}"), offset);
                }
                if let Some(function) = LIBRARY.iter().find(|function| function.module == module && function.name == name) {
                    return Err(library_function_as_value(&format!("{module}.{name}"), function, offset));
                }
                Err(unsupported_library_name(&module, name, offset))
            }
            // `Color.RED`, `Stack.LIMIT`, `self.items`.
            PyExpr::Attribute(attribute) if self.class_attribute(attribute).is_some() => {
                self.class_attribute(attribute).expect("checked")
            }
            // `todo.text`: a record's field; Python's AttributeError for any other value.
            PyExpr::Attribute(attribute) => {
                let value = self.expr(&attribute.value)?;
                let key = attribute.attr.as_str();
                // `ACCOUNT.name` of a dict, as JavaScript would read it.
                if self.surely_dict(&value) && !DICT_ATTRIBUTES.contains(&key) && !key.starts_with("__") {
                    let dict = dotted(&attribute.value).unwrap_or_else(|| "...".to_string());
                    return Err(CompileError::new(ErrorKind::DictAttribute { dict, key: key.to_string() }, offset));
                }
                Ok(Expr::Call { function: "pyAttr".into(), args: vec![value, Expr::Str(key.to_string())] })
            }

            // `format_date(ts)`: a JavaScript function declared with `@js`.
            PyExpr::Call(call) if self.js_of(call).is_some() => {
                let function = self.js_of(call).expect("checked");
                // Without `-> ...`, what JavaScript returns (a Promise, say)
                // would show as `{}`: only a call on a line of its own, for
                // what it does, may leave it out.
                let value = self.js_call(call, function)?;
                if matches!(function.defines, Defines::Js(_, false)) {
                    return Err(CompileError::new(ErrorKind::JsResultUnknown { name: function.name.clone() }, offset));
                }
                Ok(value)
            }

            // `map(str, items)`, `filter(None, items)`, `isinstance(x, int)`:
            // Python's, unless the file named something else so.
            PyExpr::Call(call) if special_builtin(call).is_some() && !self.shadowed(call) => {
                match special_builtin(call).expect("checked") {
                    "map" => self.map_or_filter(call, false),
                    "filter" => self.map_or_filter(call, true),
                    _ => self.isinstance(call),
                }
            }

            // `fmt(total)`: a function the component defines in its body.
            PyExpr::Call(call)
                if matches!(call.func.as_ref(), PyExpr::Name(name) if self.own_fn(name.id.as_str()).is_some()) =>
            {
                let PyExpr::Name(name) = call.func.as_ref() else { unreachable!("checked") };
                let own = self.own_fn(name.id.as_str()).cloned().expect("checked");
                if own.changes {
                    return Err(CompileError::new(ErrorKind::OwnChangesState { name: own.name }, call.range().start()));
                }
                Ok(Expr::Own { name: own.name.clone(), args: self.bind_args(call, &own.name, &own.params)? })
            }

            // `inner(x)`: a function this helper defined inside itself.
            PyExpr::Call(call)
                if matches!(call.func.as_ref(), PyExpr::Name(name) if self.nested_function(name.id.as_str()).is_some()) =>
            {
                let PyExpr::Name(name) = call.func.as_ref() else { unreachable!("checked") };
                let params = self.nested_function(name.id.as_str()).expect("checked");
                Ok(Expr::Helper { name: name.id.to_string(), args: self.bind_args(call, name.id.as_str(), &params)?, theme: false })
            }

            // `money(total)`: a helper defined at the top of a file.
            PyExpr::Call(call) if self.helper_of(call).is_some() => {
                let helper = self.helper_of(call).expect("checked");
                let called = Expr::Helper { name: helper.name.clone(), args: self.helper_args(call, helper)?, theme: reads_theme(helper) };
                // In a test file, a helper that waits for the page: awaited.
                if self.waiting.contains(&helper.name) {
                    let name = format!("{}()", helper.name);
                    if !self.in_test {
                        return Err(CompileError::new(ErrorKind::TestingOutsideTest { name }, call.range().start()));
                    }
                    return Ok(Expr::Await { value: Box::new(called), name, at: call.range().start().to_u32() });
                }
                Ok(called)
            }

            // `column["format"](value)`: a function a dict holds.
            PyExpr::Call(call) if self.held_function(call).is_some() => {
                let held = self.held_function(call).expect("checked");
                if !call.arguments.keywords.is_empty()
                    || call.arguments.args.iter().any(|arg| matches!(arg, PyExpr::Starred(_)))
                {
                    return Err(CompileError::new(ErrorKind::HeldCallArguments, offset));
                }
                let mut args = vec![self.expr(held)?];
                for arg in &call.arguments.args {
                    args.push(self.expr(arg)?);
                }
                Ok(Expr::Call { function: "pyCall".into(), args })
            }

            PyExpr::Call(call) => {
                if let Some(change) = self.owned_change(call) {
                    return change;
                }
                if let Some(err) = self.mutation_error(call) {
                    return Err(err);
                }
                let Some(func) = builtin_name(call) else {
                    if let PyExpr::Name(name) = call.func.as_ref()
                        && self.signature(name.id.as_str()).is_some() {
                            return Err(CompileError::new(
                                ErrorKind::ComponentInValue { name: name.id.to_string() },
                                offset,
                            ));
                        }
                    if let PyExpr::Name(name) = call.func.as_ref()
                        && self.is_element(name.id.as_str()) {
                            return Err(CompileError::new(
                                ErrorKind::ElementInValue { name: name.id.to_string() },
                                offset,
                            ));
                        }
                    return Err(self.call_error(call));
                };
                // `sorted(rows, key=lambda r: r["name"], reverse=True)`.
                if func == Builtin::Sorted && !call.arguments.keywords.is_empty() {
                    return self.sorted_by(call);
                }
                // `sorted()` and `sorted(rows, 1)`: `sorted_by` says what it takes.
                if func == Builtin::Sorted && call.arguments.args.len() != 1 {
                    return self.sorted_by(call);
                }
                let given = self.with_keywords(func.name(), call)?.len();
                // `list()` is a new, empty list.
                if func == Builtin::List && given == 0 {
                    return Ok(Expr::List(Vec::new()));
                }
                if given != 1 {
                    let fewest = if func == Builtin::List { 0 } else { 1 };
                    return Err(CompileError::new(
                        ErrorKind::CallArguments { name: format!("{}()", func.name()), fewest, most: 1, given },
                        offset,
                    ));
                }
                let arg = self.expr(&call.arguments.args[0])?;
                // `list(map(...))`, `list([x for x in ...])`: the list is new
                // already, and nothing else holds it, so copying it again
                // changes nothing.
                if func == Builtin::List && matches!(arg, Expr::Comprehension { .. } | Expr::List(_) | Expr::ListConcat(_)) {
                    return Ok(arg);
                }
                Ok(Expr::Builtin { func, arg: Box::new(arg) })
            }

            other => Err(CompileError::new(
                ErrorKind::UnsupportedExpr { found: expr_label(other) },
                offset,
            )),
        }
    }

    /// The function from Python's standard library a call is to, if the file
    /// imported it under that name: an index in `LIBRARY`.
    pub(super) fn library_of(&self, call: &ast::ExprCall) -> Option<usize> {
        let PyExpr::Name(name) = call.func.as_ref() else { return None };
        let id = name.id.as_str();
        // A loop variable, prop or state of the same name hides it, as it hides a helper.
        if self.local(id).is_some()
            || self.current.is_some_and(|current| current.param(id).is_some())
            || self.signals.iter().any(|signal| signal.name == id || signal.setter == id)
        {
            return None;
        }
        self.library.iter().find(|(local, _)| local == id).map(|(_, index)| *index)
    }

    /// The standard-library function a call is to, by either spelling:
    /// `sqrt(x)` after `from math import sqrt`, or `math.sqrt(x)` after
    /// `import math`.
    pub(super) fn library_function(&self, call: &ast::ExprCall) -> Option<&'static LibraryFunction> {
        if let Some(index) = self.library_of(call) {
            return Some(&LIBRARY[index]);
        }
        let PyExpr::Attribute(attribute) = call.func.as_ref() else { return None };
        let module = self.module_of(&attribute.value)?;
        LIBRARY.iter().find(|function| function.module == module && function.name == attribute.attr.as_str())
    }

    /// The standard-library class `expr` names, with its module: `date` after
    /// `from datetime import date`, or `datetime.date` after `import datetime`.
    pub(super) fn library_class(&self, expr: &PyExpr) -> Option<(&'static str, &'static str)> {
        let is_class = |module: &str, name: &str| LIBRARY_CLASSES.iter().copied().find(|class| *class == (module, name));
        match expr {
            PyExpr::Name(name) => {
                let id = name.id.as_str();
                if self.local(id).is_some()
                    || self.current.is_some_and(|current| current.param(id).is_some())
                    || self.signals.iter().any(|signal| signal.name == id || signal.setter == id)
                {
                    return None;
                }
                let index = self.library.iter().find(|(local, _)| local == id)?.1;
                is_class(LIBRARY[index].module, LIBRARY[index].name)
            }
            PyExpr::Attribute(attribute) => is_class(&self.module_of(&attribute.value)?, attribute.attr.as_str()),
            _ => None,
        }
    }

    /// `value.name(args, key=value)` on a library record, at run time: its
    /// method if it has one by that name, else Python's AttributeError.
    fn library_method(&self, attribute: &ast::ExprAttribute, call: &ast::ExprCall) -> Result<Expr, CompileError> {
        let mut args = Vec::new();
        for (i, arg) in call.arguments.args.iter().enumerate() {
            // `pattern.sub(lambda m: ..., text)`.
            if i == 0 && matches!(attribute.attr.as_str(), "sub" | "subn") {
                args.push(self.repl_value(attribute.attr.as_str(), arg)?);
                continue;
            }
            if matches!(arg, PyExpr::Starred(_)) {
                return Err(CompileError::new(
                    ErrorKind::LibraryCall {
                        function: format!(".{}", attribute.attr),
                        problem: "takes its arguments one by one here, not unpacked with `*`".into(),
                    },
                    arg.range().start(),
                ));
            }
            args.push(self.expr(arg)?);
        }
        let mut named = Vec::new();
        for keyword in call.arguments.keywords.iter() {
            let Some(name) = &keyword.arg else {
                return Err(CompileError::new(
                    ErrorKind::LibraryCall {
                        function: format!(".{}", attribute.attr),
                        problem: "takes its arguments by name here, not unpacked with `**`".into(),
                    },
                    keyword.range().start(),
                ));
            };
            named.push(DictEntry::Pair(name.to_string(), self.expr(&keyword.value)?));
        }
        Ok(Expr::Call {
            function: "pyMethod".into(),
            args: vec![self.expr(&attribute.value)?, Expr::Str(attribute.attr.to_string()), Expr::List(args), Expr::Dict(named)],
        })
    }

    /// An argument of a standard-library function. A defaultdict's factory is
    /// a type, `defaultdict(list)`, which the runtime takes by its name.
    fn library_arg(&self, function: &LibraryFunction, param: &str, arg: &PyExpr) -> Result<Expr, CompileError> {
        if let Some(&(_, _, arity, none)) = FUNCTION_PARAMS.iter().find(|(runtime, name, ..)| *runtime == function.runtime && *name == param) {
            return self.function_value(function.name, arg, arity, none);
        }
        // `re.sub(pattern, lambda m: ..., text)`: a function, or a template str.
        if matches!(function.runtime, "pyReSub" | "pyReSubn") && param == "repl" {
            return self.repl_value(function.name, arg);
        }
        if function.runtime != "pyColDefaultdict" {
            return self.expr(arg);
        }
        const TYPES: &[&str] = &["int", "float", "str", "bool", "list", "dict", "set", "tuple"];
        match arg {
            PyExpr::Name(name) if TYPES.contains(&name.id.as_str()) && self.local(name.id.as_str()).is_none() => {
                Ok(Expr::Str(name.id.to_string()))
            }
            PyExpr::NoneLiteral(_) | PyExpr::Dict(_) | PyExpr::Name(_) | PyExpr::Call(_) | PyExpr::List(_) => self.expr(arg),
            _ => Err(CompileError::new(
                ErrorKind::LibraryCall {
                    function: "defaultdict".into(),
                    problem: "takes a type as its factory here: `defaultdict(int)`, `defaultdict(list)`; a lambda is not compiled yet"
                        .into(),
                },
                arg.range().start(),
            )),
        }
    }

    /// `re.sub`'s replacement: a lambda or a helper of one argument, given
    /// each Match, or anything else, as the template str.
    fn repl_value(&self, owner: &str, arg: &PyExpr) -> Result<Expr, CompileError> {
        let function = match arg {
            PyExpr::Lambda(_) => true,
            // A helper of this app, or a `@js` function.
            PyExpr::Name(name) => {
                self.local(name.id.as_str()).is_none()
                    && self.definition(name.id.as_str()).is_some_and(|found| matches!(found.defines, Defines::Function(..) | Defines::Js(..)))
            }
            _ => false,
        };
        if function { self.function_value(owner, arg, 1, false) } else { self.expr(arg) }
    }

    /// A function given to a standard-library function, to be called with
    /// `arity` arguments: a lambda of that many, a helper of this app, a
    /// builtin, a `str` method for one, or `None` where `none` allows it.
    fn function_value(&self, owner: &str, arg: &PyExpr, arity: usize, none: bool) -> Result<Expr, CompileError> {
        let offset = arg.range().start();
        let wrong = || {
            let what = if arity == 1 { "a lambda of one argument, a builtin such as `len`, a method such as `str.upper`, or a function of this app" } else { "a lambda of two arguments, `max`, `min`, or a function of this app that takes two" };
            CompileError::new(ErrorKind::LibraryCall { function: owner.to_string(), problem: format!("takes {what} here") }, offset)
        };
        if let PyExpr::NoneLiteral(_) = arg {
            return if none { Ok(Expr::None) } else { Err(wrong()) };
        }
        let names: Vec<String> = (0..arity).map(|i| format!("__arg{}_{i}", self.locals.len())).collect();
        if let PyExpr::Lambda(lambda) = arg {
            let params: Vec<String> = match lambda.parameters.as_deref() {
                Some(params)
                    // A default is never used: every argument is given.
                    if params.args.len() == arity
                        && params.vararg.is_none()
                        && params.kwarg.is_none()
                        && params.posonlyargs.is_empty()
                        && params.kwonlyargs.is_empty() =>
                {
                    params.args.iter().map(|param| param.parameter.name.to_string()).collect()
                }
                _ => return Err(wrong()),
            };
            let mut scope = self.with_local(&params[0], LocalKind::Value);
            for param in &params[1..] {
                scope = scope.with_local(param, LocalKind::Value);
            }
            return Ok(Expr::Function { body: Box::new(scope.expr(&lambda.body)?), params });
        }
        let reads: Vec<Expr> = names.iter().map(|name| Expr::VarRead(name.clone())).collect();
        let body = if arity == 1 {
            self.call_value(arg, reads[0].clone()).ok_or_else(wrong)??
        } else {
            self.call_value_two(arg, reads).ok_or_else(wrong)??
        };
        Ok(Expr::Function { params: names, body: Box::new(body) })
    }

    /// The standard-library module `expr` names, if the file imported it
    /// whole under that name and nothing here hides it: `math` after
    /// `import math`, `m` after `import math as m`.
    /// Whether `call` is `time.sleep(...)`, after `import time`.
    pub(super) fn is_sleep(&self, call: &ast::ExprCall) -> bool {
        matches!(call.func.as_ref(), PyExpr::Attribute(attribute)
            if attribute.attr.as_str() == "sleep" && self.module_of(&attribute.value).as_deref() == Some("time"))
    }

    pub(super) fn module_of(&self, expr: &PyExpr) -> Option<String> {
        let name = dotted(expr)?;
        let first = name.split('.').next().unwrap_or_default();
        if self.local(first).is_some()
            || self.current.is_some_and(|current| current.param(first).is_some())
            || self.signals.iter().any(|signal| signal.name == first || signal.setter == first)
        {
            return None;
        }
        self.modules.iter().find(|(local, _)| *local == name).map(|(_, module)| module.clone())
    }

    /// A call to a standard-library function, its arguments bound as Python
    /// binds them: by position, then by keyword, then the defaults.
    fn library_call(&self, call: &ast::ExprCall, function: &LibraryFunction) -> Result<Expr, CompileError> {
        let offset = call.range().start();
        let params = function.params;
        let problem = |problem: String| {
            CompileError::new(ErrorKind::LibraryCall { function: function.name.to_string(), problem }, offset)
        };
        // `shuffle(items)` changes the list itself: a helper does it, on a
        // list of its own, as a line of its own (`statements.rs`).
        // `Point = namedtuple("Point", "x y")` is read as a class, at the
        // top of the file (`classes.rs`); `partial(...)` as a lambda
        // (`partial.rs`).
        match function.runtime {
            "pyNamedtuple" => {
                return Err(problem(
                    "makes a class, so it is called at the top of the file, as a line of its own: \
                     `Point = namedtuple(\"Point\", \"x y\")`"
                        .into(),
                ));
            }
            "pyFtPartial" => return Err(problem("takes the function first, by its name: `partial(save, row)`".into())),
            _ => {}
        }
        if function.runtime == "pyRandomShuffle" {
            return Err(problem(
                "changes a list in place, so here it would change a value without the page knowing. \
                 For a shuffled copy, use `sample(items, len(items))`; to shuffle a list in place, \
                 do it in a helper, on a list the helper made, as a line of its own"
                    .into(),
            ));
        }
        // `gcd(12, 18, 24)`: any number, by position; `product(a, b, repeat=2)`: and
        // the keyword-only ones, which the runtime takes first.
        if function.variadic {
            let mut named: Vec<Expr> = Vec::new();
            for (param, default) in params {
                let given = call.arguments.keywords.iter().find(|keyword| keyword.arg.as_deref() == Some(*param));
                named.push(match (given, default) {
                    (Some(keyword), _) => self.library_arg(function, param, &keyword.value)?,
                    (None, Some(default)) => default_expr(*default),
                    (None, None) => return Err(problem(format!("needs `{param}`"))),
                });
            }
            if let Some(keyword) = call.arguments.keywords.iter().find(|keyword| !params.iter().any(|(param, _)| keyword.arg.as_deref() == Some(*param))) {
                return Err(match &keyword.arg {
                    Some(name) if params.is_empty() => problem(format!("takes its arguments by position only, not `{name}=`")),
                    Some(name) => problem(format!("has no argument `{name}` that spidder compiles")),
                    None => problem("takes its arguments by name here, not unpacked with `**`".into()),
                });
            }
            let mut args = named;
            for arg in call.arguments.args.iter() {
                if matches!(arg, PyExpr::Starred(_)) {
                    return Err(problem("takes its arguments one by one here, not unpacked with `*`".into()));
                }
                args.push(self.expr(arg)?);
            }
            return Ok(Expr::Call { function: function.runtime.to_string(), args });
        }
        let required = params.iter().take(function.positional).filter(|(_, default)| default.is_none()).count();
        let given = call.arguments.args.len();
        // `isclose(a, b, 0.1)`: the rest go by name.
        if given > function.positional && function.positional < params.len() {
            let named: Vec<String> = params[function.positional..].iter().map(|(name, _)| format!("`{name}=`")).collect();
            let named = match named.as_slice() {
                [one] => one.clone(),
                [first, second] => format!("{first} and {second}"),
                _ => format!("the rest ({})", named.join(", ")),
            };
            return Err(problem(format!(
                "takes {} argument(s) by position, found {given}: give {named} by name",
                function.positional,
            )));
        }
        if given > function.positional {
            return Err(CompileError::new(
                ErrorKind::CallArguments {
                    name: format!("{}()", function.name),
                    fewest: required,
                    most: function.positional,
                    given,
                },
                offset,
            ));
        }
        let mut args: Vec<Option<Expr>> = params.iter().map(|_| None).collect();
        for ((slot, arg), (param, _)) in args.iter_mut().zip(call.arguments.args.iter()).zip(params.iter()) {
            if matches!(arg, PyExpr::Starred(_)) {
                return Err(problem("takes its arguments one by one here, not unpacked with `*`".into()));
            }
            *slot = Some(self.library_arg(function, param, arg)?);
        }
        for keyword in call.arguments.keywords.iter() {
            let Some(name) = &keyword.arg else {
                return Err(problem("takes its arguments by name here, not unpacked with `**`".into()));
            };
            let Some(position) = params.iter().position(|(param, _)| *param == name.as_str()) else {
                let known: Vec<String> = params.iter().map(|(param, _)| format!("`{param}`")).collect();
                return Err(problem(format!(
                    "has no argument `{name}` that spidder compiles. It takes {}",
                    known.join(", ")
                )));
            };
            if args[position].is_some() {
                return Err(problem(format!("got two values for `{name}`")));
            }
            args[position] = Some(self.library_arg(function, name.as_str(), &keyword.value)?);
        }
        let mut bound = Vec::with_capacity(params.len());
        for ((param, default), arg) in params.iter().zip(args) {
            bound.push(match (arg, default) {
                (Some(arg), _) => arg,
                (None, Some(default)) => default_expr(*default),
                (None, None) => return Err(problem(format!("needs `{param}`"))),
            });
        }
        Ok(Expr::Call { function: function.runtime.to_string(), args: bound })
    }

    /// A `key=` function: a lambda of one argument, `None`, or a function
    /// named as a value, `len`, `str.lower` or a helper.
    pub(super) fn key_function(
        &self,
        value: &PyExpr,
        bad: &dyn Fn(&'static str) -> CompileError,
    ) -> Result<Expr, CompileError> {
        match value {
            PyExpr::NoneLiteral(_) => Ok(Expr::None),
            PyExpr::Lambda(lambda) => {
                let params = lambda.parameters.as_deref();
                let param = match params {
                    Some(params)
                        if params.args.len() == 1
                            && params.vararg.is_none()
                            && params.kwarg.is_none()
                            && params.posonlyargs.is_empty()
                            && params.kwonlyargs.is_empty() =>
                    {
                        params.args[0].parameter.name.to_string()
                    }
                    _ => return Err(bad("a `key=` lambda that does not take one argument")),
                };
                let body = self.with_local(&param, LocalKind::Value).expr(&lambda.body)?;
                Ok(Expr::Lambda { param, body: Box::new(body) })
            }
            other => {
                // A name no Python code can write, unique per nesting depth.
                let param = format!("__key{}", self.locals.len());
                let body = self.call_value(other, Expr::VarRead(param.clone())).ok_or_else(|| {
                    bad("a `key=` that is not a lambda, a builtin such as `len`, a method such as `str.lower`, or a function of this app")
                })??;
                Ok(Expr::Lambda { param, body: Box::new(body) })
            }
        }
    }

    /// The arguments of a call to the builtin `name`, or the method `.name`,
    /// in order: keywords go to their places, from `KEYWORDS`, and a place
    /// left out before one given is `None`.
    pub(super) fn with_keywords<'c>(
        &self,
        name: &str,
        call: &'c ast::ExprCall,
    ) -> Result<Vec<Option<&'c PyExpr>>, CompileError> {
        let mut args: Vec<Option<&PyExpr>> = call.arguments.args.iter().map(Some).collect();
        let names = KEYWORDS.iter().find(|(known, _)| *known == name).map_or(&[][..], |(_, names)| *names);
        let shown = format!("{name}()");
        for keyword in &call.arguments.keywords {
            let Some(arg) = keyword.arg.as_ref().map(|arg| arg.as_str()) else {
                return Err(CompileError::new(ErrorKind::UnsupportedExpr { found: "`**` in this call" }, keyword.range().start()));
            };
            let Some(at) = names.iter().position(|known| !known.is_empty() && *known == arg) else {
                let named: Vec<&str> = names.iter().copied().filter(|known| !known.is_empty()).collect();
                return Err(CompileError::new(
                    ErrorKind::CallKeyword {
                        name: shown.trim_start_matches('.').to_string(),
                        keyword: arg.to_string(),
                        takes: if named.is_empty() { String::new() } else { format!(" (it takes: {})", named.join(", ")) },
                    },
                    keyword.range().start(),
                )
                .suggest(crate::error::closest(arg, named.iter().copied())));
            };
            if args.get(at).is_some_and(Option::is_some) {
                return Err(CompileError::new(
                    ErrorKind::CallKeyword {
                        name: shown.trim_start_matches('.').to_string(),
                        keyword: arg.to_string(),
                        takes: " again: it is given by position too".to_string(),
                    },
                    keyword.range().start(),
                ));
            }
            if args.len() <= at {
                args.resize(at + 1, None);
            }
            args[at] = Some(&keyword.value);
        }
        Ok(args)
    }

    /// `max(words, key=len)`, `min(xs, default=0)`, `max(a, b, key=abs)`.
    fn extreme_by(&self, call: &ast::ExprCall) -> Result<Expr, CompileError> {
        let PyExpr::Name(name) = call.func.as_ref() else { unreachable!("checked") };
        let python = name.id.as_str();
        let offset = call.range().start();
        if call.arguments.args.is_empty() {
            return Err(CompileError::new(
                ErrorKind::CallArguments { name: format!("{python}()"), fewest: 1, most: 99, given: 0 },
                offset,
            ));
        }
        let bad = |problem: &'static str| {
            CompileError::new(ErrorKind::FunctionArgument { function: if python == "min" { "min" } else { "max" }, problem }, offset)
        };
        let mut key = Expr::None;
        let mut fallback = None;
        for keyword in &call.arguments.keywords {
            match keyword.arg.as_ref().map(|arg| arg.as_str()) {
                Some("key") => key = self.key_function(&keyword.value, &bad)?,
                Some("default") => fallback = Some(self.expr(&keyword.value)?),
                other => {
                    return Err(CompileError::new(
                        ErrorKind::CallKeyword {
                            name: format!("{python}()"),
                            keyword: other.unwrap_or("**").to_string(),
                            takes: " (it takes: key, default)".to_string(),
                        },
                        keyword.range().start(),
                    ));
                }
            }
        }
        let args = call.arguments.args.iter().map(|arg| self.expr(arg)).collect::<Result<_, _>>()?;
        Ok(Expr::Call {
            function: if python == "min" { "pyMinBy" } else { "pyMaxBy" }.to_string(),
            args: vec![Expr::List(args), key, Expr::Bool(fallback.is_some()), fallback.unwrap_or(Expr::None)],
        })
    }

    /// `dict()`, `dict(a=1)`, `dict(pairs)`, `dict(other, a=1)`. Keywords
    /// alone are a dict written out.
    fn dict_call(&self, call: &ast::ExprCall) -> Result<Expr, CompileError> {
        let offset = call.range().start();
        let mut pairs = Vec::new();
        for keyword in &call.arguments.keywords {
            let value = self.expr(&keyword.value)?;
            match keyword.arg.as_ref() {
                Some(name) => pairs.push(DictEntry::Pair(name.to_string(), value)),
                None => pairs.push(DictEntry::Spread(value)),
            }
        }
        match call.arguments.args.as_ref() {
            [] => Ok(Expr::Dict(pairs)),
            [source] => {
                let mut args = vec![self.expr(source)?];
                if !pairs.is_empty() {
                    args.push(Expr::Dict(pairs));
                }
                Ok(Expr::Call { function: "pyDict".into(), args })
            }
            more => Err(CompileError::new(
                ErrorKind::CallArguments { name: "dict()".into(), fewest: 0, most: 1, given: more.len() },
                offset,
            )),
        }
    }

    /// `print(a, b, sep=", ", end="")`: what Python would print, as one
    /// line in the browser's console. It gives `None`.
    fn print_call(&self, call: &ast::ExprCall) -> Result<Expr, CompileError> {
        let args: Vec<Expr> = call.arguments.args.iter().map(|arg| self.expr(arg)).collect::<Result<_, _>>()?;
        let mut sep = None;
        let mut end = None;
        for keyword in &call.arguments.keywords {
            match keyword.arg.as_ref().map(|arg| arg.as_str()) {
                Some("sep") => sep = Some(self.expr(&keyword.value)?),
                Some("end") => end = Some(self.expr(&keyword.value)?),
                other => {
                    return Err(CompileError::new(
                        ErrorKind::CallKeyword {
                            name: "print()".into(),
                            keyword: other.unwrap_or("**").to_string(),
                            takes: " here (it takes: sep, end)".to_string(),
                        },
                        keyword.range().start(),
                    ));
                }
            }
        }
        // `print(2.0)` writes `2.0`, as Python does.
        let mut all = vec![Expr::List(args.into_iter().map(|arg| self.shown(arg)).collect())];
        if sep.is_some() || end.is_some() {
            all.push(sep.unwrap_or(Expr::Str(" ".into())));
        }
        if let Some(end) = end {
            all.push(end);
        }
        Ok(Expr::Call { function: "pyPrint".into(), args: all })
    }

    /// `sorted(items, key=lambda x: ..., reverse=...)`, as Python sorts:
    /// stable, and in Python's order (comparing a number with a string is
    /// a `TypeError`).
    pub(super) fn sorted_by(&self, call: &ast::ExprCall) -> Result<Expr, CompileError> {
        let offset = call.range().start();
        let bad = |problem: &'static str| CompileError::new(ErrorKind::SortedArgs { problem }, offset);
        let [items] = call.arguments.args.as_ref() else {
            return Err(bad("no list, or more than one"));
        };
        let items = self.expr(items)?;
        let mut key = Expr::None;
        let mut reverse = Expr::Bool(false);
        for keyword in &call.arguments.keywords {
            match keyword.arg.as_ref().map(|arg| arg.as_str()) {
                Some("key") => key = self.key_function(&keyword.value, &bad)?,
                Some("reverse") => reverse = self.expr(&keyword.value)?,
                _ => return Err(bad("an argument other than `key=` and `reverse=`")),
            }
        }
        Ok(Expr::Call { function: "sorted".to_string(), args: vec![items, key, reverse] })
    }

    /// A dict's value: anything `expr` takes, or a function for what reads
    /// the dict to call: a helper by its name, `{"key": "total", "format":
    /// money}`, or a lambda of what it is given, `lambda value: f"{value}%"`.
    fn held(&self, value: &PyExpr) -> Result<Expr, CompileError> {
        if let PyExpr::Lambda(lambda) = value
            && let Some(params) = lambda.parameters.as_deref()
            && !params.args.is_empty()
            && params.args.iter().all(|param| param.default.is_none())
            && params.vararg.is_none()
            && params.kwarg.is_none()
            && params.posonlyargs.is_empty()
            && params.kwonlyargs.is_empty()
        {
            let params: Vec<String> = params.args.iter().map(|param| param.parameter.name.to_string()).collect();
            let mut scope = self.with_local(&params[0], LocalKind::Value);
            for param in &params[1..] {
                scope = scope.with_local(param, LocalKind::Value);
            }
            return Ok(Expr::Function { body: Box::new(scope.expr(&lambda.body)?), params });
        }
        if let PyExpr::Name(name) = value {
            let id = name.id.as_str();
            let hidden = self.local(id).is_some()
                || self.signals.iter().any(|signal| signal.name == id || signal.setter == id)
                || self.is_function(id)
                || self.current.is_some_and(|current| current.param(id).is_some())
                || self.waiting.iter().any(|waits| waits == id);
            if !hidden && self.definition(id).is_some_and(|signature| matches!(signature.defines, Defines::Function(..))) {
                return Ok(Expr::VarRead(id.to_string()));
            }
        }
        self.expr(value)
    }

    /// The `column["format"]` of `column["format"](value)`. Brackets on an
    /// element or a component give it classes instead.
    pub(super) fn held_function<'e>(&self, call: &'e ast::ExprCall) -> Option<&'e PyExpr> {
        let PyExpr::Subscript(subscript) = call.func.as_ref() else { return None };
        let builds = matches!(subscript.value.as_ref(), PyExpr::Name(name)
            if self.local(name.id.as_str()).is_none()
                && (self.is_element(name.id.as_str())
                    || self.signature(name.id.as_str()).is_some_and(|signature| signature.is_component())));
        (!builds && !matches!(subscript.slice.as_ref(), PyExpr::Slice(_))).then_some(call.func.as_ref())
    }

    /// The items of a list, tuple or set written out. `*items` spreads
    /// another's items in its place, as Python does.
    pub(super) fn items(&self, elts: &[PyExpr]) -> Result<Expr, CompileError> {
        if !elts.iter().any(|elt| matches!(elt, PyExpr::Starred(_))) {
            return Ok(Expr::List(elts.iter().map(|elt| self.expr(elt)).collect::<Result<_, _>>()?));
        }
        let mut parts = Vec::new();
        let mut run = Vec::new();
        for elt in elts {
            match elt {
                PyExpr::Starred(starred) => {
                    if !run.is_empty() {
                        parts.push(Expr::List(std::mem::take(&mut run)));
                    }
                    let spread = self.expr(&starred.value)?;
                    // A string, set or dict gives its items, as `list()` does.
                    parts.push(if self.kind(&spread) == Kind::List { spread } else { self.iterable(spread) });
                }
                other => run.push(self.expr(other)?),
            }
        }
        if !run.is_empty() {
            parts.push(Expr::List(run));
        }
        Ok(Expr::ListConcat(parts))
    }

    /// `[item for a in xs if test for b in a]` in value position. A clause
    /// after the first runs inside the one before it, and their lists are
    /// joined, in the order Python makes the items.
    pub(super) fn comprehension(
        &self,
        generators: &[ast::Comprehension],
        item: &dyn Fn(&Self) -> Result<Expr, CompileError>,
    ) -> Result<Expr, CompileError> {
        let (first, rest) = generators.split_first().expect("a comprehension has a `for`");
        let (var, unpack, source, conditions, scope) = self.clause(first)?;
        let elt = if rest.is_empty() { item(&scope)? } else { scope.comprehension(rest, item)? };
        let comprehension =
            Expr::Comprehension { elt: Box::new(elt), var, unpack, source: Box::new(self.iterable(source)), conditions };
        Ok(if rest.is_empty() {
            comprehension
        } else {
            Expr::Call { function: "pyFlat".into(), args: vec![comprehension] }
        })
    }

    /// `{value}` in an f-string, with its `!r` and its format spec.
    fn interpolation(&self, interpolation: &ast::InterpolatedElement) -> Result<Expr, CompileError> {
        let value = self.expr(&interpolation.expression)?;
        let repr = match interpolation.conversion {
            // With neither a conversion nor a format spec, `{n=}` is `{n=!r}`.
            ast::ConversionFlag::None => interpolation.debug_text.is_some() && interpolation.format_spec.is_none(),
            ast::ConversionFlag::Str => false,
            ast::ConversionFlag::Repr => true,
            ast::ConversionFlag::Ascii => {
                return Err(CompileError::new(
                    ErrorKind::UnsupportedExpr { found: "`!a` in an f-string (use `!r`)" },
                    interpolation.range().start(),
                ));
            }
        };
        let mut spec = String::new();
        if let Some(written) = &interpolation.format_spec {
            for part in written.elements.iter() {
                match part {
                    ast::InterpolatedStringElement::Literal(literal) => spec.push_str(&literal.value),
                    ast::InterpolatedStringElement::Interpolation(_) => {
                        return Err(CompileError::new(
                            ErrorKind::UnsupportedExpr {
                                found: "a computed format spec (write it out, e.g. `{x:.2f}`)",
                            },
                            written.range().start(),
                        ));
                    }
                }
            }
        }
        if spec.is_empty() && !repr {
            return Ok(self.shown(value));
        }
        // `{day:%d %b}`: a date's own format, which the date reads at run time.
        if !spec.is_empty() && !valid_format_spec(&spec) && !spec.contains('%') {
            return Err(CompileError::new(ErrorKind::FormatSpec { spec }, interpolation.range().start()));
        }
        let float = self.floaty(&value);
        Ok(Expr::Format { value: Box::new(value), spec, repr, float })
    }

    /// Flatten nested `+` so `a + b + c` yields one list of parts, not a tree.
    pub(super) fn flatten_add(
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
    pub(super) fn addition(&self, parts: Vec<Expr>, offset: TextSize) -> Result<Expr, CompileError> {
        let kinds: Vec<Kind> = parts.iter().map(|part| self.kind(part)).collect();
        // Sets join with `|`; Python has no `+` for them.
        if kinds.contains(&Kind::Set) {
            return Err(CompileError::new(ErrorKind::SetPlus, offset));
        }
        // `point + (z,)`: a tuple joins only tuples, as in Python, and stays one.
        if kinds.contains(&Kind::Tuple) {
            if kinds.iter().any(|kind| matches!(kind, Kind::Scalar | Kind::Dict | Kind::List)) {
                return Err(CompileError::new(ErrorKind::MixedConcat, offset));
            }
            let mut parts = parts.into_iter();
            let first = parts.next().expect("`+` has two sides");
            return Ok(parts.fold(first, |sum, part| Expr::Call { function: "pyAdd".into(), args: vec![sum, part] }));
        }
        if kinds.contains(&Kind::List) {
            // `todos + [new]`. Python rejects `[1] + "a"`, and so do we.
            if kinds.iter().any(|kind| matches!(kind, Kind::Scalar | Kind::Dict)) {
                return Err(CompileError::new(ErrorKind::MixedConcat, offset));
            }
            return Ok(Expr::ListConcat(parts));
        }
        // Neither a string written out nor a value known to be a number or
        // string: JavaScript's `+` would turn two lists into a string, so
        // Python's `+` decides at run time.
        let unknown = !parts.iter().any(|part| matches!(part, Expr::Str(_)))
            && kinds.iter().any(|kind| matches!(kind, Kind::Unknown | Kind::Dict));
        if unknown {
            let mut parts = parts.into_iter();
            let first = parts.next().expect("`+` has two sides");
            return Ok(parts.fold(first, |sum, part| Expr::Call { function: "pyAdd".into(), args: vec![sum, part] }));
        }
        Ok(Expr::Concat(parts))
    }

    /// Build one comparison, choosing value equality where Python uses it.
    pub(super) fn comparison(&self, left: Expr, op: ast::CmpOp, right: Expr) -> Expr {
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
            // `<` and the rest: JavaScript's when one side is known to be a
            // number or a string. Otherwise Python's, at run time: JavaScript
            // compares two lists as text, so `[10] < [9]` would be true, and
            // never raises for kinds Python cannot order.
            ast::CmpOp::Lt | ast::CmpOp::LtE | ast::CmpOp::Gt | ast::CmpOp::GtE
                if !(is_scalar_literal(&left)
                    || is_scalar_literal(&right)
                    || self.kind(&left) == Kind::Scalar
                    || self.kind(&right) == Kind::Scalar) =>
            {
                let function = match op {
                    ast::CmpOp::Lt => "pyLt",
                    ast::CmpOp::LtE => "pyLe",
                    ast::CmpOp::Gt => "pyGt",
                    _ => "pyGe",
                };
                return Expr::Call { function: function.into(), args: vec![left, right] };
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
    pub(super) fn logical(&self, op: LogicalOp, operands: Vec<Expr>) -> Expr {
        let native = operands.iter().all(|operand| self.kind(operand) == Kind::Scalar);
        Expr::Logical { op, operands, native }
    }

    /// The test of `a if test else b`, or of an `if` in a handler. Besides
    /// any value, it may test a callback prop, as in `Button("Retry",
    /// on_click=on_retry) if on_retry else None`, or a prop that builds
    /// elements: true when the caller passed one. `not on_retry`, `on_retry
    /// is None` and `is not None` test it too, alone or with `and` / `or`.
    pub(super) fn condition(&self, test: &PyExpr) -> Result<Expr, CompileError> {
        let passed = |expr: &PyExpr| match expr {
            PyExpr::Name(name) => {
                let id = name.id.as_str();
                (self.local(id).is_none()
                    && self.current.and_then(|current| current.param(id)).is_some()
                    && self.prop(id).is_some_and(|prop| matches!(prop.role, PropRole::Callback | PropRole::Builder)))
                .then(|| Expr::Truthy(Box::new(Expr::VarRead(id.to_string()))))
            }
            _ => None,
        };
        if let Some(passed) = passed(test) {
            return Ok(passed);
        }
        match test {
            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::Not) => {
                if let Some(passed) = passed(&unary.operand) {
                    return Ok(Expr::Not(Box::new(passed)));
                }
            }
            PyExpr::Compare(compare)
                if compare.ops.len() == 1
                    && matches!(compare.ops[0], ast::CmpOp::Is | ast::CmpOp::IsNot)
                    && matches!(compare.operands[1], PyExpr::NoneLiteral(_)) =>
            {
                if let Some(passed) = passed(&compare.operands[0]) {
                    return Ok(match compare.ops[0] {
                        ast::CmpOp::IsNot => passed,
                        _ => Expr::Not(Box::new(passed)),
                    });
                }
            }
            // Only when a part tests a prop: any other `and` stays as it was.
            PyExpr::BoolOp(boolop) if boolop.values.iter().any(|value| self.tests_a_prop(value)) => {
                let op = match boolop.op {
                    ast::BoolOp::And => LogicalOp::And,
                    ast::BoolOp::Or => LogicalOp::Or,
                };
                let operands = boolop.values.iter().map(|value| self.condition(value)).collect::<Result<_, _>>()?;
                return Ok(self.truthy(self.logical(op, operands)));
            }
            _ => {}
        }
        Ok(self.truthy(self.expr(test)?))
    }

    /// Whether `condition` reads `test` as a test of a callback or builder
    /// prop, there or in a part of an `and` / `or`.
    fn tests_a_prop(&self, test: &PyExpr) -> bool {
        let prop = |expr: &PyExpr| {
            matches!(expr, PyExpr::Name(name) if self.local(name.id.as_str()).is_none()
                && self.current.and_then(|current| current.param(name.id.as_str())).is_some()
                && self.prop(name.id.as_str()).is_some_and(|prop| matches!(prop.role, PropRole::Callback | PropRole::Builder)))
        };
        match test {
            PyExpr::UnaryOp(unary) if matches!(unary.op, ast::UnaryOp::Not) => prop(&unary.operand),
            PyExpr::Compare(compare) if compare.ops.len() == 1 => prop(&compare.operands[0]),
            PyExpr::BoolOp(boolop) => boolop.values.iter().any(|value| self.tests_a_prop(value)),
            _ => prop(test),
        }
    }

}

/// A parameter's default, as the value the runtime is given.
fn default_expr(default: ParamDefault) -> Expr {
    match default {
        ParamDefault::Str(text) => Expr::Str(text.to_string()),
        ParamDefault::False => Expr::Bool(false),
        ParamDefault::True => Expr::Bool(true),
        ParamDefault::None => Expr::None,
        ParamDefault::Num(text) => Expr::Num(text.to_string()),
        // `undefined` in JavaScript: the runtime tells it from `None`.
        ParamDefault::Missing => Expr::Num("undefined".to_string()),
    }
}

/// A standard-library value, such as `math.pi`, as an expression; `name`
/// is how the code spells it, for an error.
fn constant_expr(constant: &LibraryConstant, name: &str, offset: TextSize) -> Result<Expr, CompileError> {
    match constant.value {
        ConstantValue::Num(text) => Ok(Expr::Num(text.to_string())),
        // `inf` and `nan` are made as Python makes them, with `float()`.
        ConstantValue::Float(text) => Ok(Expr::Call { function: "pyFloat".into(), args: vec![Expr::Str(text.to_string())] }),
        ConstantValue::Call(function) => Ok(Expr::Call { function: function.into(), args: Vec::new() }),
        ConstantValue::Str(text) => Ok(Expr::Str(text.to_string())),
        ConstantValue::Error(_) => Err(CompileError::new(
            ErrorKind::LibraryValue {
                name: name.to_string(),
                problem: format!("is an error to catch: name it in an `except {name}:`"),
            },
            offset,
        )),
    }
}

impl Analyser<'_> {
    /// The standard-library error `expr` names, as `except` takes it:
    /// `json.JSONDecodeError`, or `JSONDecodeError` after `from json import JSONDecodeError`.
    pub(super) fn library_error(&self, expr: &PyExpr) -> Option<&'static str> {
        let constant = match expr {
            PyExpr::Name(name) => {
                let index = self.constants.iter().find(|(local, _)| local == name.id.as_str())?.1;
                &LIBRARY_CONSTANTS[index]
            }
            PyExpr::Attribute(attribute) => {
                let module = self.module_of(&attribute.value)?;
                LIBRARY_CONSTANTS.iter().find(|c| c.module == module && c.name == attribute.attr.as_str())?
            }
            _ => return None,
        };
        match constant.value {
            ConstantValue::Error(runtime) => Some(runtime),
            _ => None,
        }
    }
}

/// A standard-library function used as a value, which spidder compiles only as a call.
fn library_function_as_value(name: &str, function: &LibraryFunction, offset: TextSize) -> CompileError {
    let lambda = if function.params.is_empty() && !function.variadic { format!("lambda: {name}()") } else { format!("lambda x: {name}(x)") };
    CompileError::new(
        ErrorKind::LibraryValue { name: name.to_string(), problem: format!("can only be called here. To pass it on, wrap it in a lambda: `{lambda}`") },
        offset,
    )
}

/// `urllib.parse` for the expression `urllib.parse`: a dotted name.
pub(super) fn dotted(expr: &PyExpr) -> Option<String> {
    match expr {
        PyExpr::Name(name) => Some(name.id.to_string()),
        PyExpr::Attribute(attribute) => Some(format!("{}.{}", dotted(&attribute.value)?, attribute.attr)),
        _ => None,
    }
}

/// Whether `call` calls the builtin `name` by its name.
fn builtin_named(call: &ast::ExprCall, name: &str) -> bool {
    matches!(call.func.as_ref(), PyExpr::Name(callee) if callee.id.as_str() == name)
}
