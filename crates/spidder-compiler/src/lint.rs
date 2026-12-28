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
//! - **A state read after its setter, in one handler.** It gives the new
//!   value, where a Python name would still hold the one from before: state
//!   is live, read as it is now. Code that means the old value, such as
//!   moving the focus by a removed row's index, silently gets the new one.
//!
//! Another is about the whole page: one that starts with a component which
//! was probably not meant (`project::start`).
//!
//! Four more need what the IR doesn't hold: a field that a `TypedDict`
//! doesn't have (`fields`), something a later version will take away
//! (`deprecated`), a class name that gives no style (`class_names`), and a
//! number or a date given for a `str` prop, which the analyser finds as it
//! checks the call (`analyse::component_call`).

use crate::ir::{Action, Arg, Callback, ComponentIR, Definition, Expr, ModuleIR, Node, Statement};

/// One warning, at a byte offset in the source.
#[derive(Debug, Clone, PartialEq)]
pub struct Warning {
    pub at: u32,
    /// How many bytes it is about, when that is not just the name or the
    /// string at `at`.
    pub len: Option<u32>,
    /// A stable name for the kind of warning, as `CompileError::code`.
    pub code: &'static str,
    pub message: String,
    /// What to write in place of what is at `at`, when that is one word.
    pub suggestion: Option<String>,
}

impl Warning {
    /// `file:line: warning: message`.
    pub fn report(&self, source: &str, filename: &str) -> String {
        let at = (self.at as usize).min(source.len());
        let line = source[..at].matches('\n').count() + 1;
        format!("warning: {filename}:{line}: {}", crate::error::plain(&self.message))
    }
}

/// Room for code a thousand levels deep, several times over.
const STACK: usize = 32 << 20;

/// What `look` finds, on a thread of its own with the stack it needs: code
/// that compiles must not fail for a warning. That goes for a mistake in
/// `look` as well, which in a release is printed, and the build goes on
/// with `nothing`.
pub(crate) fn apart<T: Send>(name: &str, nothing: impl FnOnce() -> T, look: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new().name(name.into()).stack_size(STACK);
        match thread.spawn_scoped(scope, look).map(|thread| thread.join()) {
            Ok(Ok(found)) => found,
            Ok(Err(panic)) if cfg!(debug_assertions) => std::panic::resume_unwind(panic),
            _ => nothing(),
        }
    })
}

/// Every warning for an analysed file.
pub fn warnings(module: &ModuleIR) -> Vec<Warning> {
    let mut found = Vec::new();
    for component in &module.components {
        let setters = setters(module, component);
        for function in &component.functions {
            let mut late = Late::new(component, &setters, format!("`{}`", function.name), function.at);
            late.statements(&function.body);
            found.extend(late.found);
        }
        node(component, &setters, &component.root, &mut found);
    }
    found
}

fn node(component: &ComponentIR, setters: &[(String, String)], node: &Node, found: &mut Vec<Warning>) {
    match node {
        Node::Element { at, tag, class_name, attrs, children, handlers, .. } => {
            media(component, *at, tag, attrs, found);
            for handler in handlers {
                lambda(component, setters, &handler.callback, found);
            }
            if let Some(class) = class_name
                && let Some(piece) = assembled(class)
            {
                found.push(Warning {
                    at: *at,
                    len: None,
                    code: "assembled-class-name",
                    message: format!(
                        "a class name in `{}` is put together from pieces (`{piece}`...), so \
                         Tailwind cannot find it and a production build will have no CSS \
                         for it. Write each class whole, e.g. \
                         `\"bg-green-100\" if ok else \"bg-red-100\"`",
                        component.name
                    ),
                    suggestion: None,
                });
            }
            for child in children {
                self::node(component, setters, child, found);
            }
        }
        Node::Show { then, otherwise, .. } => {
            for branch in then.iter().chain(otherwise.iter()) {
                self::node(component, setters, branch, found);
            }
        }
        Node::Each { row, .. } => self::node(component, setters, row, found),
        Node::Component { args, .. } => {
            for (_, arg) in args {
                if let Arg::Callback(callback) = arg {
                    lambda(component, setters, callback, found);
                }
                for child in arg.nodes() {
                    self::node(component, setters, child, found);
                }
            }
        }
        Node::Pick { fallback, .. } => {
            for child in fallback.iter() {
                self::node(component, setters, child, found);
            }
        }
        Node::Text(_) | Node::Slot(_) | Node::Router { .. } => {}
    }
}

