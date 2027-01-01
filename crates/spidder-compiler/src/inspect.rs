//! What each element on the page `spidder dev` serves is, for a developer
//! who asks the page itself: which line of Python makes it, what changes it,
//! and which buttons do.
//!
//! The elements know their place (`__rt.placeOf`): the file and the byte
//! offset that makes them, and the call that made the component they are in.
//! [`inspect`] describes every such place, so what the page shows is looked
//! up here rather than worked out in the browser. It reads the same
//! `ComponentIR` the code generator does, as `explain` does.
//!
//! Only the project's own files are described. An element spidder.ui makes
//! belongs to the call in the project that its component came from.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};

use crate::explain::{name_in_targets, python_name, reads};
use crate::ir::{
    Action, Arg, Builder, Callback, Choice, ComponentIR, Definition, Expr, LifecycleKind, Node, Origin, PropRole, Send,
    Signal, Statement,
};
use crate::project::{Module, Project};

/// Every place in the project's own files, as one line of JSON:
///
/// ```text
/// {"version":1,"files":{"app.py":{
///   "link",                                opens {line} and {column} in the editor
///   "places":{"250":{"line","column","component",
///     "element":"div"                      or, for a component that is called,
///     "calls":{"name","file"}              its file null in spidder.ui, or
///     "router":true
///     "parts":[{"part","reads"}],          what is written again, and why
///     "events":[{"event","sets","calls","goes","theme"}],
///     "shown":[{"line","column","reads","when"}],
///     "scope":[{"name","kind","reads"|"by","line","column"}]}},
///   "components":{"Cart":{"line","column",
///     "values":{"count":{"name","kind","line","column","reads","url","set_by"}},
///     "callbacks":{"on_delete":[...]}}},
///   "shared":{"cart":{"line","column","set_by"}}}}}
/// ```
///
/// A place is known by its byte offset, as `__rt.placeOf` gives it. `part`
/// is `text`, `class`, an attribute or a prop, `inside` for a conditional
/// and `rows` for a list. What is read or set is a name among the place's
/// `scope`, innermost last, then its component's `values`; or
/// `{"shared","file"}` for shared state, or `{"page":"theme"}`. A part that
/// isn't listed never changes. `set_by` and `callbacks` hold who sets a value
/// and who calls a callback prop: `{"file","at","event","line","column"}` for a place,
/// `{"file","runs","line","column"}` for `every`, `after`, `mount` and
/// `cleanup`. What a request sets once it is answered counts as set by what
/// sends it.
///
/// `editor` is a link that opens a line in the developer's editor, as
/// `vscode://file{file}:{line}:{column}`. A file's `link` is that with the
/// file filled in.
pub fn inspect(project: &Project, editor: &str) -> String {
    let mut causes = Causes::default();
    let lines: Vec<Lines> = project.modules.iter().map(|module| Lines::new(&module.source)).collect();
    let mut files: Vec<(usize, Map<String, Value>)> = Vec::new();
    for (index, module) in project.modules.iter().enumerate().filter(|(_, module)| !module.library) {
        let mut places = Map::new();
        for component in &module.analysis.ir.components {
            let mut walk = Walk::new(&project.modules, &lines[index], index, component, &mut causes);
            walk.lifecycle();
            walk.node(&component.root, &Context::default());
            places.extend(walk.places.into_iter().map(|(at, place)| (at.to_string(), place.json())));
        }
        let mut file = Map::new();
        let path = std::path::absolute(&module.path).unwrap_or_else(|_| module.path.clone()).display().to_string();
        file.insert("link".into(), json!(link(editor, &if cfg!(windows) { path.replace('\\', "/") } else { path })));
        file.insert("places".into(), Value::Object(places));
        files.push((index, file));
    }
    // Who sets each value is known once every file has been walked: shared
    // state is set from anywhere.
    let mut out = Map::new();
    for (index, mut file) in files {
        let module = &project.modules[index];
        let components = module.analysis.ir.components.iter().map(|component| {
            let walk = Walk::new(&project.modules, &lines[index], index, component, &mut causes);
            (component.name.clone(), walk.values())
        });
        file.insert("components".into(), Value::Object(components.collect()));
        let shared = module.analysis.ir.definitions.iter().filter_map(|definition| match definition {
            Definition::SharedValue { name, at, .. } => {
                let (line, column) = lines[index].place(*at);
                let set_by = causes.of(&Target::shared(index, name));
                Some((name.clone(), json!({"line": line, "column": column, "set_by": set_by})))
            }
            _ => None,
        });
        file.insert("shared".into(), Value::Object(shared.collect()));
        out.insert(module.file(), Value::Object(file));
    }
    json!({"version": 1, "files": out}).to_string()
}

