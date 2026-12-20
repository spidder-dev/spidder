//! Loop and assignment targets: `todo`, `i, todo`, and the shapes Python
//! takes apart on the way, `i, (a, b)` and `first, *rest`.

use super::*;

/// What a `for` or an assignment binds.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Target {
    /// `for todo in ...`.
    Name(String),
    /// `for i, todo in ...`: two or more names, side by side.
    Names(Vec<String>),
    /// `for i, (a, b) in ...` or `first, *rest = ...`: the names in order,
    /// and the shape `pyDestructure` takes each value apart by: a list in
    /// which `null` is one name, `"*"` the starred one, and a list a part
    /// taken apart again.
    Shaped(Vec<String>, Expr),
}

/// The target, if it is one spidder binds: names, nested in tuples or
/// lists, with at most one starred name in each.
pub(super) fn target(target: &PyExpr) -> Option<Target> {
    match target {
        PyExpr::Name(name) => Some(Target::Name(name.id.to_string())),
        PyExpr::Tuple(ast::ExprTuple { elts, .. }) | PyExpr::List(ast::ExprList { elts, .. }) => {
            if elts.len() >= 2 && elts.iter().all(|elt| matches!(elt, PyExpr::Name(_))) {
                let names = elts
                    .iter()
                    .map(|elt| match elt {
                        PyExpr::Name(name) => name.id.to_string(),
                        _ => unreachable!("checked"),
                    })
                    .collect();
                return Some(Target::Names(names));
            }
            let mut names = Vec::new();
            let shape = shape(elts, &mut names)?;
            Some(Target::Shaped(names, shape))
        }
        _ => None,
    }
}

fn shape(elts: &[PyExpr], names: &mut Vec<String>) -> Option<Expr> {
    let mut parts = Vec::new();
    let mut starred = false;
    for elt in elts {
        match elt {
            PyExpr::Name(name) => {
                names.push(name.id.to_string());
                parts.push(Expr::None);
            }
            PyExpr::Tuple(ast::ExprTuple { elts, .. }) | PyExpr::List(ast::ExprList { elts, .. }) => {
                parts.push(shape(elts, names)?);
            }
            // Python allows one starred name in each part.
            PyExpr::Starred(star) if !starred => {
                let PyExpr::Name(name) = star.value.as_ref() else { return None };
                starred = true;
                names.push(name.id.to_string());
                parts.push(Expr::Str("*".into()));
            }
            _ => return None,
        }
    }
    Some(Expr::List(parts))
}

/// `(x for x in xs)` read as `[x for x in xs]`: spidder makes the whole
/// list at once.
pub(super) fn list_comp(generator: &ast::ExprGenerator) -> ast::ExprListComp {
    ast::ExprListComp {
        node_index: generator.node_index.clone(),
        range: generator.range,
        elt: generator.elt.clone(),
        generators: generator.generators.clone(),
    }
}