/// Each setter a component can call, with the state it sets: its own, and
/// the file's shared state.
fn setters(module: &ModuleIR, component: &ComponentIR) -> Vec<(String, String)> {
    let own = component.signals.iter().filter(|signal| !signal.setter.is_empty()).map(|signal| (signal.setter.clone(), signal.name.clone()));
    let shared = module.definitions.iter().filter_map(|definition| match definition {
        Definition::SharedSetter { name, value } => Some((name.clone(), value.clone())),
        _ => None,
    });
    own.chain(shared).collect()
}

/// A lambda handler in the view, `lambda: (set_count(count + 1), ...)`.
fn lambda(component: &ComponentIR, setters: &[(String, String)], callback: &Callback, found: &mut Vec<Warning>) {
    if let Callback::Lambda { action, at, .. } = callback {
        let mut late = Late::new(component, setters, "a handler".into(), *at);
        late.action(action);
        found.extend(late.found);
    }
}

/// A state set, by `setter`, through `via`: the setter itself, or a
/// function of the component's that calls it.
#[derive(Clone, PartialEq)]
struct Set {
    state: String,
    setter: String,
    via: String,
}

/// Reads of a state after its setter was called, walking one handler in
/// the order it runs.
struct Late<'a> {
    component: &'a ComponentIR,
    setters: &'a [(String, String)],
    /// The handler, as the warning names it.
    who: String,
    /// Where the statement being walked is.
    at: u32,
    /// The states whose setter may have been called by now: each with its
    /// setter, and what the handler called that called it.
    set: Vec<Set>,
    warned: Vec<String>,
    found: Vec<Warning>,
    /// The component's functions being followed, so recursion stops.
    calls: Vec<String>,
}

impl<'a> Late<'a> {
    fn new(component: &'a ComponentIR, setters: &'a [(String, String)], who: String, at: u32) -> Self {
        Late { component, setters, who, at, set: Vec::new(), warned: Vec::new(), found: Vec::new(), calls: Vec::new() }
    }

    fn statements(&mut self, statements: &[Statement]) {
        for statement in statements {
            self.statement(statement);
        }
    }

    fn statement(&mut self, statement: &Statement) {
        match statement {
            Statement::Mark(at) | Statement::At(at) => self.at = *at,
            Statement::Action(action) => self.action(action),
            // A function defined here reads when it is called.
            Statement::Function { .. } => {}
            Statement::If { test, then, otherwise } => {
                self.read(test);
                self.branches(|late| late.statements(then), |late| late.statements(otherwise));
            }
            // A loop's body runs again after what it set: walked twice.
            Statement::For { source, body, otherwise, .. } => {
                self.read(source);
                self.statements(body);
                self.statements(body);
                self.statements(otherwise);
            }
            // An `except` mostly runs for what failed before the setters
            // after it, so it starts from what was set before the `try`.
            Statement::Try { body, handlers, finally, otherwise, .. } => {
                let before = self.set.clone();
                self.statements(body);
                self.statements(otherwise);
                for handler in handlers {
                    let after = std::mem::replace(&mut self.set, before.clone());
                    self.statements(&handler.body);
                    for set in after {
                        if !self.set.iter().any(|known| known.state == set.state) {
                            self.set.push(set);
                        }
                    }
                }
                self.statements(finally);
            }
            Statement::While { test, body, otherwise, .. } => {
                self.read(test);
                self.statements(body);
                self.read(test);
                self.statements(body);
                self.statements(otherwise);
            }
            _ => {
                let mut exprs = Vec::new();
                statement.own_exprs(&mut exprs);
                for expr in exprs {
                    self.read(expr);
                }
                for block in statement.blocks() {
                    self.statements(block);
                }
            }
        }
    }