/// `editor` with the file at `path`, `/home/ada/app.py` or `C:/app.py`,
/// filled in as a URL has it.
fn link(editor: &str, path: &str) -> String {
    let mut file = String::new();
    for (at, byte) in path.bytes().enumerate() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => file.push(byte.into()),
            // `C:` stays as it is written.
            b':' if at == 1 && !path.starts_with('/') => file.push(':'),
            _ => file.push_str(&format!("%{byte:02X}")),
        }
    }
    let before = editor.split("{file}").next().unwrap_or_default();
    // In a URL's path a file starts with a slash, `C:` too. One is written
    // before it in `vscode://file/{file}`, but not in `file://{file}`.
    let bare = file.strip_prefix('/').unwrap_or(&file);
    let file = match before {
        query if query.ends_with('=') => file,
        path if path.ends_with('/') && !path.ends_with("//") => bare.to_string(),
        _ => format!("/{bare}"),
    };
    editor.replace("{file}", &file)
}

/// Something an event changes or calls: a component's value or callback
/// prop, or, with no component, a file's shared state.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Target {
    file: usize,
    component: Option<String>,
    name: String,
}

impl Target {
    fn shared(file: usize, name: &str) -> Self {
        Self { file, component: None, name: name.to_string() }
    }
}

/// Who changes, or calls, what.
#[derive(Default)]
struct Causes(BTreeMap<Target, Vec<Value>>);

impl Causes {
    fn add(&mut self, target: Target, cause: &Value) {
        let known = self.0.entry(target).or_default();
        if !known.contains(cause) {
            known.push(cause.clone());
        }
    }

    fn of(&self, target: &Target) -> Value {
        json!(self.0.get(target).cloned().unwrap_or_default())
    }
}

/// What running a handler does.
#[derive(Default)]
struct Effects {
    sets: Vec<Target>,
    /// The component's callback props it calls.
    calls: Vec<String>,
    /// `navigate(...)`: the page's address changes.
    goes: bool,
    theme: bool,
}

impl Effects {
    fn set(&mut self, target: Target) {
        if !self.sets.contains(&target) {
            self.sets.push(target);
        }
    }

    fn none(&self) -> bool {
        self.sets.is_empty() && self.calls.is_empty() && !self.goes && !self.theme
    }
}

/// A place on its way to being JSON.
struct Place {
    fields: Map<String, Value>,
    parts: Vec<Value>,
    events: Vec<Value>,
}

impl Place {
    fn json(mut self) -> Value {
        self.fields.insert("parts".into(), json!(self.parts));
        self.fields.insert("events".into(), json!(self.events));
        Value::Object(self.fields)
    }
}

/// What surrounds the node being walked.
#[derive(Clone, Default)]
struct Context {
    /// The element, or the component's call, that the node is directly in.
    inside: Option<u32>,
    /// Rows and builders' parameters: the name each is read by, and its JSON.
    scope: Vec<(String, Value)>,
    /// The conditions it is on the page under.
    shown: Vec<Value>,
}

/// Where a file's lines start, so a place is found without counting from the
/// top each time.
struct Lines<'a> {
    source: &'a str,
    starts: Vec<usize>,
}

impl<'a> Lines<'a> {
    fn new(source: &'a str) -> Self {
        Self { source, starts: crate::sourcemap::line_starts(source) }
    }

