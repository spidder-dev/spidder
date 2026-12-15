//! `@dataclass` records: making one (`Todo(1, "milk")`, `Todo(**row)`),
//! reading a field (`todo.text`), and `replace` and `asdict` from
//! Python's `dataclasses`.

use super::*;

impl<'a> Analyser<'a> {
    /// The dataclass a call makes, unless a local name hides it.
    pub(super) fn record_of(&self, call: &ast::ExprCall) -> Option<&'a Signature> {
        let PyExpr::Name(name) = call.func.as_ref() else { return None };
        let id = name.id.as_str();
        if self.local(id).is_some() || self.current.is_some_and(|current| current.param(id).is_some()) {
            return None;
        }
        self.definition(id).filter(|signature| signature.defines == Defines::Record)
    }

    /// `replace` or `asdict` from `dataclasses`, by the name this file gave it.
    pub(super) fn dataclass_function(&self, call: &ast::ExprCall) -> Option<&'a str> {
        let PyExpr::Name(name) = call.func.as_ref() else { return None };
        let id = name.id.as_str();
        if self.local(id).is_some() {
            return None;
        }
        self.dataclasses.iter().find(|(local, _)| local == id).map(|(_, name)| name.as_str())
    }

    /// `Todo(1, "milk", done=True)`, checked against its fields, or
    /// `Todo(**row)`, checked when it runs. Fields left out get their
    /// defaults when it runs, each instance its own.
    pub(super) fn record_call(&self, call: &ast::ExprCall, record: &Signature) -> Result<Expr, CompileError> {
        let class = Expr::VarRead(record.name.clone());
        // `Todo(**row)`, perhaps with fields beside it: checked when it runs.
        if call.arguments.keywords.iter().any(|keyword| keyword.arg.is_none()) {
            if !call.arguments.args.is_empty() {
                return Err(CompileError::new(
                    ErrorKind::HelperArguments {
                        name: record.name.clone(),
                        problem: "takes `**` with fields named, not by position: `Todo(**row, done=True)`".into(),
                    },
                    call.range().start(),
                ));
            }
            let mut entries = Vec::new();
            for keyword in &call.arguments.keywords {
                let value = self.expr(&keyword.value)?;
                entries.push(match &keyword.arg {
                    None => DictEntry::Spread(value),
                    Some(name) => DictEntry::Pair(name.to_string(), value),
                });
            }
            return Ok(Expr::Call { function: "make".into(), args: vec![class, Expr::Dict(entries)] });
        }
        let given = self.helper_args(call, record)?;
        let entries = record
            .params
            .iter()
            .zip(given)
            .filter_map(|(field, value)| value.map(|value| DictEntry::Pair(field.name.clone(), value)))
            .collect();
        Ok(Expr::Call { function: "make".into(), args: vec![class, Expr::Dict(entries)] })
    }

    /// `replace(todo, done=True)` or `asdict(todo)`.
    pub(super) fn dataclass_call(&self, call: &ast::ExprCall, function: &str) -> Result<Expr, CompileError> {
        let offset = call.range().start();
        let bad = |problem: &'static str| CompileError::new(ErrorKind::FunctionArgument { function: "replace", problem }, offset);
        match function {
            "replace" => {
                let [record] = call.arguments.args.as_ref() else {
                    return Err(bad("takes the record, then the fields to change by name: `replace(todo, done=True)`"));
                };
                let mut changes = Vec::new();
                for keyword in &call.arguments.keywords {
                    let Some(name) = &keyword.arg else {
                        return Err(bad("takes the fields to change by name, not `**`"));
                    };
                    changes.push(DictEntry::Pair(name.to_string(), self.expr(&keyword.value)?));
                }
                Ok(Expr::Call { function: "pyDataclassReplace".into(), args: vec![self.expr(record)?, Expr::Dict(changes)] })
            }
            "asdict" => {
                let ([record], true) = (call.arguments.args.as_ref(), call.arguments.keywords.is_empty()) else {
                    return Err(CompileError::new(
                        ErrorKind::FunctionArgument { function: "asdict", problem: "takes one record: `asdict(todo)`" },
                        offset,
                    ));
                };
                Ok(Expr::Call { function: "pyAsdict".into(), args: vec![self.expr(record)?] })
            }
            _ => Err(CompileError::new(
                ErrorKind::FunctionArgument {
                    function: if function == "field" { "field" } else { "dataclass" },
                    problem: "belongs on a class: `@dataclass`, and `field(default_factory=list)` for a field",
                },
                offset,
            )),
        }
    }
}