    fn action(&mut self, action: &Action) {
        match action {
            Action::Set { setter, arg } => {
                self.read(arg);
                if let Some((_, state)) = self.setters.iter().find(|(name, _)| name == setter)
                    && !self.set.iter().any(|set| &set.state == state)
                {
                    self.set.push(Set { state: state.clone(), setter: setter.clone(), via: setter.clone() });
                }
            }
            Action::Sequence(actions) => {
                for action in actions {
                    self.action(action);
                }
            }
            Action::If { test, then, otherwise } => {
                self.read(test);
                self.branches(|late| late.action(then), |late| {
                    if let Some(otherwise) = otherwise {
                        late.action(otherwise);
                    }
                });
            }
            Action::Call { callback, args } => {
                for arg in args {
                    self.read(arg);
                }
                self.follow(callback);
            }
            other => {
                for expr in other.exprs() {
                    self.read(expr);
                }
            }
        }
    }

    /// One of two branches runs: each starts from what was set before, and
    /// after them, what either set may have been.
    fn branches(&mut self, then: impl FnOnce(&mut Self), otherwise: impl FnOnce(&mut Self)) {
        let before = self.set.clone();
        then(self);
        let after_then = std::mem::replace(&mut self.set, before);
        otherwise(self);
        for set in after_then {
            if !self.set.iter().any(|known| known.state == set.state) {
                self.set.push(set);
            }
        }
    }

    fn read(&mut self, expr: &Expr) {
        if let Expr::SignalRead(name) = expr
            && !self.warned.contains(name)
            && let Some(Set { state, setter, via }) = self.set.iter().find(|set| &set.state == name)
        {
            let called = if via == setter { format!("`{setter}`") } else { format!("`{via}`, which calls `{setter}`") };
            self.found.push(Warning {
                at: self.at,
                len: None,
                code: "read-after-set",
                message: format!(
                    "{} in `{}` reads `{state}` after calling {called}, so it gets the new value: a state is \
                     read as it is now, not as it was when the handler started. If it means the value from \
                     before, keep that first: `was = {state}`, before calling `{via}`",
                    self.who, self.component.name
                ),
                suggestion: None,
            });
            self.warned.push(name.clone());
        }
        for child in expr.children() {
            self.read(child);
        }
        // Its arguments are worked out first, then it runs.
        if let Expr::Own { name, .. } = expr {
            self.follow(name);
        }
    }