    /// The 1-based line and column, in characters, of a byte offset, as
    /// `error::line_col` gives it.
    fn place(&self, at: u32) -> (usize, usize) {
        let at = (at as usize).min(self.source.len());
        let line = self.starts.partition_point(|start| *start <= at);
        let before = self.source.get(self.starts[line - 1]..at).unwrap_or_default();
        (line, before.chars().count() + 1)
    }
}

struct Walk<'a> {
    modules: &'a [Module],
    lines: &'a Lines<'a>,
    /// The file walked, among `modules`.
    index: usize,
    component: &'a ComponentIR,
    places: BTreeMap<u32, Place>,
    causes: &'a mut Causes,
}

impl<'a> Walk<'a> {
    fn new(modules: &'a [Module], lines: &'a Lines, index: usize, component: &'a ComponentIR, causes: &'a mut Causes) -> Self {
        Self { modules, lines, index, component, places: BTreeMap::new(), causes }
    }

    fn line(&self, at: u32) -> (usize, usize) {
        self.lines.place(at)
    }

    /// The component's own signal of this name. A name shared state has too
    /// is the component's own, as in Python.
    fn signal(&self, name: &str) -> Option<&Signal> {
        self.component.signals.iter().find(|signal| signal.origin != Origin::Shared && signal.name == name)
    }

    fn own(&self, name: &str) -> Target {
        Target { file: self.index, component: Some(self.component.name.clone()), name: name.to_string() }
    }

    /// What `expr` reads, as the page looks it up.
    fn reads(&self, expr: &Expr, context: &Context) -> Vec<Value> {
        reads(self.component, expr)
            .into_iter()
            .filter_map(|name| {
                let near = context.scope.iter().any(|(known, _)| *known == name);
                if near || self.signal(&name).is_some() || self.component.props.iter().any(|prop| prop.name == name) {
                    return Some(json!(name));
                }
                match defined(self.modules, self.index, &name) {
                    Some((file, Definition::SharedValue { name, .. })) => Some(self.shared(file, name)),
                    _ => (name == "theme").then(|| json!({"page": "theme"})),
                }
            })
            .collect()
    }

    fn shared(&self, file: usize, name: &str) -> Value {
        json!({"shared": name, "file": self.modules[file].file()})
    }

    /// `part` of the element or component the context is in is written
    /// again when what `expr` reads changes.
    fn part(&mut self, part: &str, expr: &Expr, context: &Context) {
        let reads = self.reads(expr, context);
        if let Some(place) = context.inside.and_then(|at| self.places.get_mut(&at)).filter(|_| !reads.is_empty()) {
            place.parts.push(json!({"part": part, "reads": reads}));
        }
    }

    /// The place `at`, which the walk is about to go inside.
    fn place(&mut self, at: u32, kind: &str, is: Value, context: &Context) -> Context {
        let (line, column) = self.line(at);
        let mut fields = Map::new();
        fields.insert("line".into(), json!(line));
        fields.insert("column".into(), json!(column));
        fields.insert("component".into(), json!(self.component.name));
        fields.insert(kind.into(), is);
        fields.insert("shown".into(), json!(context.shown));
        fields.insert("scope".into(), json!(context.scope.iter().map(|(_, value)| value).collect::<Vec<_>>()));
        self.places.insert(at, Place { fields, parts: Vec::new(), events: Vec::new() });
        Context { inside: Some(at), ..context.clone() }
    }

    /// `callback` runs on `event` at the place `at`.
    fn event(&mut self, at: u32, event: &str, effects: &Effects) {
        let (line, column) = self.line(at);
        let cause = json!({
            "file": self.modules[self.index].file(), "at": at, "event": event, "line": line, "column": column,
        });
        self.caused(&cause, effects);
        let sets: Vec<Value> = effects
            .sets
            .iter()
            .map(|target| if target.component.is_some() { json!(target.name) } else { self.shared(target.file, &target.name) })
            .collect();
        if let Some(place) = self.places.get_mut(&at) {
            place.events.push(json!({
                "event": event, "sets": sets, "calls": effects.calls, "goes": effects.goes, "theme": effects.theme,
            }));
        }
    }

