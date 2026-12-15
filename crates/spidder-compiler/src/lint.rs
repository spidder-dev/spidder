//! Warnings: code that compiles and runs, but probably not as meant.
//!
//! The one warning so far is about Tailwind. A production build asks
//! Tailwind for the CSS of every class name it can find in the code, and it
//! finds them by reading text: `"bg-green-100"` is found, but a name put
//! together while the app runs, `f"bg-{tone}-100"`, never appears whole, so
//! its CSS is missing. It works in `spidder dev` (whose Tailwind runs in the
//! browser) and then looks wrong in production, which is the worst way to
//! find out.

use crate::ir::{ComponentIR, Expr, ModuleIR, Node};

/// One warning, at a byte offset in the source.
#[derive(Debug, Clone, PartialEq)]
pub struct Warning {
    pub at: u32,
    /// A stable name for the kind of warning, as `CompileError::code`.
    pub code: &'static str,
    pub message: String,
}

impl Warning {
    /// `file:line: warning: message`.
    pub fn report(&self, source: &str, filename: &str) -> String {
        let at = (self.at as usize).min(source.len());
        let line = source[..at].matches('\n').count() + 1;
        format!("warning: {filename}:{line}: {}", self.message)
    }
}

/// Every warning for an analysed file.
pub fn warnings(module: &ModuleIR) -> Vec<Warning> {
    let mut found = Vec::new();
    for component in &module.components {
        node(component, &component.root, &mut found);
    }
    found
}

fn node(component: &ComponentIR, node: &Node, found: &mut Vec<Warning>) {
    match node {
        Node::Element { at, class_name, children, .. } => {
            if let Some(class) = class_name
                && let Some(piece) = assembled(class)
            {
                found.push(Warning {
                    at: *at,
                    code: "assembled-class-name",
                    message: format!(
                        "a class name in `{}` is put together from pieces (`{piece}`...), so \
                         Tailwind cannot find it and a production build will have no CSS \
                         for it. Write each class whole, e.g. \
                         `\"bg-green-100\" if ok else \"bg-red-100\"`",
                        component.name
                    ),
                });
            }
            for child in children {
                self::node(component, child, found);
            }
        }
        Node::Show { then, otherwise, .. } => {
            for branch in then.iter().chain(otherwise.iter()) {
                self::node(component, branch, found);
            }
        }
        Node::Each { row, .. } => self::node(component, row, found),
        Node::Component { args, .. } => {
            for (_, arg) in args {
                for child in arg.nodes() {
                    self::node(component, child, found);
                }
            }
        }
        Node::Pick { fallback, .. } => {
            for child in fallback.iter() {
                self::node(component, child, found);
            }
        }
        Node::Text(_) | Node::Slot(_) | Node::Router { .. } => {}
    }
}

/// If `class` joins a fixed piece to a changing one inside a single word,
/// the fixed piece: `"bg-"` in `f"bg-{tone}-100"`. Joining whole words,
/// `"rounded " + ("a" if x else "b")`, is fine.
fn assembled(class: &Expr) -> Option<String> {
    match class {
        Expr::Concat(parts) => {
            for pair in parts.windows(2) {
                match pair {
                    [Expr::Str(text), next] if !matches!(next, Expr::Str(_)) => {
                        if text.chars().last().is_some_and(|c| !c.is_whitespace()) {
                            return Some(text.split_whitespace().last().unwrap_or("").to_string());
                        }
                    }
                    [before, Expr::Str(text)] if !matches!(before, Expr::Str(_))
                        && text.chars().next().is_some_and(|c| !c.is_whitespace()) => {
                            return Some(text.split_whitespace().next().unwrap_or("").to_string());
                        }
                    _ => {}
                }
            }
            parts.iter().find_map(assembled)
        }
        Expr::Cond { then, otherwise, .. } => assembled(then).or_else(|| assembled(otherwise)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::warnings;
    use crate::analyse::analyse;

    fn warn(class: &str) -> Vec<String> {
        let source = format!(
            "@component\ndef App():\n    tone, set_tone = state(\"red\")\n    ok, set_ok = state(True)\n    return div(\"x\", className={class})\n"
        );
        let module = analyse(&source).expect("analyses");
        warnings(&module).into_iter().map(|w| w.report(&source, "app.py")).collect()
    }

    #[test]
    fn pieces_of_one_class_name_are_reported() {
        let found = warn(r#"f"rounded bg-{tone}-100""#);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("warning: app.py:5: a class name in `App` is put together from pieces (`bg-`...)"), "{found:?}");
        assert_eq!(warn(r#""text-" + tone"#).len(), 1);
        assert_eq!(warn(r#"tone + "-500""#).len(), 1);
    }

    #[test]
    fn whole_class_names_are_fine() {
        assert!(warn(r#""rounded bg-red-100""#).is_empty());
        assert!(warn(r#""rounded " + ("bg-green-100" if ok else "bg-red-100")"#).is_empty());
        assert!(warn(r#"("bg-green-100" if ok else "bg-red-100") + " rounded""#).is_empty());
        assert!(warn(r#"f"rounded {tone}""#).is_empty(), "a whole word from state is a whole class");
    }
}
