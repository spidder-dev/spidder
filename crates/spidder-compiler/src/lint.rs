//! Warnings: code that compiles and runs, but probably not as meant.
//!
//! - **A class name put together from pieces.** A production build asks
//!   Tailwind for the CSS of every class name it can find in the code, and it
//!   finds them by reading text: `"bg-green-100"` is found, but a name put
//!   together while the app runs, `f"bg-{tone}-100"`, never appears whole, so
//!   its CSS is missing. It works in `spidder dev` (whose Tailwind runs in the
//!   browser) and then looks wrong in production, which is the worst way to
//!   find out.
//! - **An image without `alt=`.** Someone who can't see it hears nothing
//!   useful: a screen reader reads the file's name, or nothing. A warning,
//!   not an error, so apps built before it keep building.
//! - **`autoplay=` with sound.** Browsers don't start a video or an audio
//!   with sound before someone has clicked on the page, so it sits still.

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
        Node::Element { at, tag, class_name, attrs, children, .. } => {
            media(component, *at, tag, attrs, found);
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

/// Whether an element has `name=`, set to anything but `None` or `False`.
fn has(attrs: &[(String, Expr)], name: &str) -> bool {
    attrs.iter().any(|(attr, value)| attr == name && !matches!(value, Expr::None | Expr::Bool(false)))
}

/// An image without words for those who can't see it, and a video or an
/// audio set to start with sound, which browsers won't do.
fn media(component: &ComponentIR, at: u32, tag: &str, attrs: &[(String, Expr)], found: &mut Vec<Warning>) {
    let named = |attr: &str| attrs.iter().any(|(name, _)| name == attr);
    // `alt=""` is right for an image that is only decoration: a screen
    // reader skips it. Only no `alt` at all is warned about.
    if tag == "img" && !named("alt") {
        found.push(Warning {
            at,
            code: "missing-alt",
            message: format!(
                "an `img` in `{}` has no `alt=`, so someone who can't see it doesn't know what it \
                 shows. Say what it shows, e.g. `alt=\"A red bicycle\"`, or write `alt=\"\"` if it \
                 is only decoration, so a screen reader skips it",
                component.name
            ),
        });
    }
    if tag == "area" && named("href") && !named("alt") {
        found.push(Warning {
            at,
            code: "missing-alt",
            message: format!(
                "an `area` in `{}` has no `alt=`, so someone who can't see the image doesn't know \
                 where its link goes. Say where, e.g. `alt=\"Contact us\"`",
                component.name
            ),
        });
    }
    if matches!(tag, "video" | "audio") && has(attrs, "autoplay") && !has(attrs, "muted") {
        let instead = if tag == "video" { "Add `muted=True`, or start it" } else { "Start it" };
        found.push(Warning {
            at,
            code: "autoplay-with-sound",
            message: format!(
                "a `{tag}` in `{}` has `autoplay=` and sound, and browsers don't start a {tag} with \
                 sound before someone has clicked on the page, so it won't play. {instead} from a \
                 button",
                component.name
            ),
        });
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
                        if text.chars().last().is_some_and(|c| !c.is_whitespace()) && !spaced(next, Edge::Start) {
                            return Some(text.split_whitespace().last().unwrap_or("").to_string());
                        }
                    }
                    [before, Expr::Str(text)] if !matches!(before, Expr::Str(_))
                        && text.chars().next().is_some_and(|c| !c.is_whitespace())
                        && !spaced(before, Edge::End) => {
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

#[derive(Clone, Copy)]
enum Edge {
    Start,
    End,
}

/// Whether every text `part` can give is empty or has a space at `edge`, so
/// nothing joins onto a name beside it: `("" if field else " border-b")`.
fn spaced(part: &Expr, edge: Edge) -> bool {
    match part {
        Expr::Str(text) => match edge {
            Edge::Start => text.chars().next().is_none_or(char::is_whitespace),
            Edge::End => text.chars().last().is_none_or(char::is_whitespace),
        },
        Expr::Cond { then, otherwise, .. } => spaced(then, edge) && spaced(otherwise, edge),
        Expr::Concat(parts) => match edge {
            Edge::Start => parts.first().is_some_and(|first| spaced(first, edge)),
            Edge::End => parts.last().is_some_and(|last| spaced(last, edge)),
        },
        _ => false,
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
    fn a_space_inside_a_conditional_keeps_names_whole() {
        assert_eq!(warn(r#""flex items-center" + ("" if ok else " border-b")"#), Vec::<String>::new());
        assert_eq!(warn(r#"("ml-1 " if ok else "ml-auto ") + "shrink-0""#), Vec::<String>::new());
        // One branch that joins is still reported.
        let found = warn(r#""flex items-center" + ("" if ok else "-b")"#);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("(`items-center`...)"), "{found:?}");
        assert_eq!(warn(r#"("ml-1" if ok else "ml-auto ") + "shrink-0""#).len(), 1);
    }

    /// The warnings for a component whose view is `view`, by code.
    fn codes(view: &str) -> Vec<String> {
        let source = format!("@component\ndef App(src: str):\n    playing, set_playing = state(False)\n    return div({view})\n");
        let module = analyse(&source).expect("analyses");
        warnings(&module).into_iter().map(|w| format!("{}: {}", w.code, w.report(&source, "app.py"))).collect()
    }

    #[test]
    fn an_image_without_alt_is_reported() {
        let found = codes(r#"img(src=src)"#);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("missing-alt: warning: app.py:4: an `img` in `App` has no `alt=`"), "{found:?}");
        assert!(found[0].contains("write `alt=\"\"` if it is only decoration"), "{found:?}");
        // An area that links somewhere says where; one without a link is only a shape.
        assert!(codes(r#"map_(area(shape="rect", coords="0,0,10,10", href="/a"), name="m")"#)[0].starts_with("missing-alt: warning: app.py:4: an `area` in `App`"));
        assert!(codes(r#"map_(area(shape="rect", coords="0,0,10,10"), name="m")"#).is_empty());
    }

    #[test]
    fn alt_of_any_kind_is_fine() {
        assert!(codes(r#"img(src=src, alt="A red bicycle")"#).is_empty());
        assert!(codes(r#"img(src=src, alt="")"#).is_empty(), "alt=\"\" is right for decoration");
        assert!(codes(r#"img(src=src, alt=src)"#).is_empty());
        assert!(codes(r#"map_(area(shape="rect", coords="0,0,10,10", href="/a", alt="Home"), name="m")"#).is_empty());
    }

    #[test]
    fn autoplay_with_sound_is_reported() {
        let found = codes(r#"video(src=src, autoplay=True)"#);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("autoplay-with-sound: warning: app.py:4: a `video` in `App` has `autoplay=` and sound"), "{found:?}");
        assert!(found[0].ends_with("Add `muted=True`, or start it from a button"), "{found:?}");
        let found = codes(r#"audio(src=src, autoplay=True, muted=False)"#);
        assert!(found[0].ends_with("so it won't play. Start it from a button"), "{found:?}");
        assert!(codes(r#"video(src=src, autoplay=True, muted=True, loop=True)"#).is_empty());
        assert!(codes(r#"video(src=src, autoplay=playing, muted=playing)"#).is_empty());
        assert!(codes(r#"video(src=src, autoplay=False)"#).is_empty());
        assert!(codes(r#"video(src=src, controls=True)"#).is_empty());
    }

    #[test]
    fn whole_class_names_are_fine() {
        assert!(warn(r#""rounded bg-red-100""#).is_empty());
        assert!(warn(r#""rounded " + ("bg-green-100" if ok else "bg-red-100")"#).is_empty());
        assert!(warn(r#"("bg-green-100" if ok else "bg-red-100") + " rounded""#).is_empty());
        assert!(warn(r#"f"rounded {tone}""#).is_empty(), "a whole word from state is a whole class");
    }
}