    fn caused(&mut self, cause: &Value, effects: &Effects) {
        for target in &effects.sets {
            self.causes.add(target.clone(), cause);
        }
        for prop in &effects.calls {
            self.causes.add(self.own(prop), cause);
        }
    }

    /// What runs with no one pressing anything.
    fn lifecycle(&mut self) {
        for item in &self.component.lifecycle {
            let runs = match item.kind {
                LifecycleKind::Mount => "mount",
                LifecycleKind::Cleanup => "cleanup",
                LifecycleKind::Every(_) => "every",
                LifecycleKind::After(_) => "after",
            };
            let mut effects = Effects::default();
            self.action(&item.action, &mut effects, &mut Vec::new());
            let (line, column) = self.line(item.at);
            let cause = json!({"file": self.modules[self.index].file(), "runs": runs, "line": line, "column": column});
            self.caused(&cause, &effects);
        }
    }

    fn node(&mut self, node: &Node, context: &Context) {
        match node {
            Node::Element { at, tag, class_name, attrs, handlers, uses, children } => {
                let inner = self.place(*at, "element", json!(tag), context);
                if let Some(class) = class_name {
                    self.part("class", class, &inner);
                }
                for (name, value) in attrs {
                    self.part(name, value, &inner);
                }
                for given in uses {
                    self.part("use", &given.body, &inner);
                    let effects = self.held(&given.body);
                    if !effects.none() {
                        self.event(*at, "use", &effects);
                    }
                }
                for handler in handlers {
                    let effects = self.effects(&handler.callback);
                    self.event(*at, &handler.event, &effects);
                }
                for child in children {
                    self.node(child, &inner);
                }
            }

            Node::Text(expr) => self.part("text", expr, context),

            Node::Show { at, test, then, otherwise } => {
                self.part("inside", test, context);
                let reads = self.reads(test, context);
                let (line, column) = self.line(*at);
                for (branch, when) in [(then, true), (otherwise, false)] {
                    if let Some(node) = branch {
                        let mut inner = context.clone();
                        inner.shown.push(json!({"line": line, "column": column, "reads": reads, "when": when}));
                        self.node(node, &inner);
                    }
                }
            }

            Node::Each { at, source, var, unpack, row, .. } => {
                self.part("rows", source, context);
                let (line, column) = self.line(*at);
                // Read by one name, whatever names the loop unpacks it into.
                let name = if unpack.is_empty() { var.clone() } else { unpack.join(", ") };
                let reads = self.reads(source, context);
                let mut inner = context.clone();
                inner.scope.push((
                    var.clone(),
                    json!({"key": var, "name": name, "kind": "row", "reads": reads, "line": line, "column": column}),
                ));
                self.node(row, &inner);
            }

            Node::Component { at, name, args } => {
                let called = match defined_component(self.modules, self.index, name) {
                    Some((file, component)) => {
                        let module = &self.modules[file];
                        json!({"name": component, "file": (!module.library).then(|| module.file())})
                    }
                    None => json!({"name": name, "file": null}),
                };
                let inner = self.place(*at, "calls", called, context);
                for (prop, arg) in args {
                    match arg {
                        Arg::Value(expr) => {
                            self.part(prop, expr, &inner);
                            // A function kept in a list or a dict it is given.
                            let effects = self.held(expr);
                            if !effects.none() {
                                self.event(*at, prop, &effects);
                            }
                        }
                        Arg::Callback(callback) => {
                            let effects = self.effects(callback);
                            self.event(*at, prop, &effects);
                        }
                        Arg::Children(nodes) => {
                            for node in nodes {
                                self.node(node, &inner);
                            }
                        }
                        Arg::Builder(Builder::Lambda { params, choice }) => {
                            let (line, column) = self.line(*at);
                            let mut built = inner.clone();
                            for param in params {
                                built.scope.push((
                                    param.clone(),
                                    json!({"key": param, "name": param, "kind": "given", "by": name, "line": line, "column": column}),
                                ));
                            }
                            self.choice(choice, &built);
                        }
                        Arg::Builder(Builder::Forward(_)) => {}
                    }
                }
            }

            Node::Pick { fallback, .. } => {
                if let Some(node) = fallback {
                    self.node(node, context);
                }
            }

            // The caller's elements, described where the caller makes them.
            Node::Slot(_) => {}

            Node::Router { at, .. } => {
                self.place(*at, "router", json!(true), context);
            }
        }
    }