    /// A call of one of the component's functions: what it sets, it may
    /// have set by the time it returns.
    fn follow(&mut self, name: &str) {
        if self.calls.iter().any(|call| call == name) {
            return;
        }
        let Some(function) = self.component.functions.iter().find(|function| function.name == name) else {
            return;
        };
        let mut inner = Late::new(self.component, self.setters, String::new(), function.at);
        inner.calls = self.calls.clone();
        inner.calls.push(name.to_string());
        inner.statements(&function.body);
        for set in inner.set {
            if !self.set.iter().any(|known| known.state == set.state) {
                self.set.push(Set { via: name.to_string(), ..set });
            }
        }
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
            len: None,
            code: "missing-alt",
            message: format!(
                "an `img` in `{}` has no `alt=`, so someone who can't see it doesn't know what it \
                 shows. Say what it shows, e.g. `alt=\"A red bicycle\"`, or write `alt=\"\"` if it \
                 is only decoration, so a screen reader skips it",
                component.name
            ),
            suggestion: None,
        });
    }
    if tag == "area" && named("href") && !named("alt") {
        found.push(Warning {
            at,
            len: None,
            code: "missing-alt",
            message: format!(
                "an `area` in `{}` has no `alt=`, so someone who can't see the image doesn't know \
                 where its link goes. Say where, e.g. `alt=\"Contact us\"`",
                component.name
            ),
            suggestion: None,
        });
    }
    if matches!(tag, "video" | "audio") && has(attrs, "autoplay") && !has(attrs, "muted") {
        let instead = if tag == "video" { "Add `muted=True`, or start it" } else { "Start it" };
        found.push(Warning {
            at,
            len: None,
            code: "autoplay-with-sound",
            message: format!(
                "a `{tag}` in `{}` has `autoplay=` and sound, and browsers don't start a {tag} with \
                 sound before someone has clicked on the page, so it won't play. {instead} from a \
                 button",
                component.name
            ),
            suggestion: None,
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
        // Strings beside each other: the plain one is part of the name too.
        assert_eq!(warn(r#""rounded bg-" f"{tone}""#).len(), 1);
        assert_eq!(warn(r#"f"{tone}" "-500""#).len(), 1);
        assert_eq!(warn(r#""rounded " f"{tone}" " p-2""#), Vec::<String>::new());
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

    /// The read-after-set warnings for a component with `body` before its
    /// view, each as `line: message`.
    fn late(body: &str) -> Vec<String> {
        let source = format!(
            "@component\ndef App():\n    count, set_count = state(0)\n    note, set_note = state(\"\")\n    rows, set_rows = state([1, 2])\n{body}\n    return div(p(note), button(\"Go\", on_click=go))\n"
        );
        let module = analyse(&source).unwrap_or_else(|err| panic!("{err:?}\n{source}"));
        warnings(&module)
            .into_iter()
            .filter(|w| w.code == "read-after-set")
            .map(|w| w.report(&source, "app.py").trim_start_matches("warning: app.py:").to_string())
            .collect()
    }

    #[test]
    fn a_state_read_after_its_setter_is_reported() {
        let found = late("    def go():\n        set_count(count + 1)\n        set_note(f\"count is {count}\")\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("8: `go` in `App` reads `count` after calling `set_count`, so it gets the new value"),
            "{found:?}"
        );
        assert!(found[0].ends_with("keep that first: `was = count`, before calling `set_count`"), "{found:?}");
        // Once per state, however often it is read.
        assert_eq!(late("    def go():\n        set_count(1)\n        set_note(str(count))\n        set_note(str(count))\n").len(), 1);
    }

    #[test]
    fn a_read_before_the_setter_is_fine() {
        assert!(late("    def go():\n        was = count\n        set_count(count + 1)\n        set_note(f\"was {was}\")\n").is_empty());
        // The setter's own argument is worked out before it sets.
        assert!(late("    def go():\n        set_count(count + 1)\n").is_empty());
        // Another state's setter changes nothing about `count`.
        assert!(late("    def go():\n        set_note(\"x\")\n        set_note(str(count))\n").is_empty());
    }

    #[test]
    fn only_a_branch_that_set_it_counts() {
        assert!(late("    def go():\n        if count > 1:\n            set_count(0)\n        else:\n            set_note(str(count))\n").is_empty());
        // After the `if`, either branch may have run.
        let found = late("    def go():\n        if count > 1:\n            set_count(0)\n        set_note(str(count))\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("9: "), "{found:?}");
    }

    #[test]
    fn a_loop_reads_what_its_last_turn_set() {
        let found = late("    def go():\n        for x in [1, 2]:\n            set_rows(rows + [x])\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("reads `rows` after calling `set_rows`"), "{found:?}");
    }

    #[test]
    fn an_except_runs_for_what_failed_before_the_setter() {
        let body = "    def go():\n        try:\n            n = int(note)\n            set_note(\"\")\n            set_count(n)\n        except ValueError:\n            set_note(f\"{note} isn't a number\")\n";
        assert!(late(body).is_empty(), "{:?}", late(body));
    }

    #[test]
    fn a_function_that_sets_it_counts_where_it_is_called() {
        let found = late("    def clear():\n        set_rows([])\n\n    def go():\n        clear()\n        set_note(str(len(rows)))\n");
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("`go` in `App` reads `rows` after calling `clear`, which calls `set_rows`"), "{found:?}");
        assert!(found[0].ends_with("before calling `clear`"), "{found:?}");
    }

    #[test]
    fn a_lambda_handler_is_walked_too() {
        let source = "@component\ndef App():\n    count, set_count = state(0)\n    note, set_note = state(\"\")\n    return button(\"Go\", on_click=lambda: (set_count(count + 1), set_note(str(count))))\n";
        let module = analyse(source).expect("analyses");
        let found: Vec<String> = warnings(&module).into_iter().map(|w| w.report(source, "app.py")).collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("warning: app.py:5: a handler in `App` reads `count` after calling `set_count`"), "{found:?}");
    }

    #[test]
    fn whole_class_names_are_fine() {
        assert!(warn(r#""rounded bg-red-100""#).is_empty());
        assert!(warn(r#""rounded " + ("bg-green-100" if ok else "bg-red-100")"#).is_empty());
        assert!(warn(r#"("bg-green-100" if ok else "bg-red-100") + " rounded""#).is_empty());
        assert!(warn(r#"f"rounded {tone}""#).is_empty(), "a whole word from state is a whole class");
    }
}
