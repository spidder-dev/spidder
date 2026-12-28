//! A page that starts with a component that was probably not meant.
//!
//! A page starts with the last component in the app's file: the app comes
//! after the pieces it uses. Python reads a file with the app first just as
//! well, and so does the compiler, but the page then starts with one of the
//! pieces, and is empty if that piece needs a value only the app gives it.

use std::collections::BTreeSet;

use super::calls;
use crate::ir::{ComponentIR, ModuleIR, PropRole};
use crate::lint::Warning;

/// The warning for a page that starts with the component `asked` for
/// (`--component`), or else with the last one in `module`.
pub(super) fn warning(module: &ModuleIR, asked: Option<&str>) -> Option<Warning> {
    let start = match asked {
        Some(name) => module.components.iter().find(|component| component.name == name)?,
        None => module.components.last()?,
    };
    let name = &start.name;
    let instead = if asked.is_none() { instead(module, start) } else { Instead::Nothing };
    let missing = missing(start);
    let message = match instead {
        Instead::Start(app) => format!(
            "the page starts with `{name}`, the last component in this file, not with `{app}`. Put `{app}` last"
        ),
        Instead::OneOf(user) => format!(
            "the page starts with `{name}`, the last component in this file, which `{user}` uses. \
             Put the component to start with last"
        ),
        Instead::Nothing if missing.is_empty() => return None,
        Instead::Nothing => {
            let props = listed(&missing);
            let default = if missing.len() == 1 { format!("{props} a default") } else { "them defaults".to_string() };
            if asked.is_some() {
                format!("the page starts with `{name}`, and nothing gives it {props}. Start with a component that uses it, or give {default}")
            } else {
                format!(
                    "the page starts with `{name}`, the last component in this file, and nothing gives it {props}. \
                     Put a component that uses it last, or give {default}"
                )
            }
        }
    };
    Some(Warning { at: start.at, len: None, code: "wrong-start", message, suggestion: None })
}

/// What the page was probably meant to start with.
enum Instead<'a> {
    Start(&'a str),
    /// One of several, of which this one uses the component it starts with.
    OneOf(&'a str),
    Nothing,
}

/// `App`, or else what uses `start` and is itself used by nothing else. Not
/// what `start` uses: that is where a page should start, as `Root` in
/// `def Root(): return Layout(App())`.
fn instead<'a>(module: &'a ModuleIR, start: &ComponentIR) -> Instead<'a> {
    let within = used_by(module, start);
    let others: Vec<&ComponentIR> =
        module.components.iter().filter(|other| other.name != start.name && !within.contains(&other.name)).collect();
    if let Some(app) = others.iter().find(|other| other.name == "App") {
        return Instead::Start(&app.name);
    }
    let users: Vec<(&ComponentIR, BTreeSet<String>)> = others
        .into_iter()
        .map(|other| (other, used_by(module, other)))
        .filter(|(_, uses)| uses.contains(&start.name))
        .collect();
    let used = |name: &str| users.iter().any(|(other, uses)| other.name != name && uses.contains(name));
    let mut tops = users.iter().map(|(user, _)| user.name.as_str()).filter(|name| !used(name));
    match (tops.next(), tops.next(), users.last()) {
        (Some(only), None, _) => Instead::Start(only),
        (_, _, Some((user, _))) => Instead::OneOf(&user.name),
        (_, _, None) => Instead::Nothing,
    }
}

/// The names of the file's components that `component` uses, and that those
/// use in turn. Its own is among them only if it uses itself.
fn used_by(module: &ModuleIR, component: &ComponentIR) -> BTreeSet<String> {
    let mut used = BTreeSet::new();
    let mut pending = vec![component];
    while let Some(component) = pending.pop() {
        let mut called = Vec::new();
        calls(&component.root, &mut called);
        for name in called {
            if let Some(callee) = module.components.iter().find(|other| other.name == name)
                && used.insert(name)
            {
                pending.push(callee);
            }
        }
    }
    used
}

/// The parameters that must be given for the page to show: a value or a
/// builder with no default. Without `children` or a handler, a component
/// still shows the rest.
fn missing(component: &ComponentIR) -> Vec<&str> {
    let needed = |role| matches!(role, PropRole::Value | PropRole::Builder);
    component.props.iter().filter(|prop| prop.default.is_none() && needed(prop.role)).map(|prop| prop.name.as_str()).collect()
}

/// `` `a`, `b` and `c` ``.
fn listed(names: &[&str]) -> String {
    let quoted: Vec<String> = names.iter().map(|name| format!("`{name}`")).collect();
    match quoted.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => quoted.concat(),
    }
}