    /// What a builder lambda may build, each under the tests that choose it.
    fn choice(&mut self, choice: &Choice, context: &Context) {
        match choice {
            Choice::Nothing => {}
            Choice::Build(node) => self.node(node, context),
            Choice::When { test, then, otherwise } => {
                let reads = self.reads(test, context);
                let (line, column) = context.inside.map_or((0, 0), |at| self.line(at));
                for (branch, when) in [(then, true), (otherwise, false)] {
                    let mut inner = context.clone();
                    inner.shown.push(json!({"line": line, "column": column, "reads": reads, "when": when}));
                    self.choice(branch, &inner);
                }
            }
            Choice::Given { otherwise, .. } => self.choice(otherwise, context),
        }
    }

    fn effects(&self, callback: &Callback) -> Effects {
        let mut effects = Effects::default();
        self.callback(callback, &mut effects, &mut Vec::new());
        effects
    }

    /// What the functions held in `expr`, for something else to call, do.
    fn held(&self, expr: &Expr) -> Effects {
        let mut effects = Effects::default();
        self.expr(expr, &mut effects, &mut Vec::new());
        effects
    }

    /// `seen` holds the component's functions followed so far, so one that
    /// calls itself ends.
    fn callback(&self, callback: &Callback, effects: &mut Effects, seen: &mut Vec<String>) {
        match callback {
            Callback::Lambda { action, .. } => self.action(action, effects, seen),
            Callback::Forward(name) => self.call(name, effects, seen),
        }
    }

    fn action(&self, action: &Action, effects: &mut Effects, seen: &mut Vec<String>) {
        for value in action.exprs() {
            self.expr(value, effects, seen);
        }
        match action {
            Action::Set { setter, .. } => self.set(setter, effects),
            Action::Call { callback, .. } => self.call(callback, effects, seen),
            Action::Sequence(actions) => {
                for action in actions {
                    self.action(action, effects, seen);
                }
            }
            Action::If { then, otherwise, .. } => {
                self.action(then, effects, seen);
                if let Some(otherwise) = otherwise {
                    self.action(otherwise, effects, seen);
                }
            }
            Action::Cancel { function } => {
                if let Some(send) = self.component.sends.iter().find(|send| send.function == *function) {
                    effects.set(self.own(&send.pending));
                }
            }
            Action::Navigate { .. } => effects.goes = true,
            Action::SetTheme { .. } => effects.theme = true,
            Action::Focus { .. } => {}
        }
    }

    /// `set_count(...)`: the component's own setter, or shared state's.
    fn set(&self, setter: &str, effects: &mut Effects) {
        let own = self.component.signals.iter().find(|signal| signal.origin != Origin::Shared && signal.setter == setter);
        if let Some(signal) = own {
            effects.set(self.own(&signal.name));
        } else if let Some((file, Definition::SharedSetter { value, .. })) = defined(self.modules, self.index, setter) {
            effects.set(Target::shared(file, value));
        }
    }

    /// A call by name: a function of the component's, one that sends a
    /// request or fetches again, or a callback prop.
    fn call(&self, name: &str, effects: &mut Effects, seen: &mut Vec<String>) {
        if let Some(function) = self.component.functions.iter().find(|function| function.name == name) {
            if !seen.iter().any(|known| known == name) {
                seen.push(name.to_string());
                self.statements(&function.body, effects, seen);
            }
        } else if let Some(send) = self.component.sends.iter().find(|send| send.function == name) {
            self.sends(send, effects, seen);
        } else if let Some(clipboard) = self.component.clipboards.iter().find(|clipboard| clipboard.function == name) {
            effects.set(self.own(&clipboard.copied));
            effects.set(self.own(&clipboard.error));
        } else if let Some(fetch) = self.component.fetches.iter().find(|fetch| fetch.reload.as_deref() == Some(name)) {
            for value in [&fetch.data, &fetch.loading, &fetch.error] {
                effects.set(self.own(value));
            }
        } else if self.component.props.iter().any(|prop| prop.name == name && prop.role == PropRole::Callback) {
            if !effects.calls.iter().any(|known| known == name) {
                effects.calls.push(name.to_string());
            }
        } else {
            // A setter passed on by its name: `on_change=set_text`.
            self.set(name, effects);
        }
    }

    /// Sending a request sets what follows it, and what `then=` and
    /// `optimistic=` set.
    fn sends(&self, send: &Send, effects: &mut Effects, seen: &mut Vec<String>) {
        if seen.contains(&send.function) {
            return;
        }
        seen.push(send.function.clone());
        for value in [Some(&send.pending), Some(&send.error), send.result.as_ref(), send.progress.as_ref()].into_iter().flatten() {
            effects.set(self.own(value));
        }
        for callback in [&send.then, &send.optimistic].into_iter().flatten() {
            self.callback(callback, effects, seen);
        }
    }

    fn statements(&self, statements: &[Statement], effects: &mut Effects, seen: &mut Vec<String>) {
        for statement in statements {
            if let Statement::Action(action) = statement {
                self.action(action, effects, seen);
            }
            let mut own = Vec::new();
            statement.own_exprs(&mut own);
            for value in own {
                self.expr(value, effects, seen);
            }
            for block in statement.blocks() {
                self.statements(block, effects, seen);
            }
            if let Statement::Function { body, .. } = statement {
                self.statements(body, effects, seen);
            }
        }
    }

    /// The functions an expression calls, or holds for something to call.
    fn expr(&self, expr: &Expr, effects: &mut Effects, seen: &mut Vec<String>) {
        match expr {
            Expr::Handler(callback) => self.callback(callback, effects, seen),
            Expr::Own { name, .. } => self.call(name, effects, seen),
            _ => {}
        }
        for child in expr.children() {
            self.expr(child, effects, seen);
        }
    }

    /// The component's values and callback props, and who changes them.
    fn values(&self) -> Value {
        let (line, column) = self.line(self.component.at);
        let context = Context::default();
        let mut values = Map::new();
        for prop in self.component.props.iter().filter(|prop| prop.role == PropRole::Value) {
            values.insert(prop.name.clone(), json!({"name": prop.name, "kind": "prop", "line": line, "column": column}));
        }
        for signal in &self.component.signals {
            // A block's results together: read through the values it sets.
            if signal.origin == Origin::Shared || signal.name.starts_with('$') {
                continue;
            }
            let name = python_name(&signal.name);
            let (line, column) = self.line(name_in_targets(&self.modules[self.index].source, signal.at, name));
            let mut value = json!({"name": name, "line": line, "column": column});
            let mut read = Vec::new();
            let kind = match signal.origin {
                Origin::State => "state",
                Origin::Computed => {
                    read = self.reads(&signal.initial, &context);
                    "computed"
                }
                Origin::Fetch => {
                    let of = |fetch: &&crate::ir::Fetch| [&fetch.data, &fetch.loading, &fetch.error].contains(&&signal.name);
                    if let Some(fetch) = self.component.fetches.iter().find(of) {
                        for expr in std::iter::once(&fetch.url).chain(&fetch.options.headers) {
                            for name in self.reads(expr, &context) {
                                if !read.contains(&name) {
                                    read.push(name);
                                }
                            }
                        }
                        if let Expr::Str(url) = &fetch.url {
                            value["url"] = json!(url);
                        }
                    }
                    "fetched"
                }
                Origin::Send => "sent",
                Origin::Clipboard => "copied",
                Origin::UrlPath | Origin::UrlQuery => "url",
                Origin::Shared => continue,
            };
            value["kind"] = json!(kind);
            value["reads"] = json!(read);
            value["set_by"] = self.causes.of(&self.own(&signal.name));
            values.insert(signal.name.clone(), value);
        }
        let callbacks = self.component.props.iter().filter(|prop| prop.role == PropRole::Callback);
        let callbacks: Map<String, Value> =
            callbacks.map(|prop| (prop.name.clone(), self.causes.of(&self.own(&prop.name)))).collect();
        json!({"line": line, "column": column, "values": values, "callbacks": callbacks})
    }
}

/// What `name` is at the top of the file `index`: its own definition, or the
/// one an import leads to, and the file that has it.
fn defined<'m>(modules: &'m [Module], index: usize, name: &str) -> Option<(usize, &'m Definition)> {
    let module = &modules[index];
    match module.analysis.ir.definitions.iter().find(|definition| definition.name() == name) {
        Some(definition) => Some((index, definition)),
        None => imported(module, name).and_then(|(file, there)| defined(modules, file, there)),
    }
}

/// The component called `name` in the file `index`: the file that defines
/// it, and its name there.
fn defined_component<'m>(modules: &'m [Module], index: usize, name: &str) -> Option<(usize, &'m str)> {
    let module = &modules[index];
    match module.analysis.ir.component(name) {
        Some(component) => Some((index, &component.name)),
        None => imported(module, name).and_then(|(file, there)| defined_component(modules, file, there)),
    }
}

/// The file an import of `module` takes `name` from, and its name there.
fn imported<'m>(module: &'m Module, name: &str) -> Option<(usize, &'m str)> {
    module.analysis.ir.imports.iter().find_map(|import| {
        let (there, _) = import.names.iter().find(|(_, here)| here == name)?;
        let (_, file) = module.deps.iter().find(|(spec, _)| *spec == import.module)?;
        Some((*file, there.as_str()))
    })
}

#[cfg(test)]
mod tests {
    use super::{Lines, link};

    #[test]
    fn a_place_is_the_one_an_error_would_name() {
        let source = "é = 1\n\n  b = \"ü\" + c\r\nlast";
        let lines = Lines::new(source);
        for at in (0..=source.len()).filter(|at| source.is_char_boundary(*at)) {
            assert_eq!(lines.place(at as u32), crate::error::line_col(source, at), "at {at}");
        }
    }

    #[test]
    fn a_link_has_the_file_as_its_editor_wants_it() {
        for (editor, unix, windows) in [
            ("vscode://file{file}:{line}", "vscode://file/a/b.py:{line}", "vscode://file/C:/a/b.py:{line}"),
            ("vscode://file/{file}:{line}", "vscode://file/a/b.py:{line}", "vscode://file/C:/a/b.py:{line}"),
            ("idea://open?file={file}&line={line}", "idea://open?file=/a/b.py&line={line}", "idea://open?file=C:/a/b.py&line={line}"),
            ("emacs://open?url=file://{file}", "emacs://open?url=file:///a/b.py", "emacs://open?url=file:///C:/a/b.py"),
        ] {
            assert_eq!(link(editor, "/a/b.py"), unix);
            assert_eq!(link(editor, "C:/a/b.py"), windows);
        }
        assert_eq!(link("vscode://vscode-remote/ssh-remote+box{file}", "/a/b.py"), "vscode://vscode-remote/ssh-remote+box/a/b.py");
    }

    #[test]
    fn a_file_s_name_is_only_ever_a_name_in_the_link() {
        assert_eq!(link("x://{file}", "/a b/é&line=9#{line}:1?.py"), "x:///a%20b/%C3%A9%26line%3D9%23%7Bline%7D%3A1%3F.py");
    }
}
