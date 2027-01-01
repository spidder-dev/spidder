//! `spidderc explain` — show the wires the compiler built.
//!
//! A **live value** is anything that can change: a component's state, a
//! prop, or the item of a list row. A **wire** is the compiled link from a
//! live value to the one thing on the page it writes: a text node, a class,
//! an attribute, which branch of a conditional shows, the rows of a list, or
//! a child component's prop.
//!
//! The compiler decides every wire ahead of time, so this report is exact:
//! when a value changes, these writes happen and nothing else does. No
//! component is re-run, and nothing is compared. A framework that re-runs
//! components cannot print this, because it finds out what changed only by
//! re-running them.
//!
//! The report is read straight off the IR the code generator uses, so it
//! cannot drift from the code that actually runs.
//!
//! `spidder explain --json` gives the same report as one line of JSON, for
//! editors: see [`explain_module_json`].

use std::fmt::Write as _;

use crate::error::CompileError;
use crate::ir::{Arg, Builder, Callback, Choice, ComponentIR, Expr, ModuleIR, Node, PropRole, Statement};

/// Explain every component in `source`: its live values and their wires.
pub fn explain(source: &str, filename: &str) -> Result<String, CompileError> {
    let module = crate::analyse::analyse(source)?;
    Ok(explain_module(&module, source, filename))
}

/// Explain an analysed file, such as one loaded with the components it
/// imports from other files.
pub fn explain_module(module: &ModuleIR, source: &str, filename: &str) -> String {
    let mut out = format!("{filename}\n");
    let mut totals = Totals::default();

    for component in &module.components {
        let report = Explainer::new(source, component).run();
        totals.add(&report);
        out.push('\n');
        report.write(component, source, &mut out);
    }

    let _ = write!(
        out,
        "\n{components} {component_word} · {values} live {value_word} · {wires} {wire_word}\n\
         {built} built once and never written again.\n\
         When a value changes, only its wires are written. No component re-runs.\n",
        components = module.components.len(),
        component_word = plural(module.components.len(), "component", "components"),
        values = totals.values,
        value_word = plural(totals.values, "value", "values"),
        wires = totals.wires,
        wire_word = plural(totals.wires, "wire", "wires"),
        built = static_summary(totals.static_elements, totals.static_texts),
    );
    out
}

/// Explain every component in `source` as JSON: see [`explain_module_json`].
pub fn explain_json(source: &str, filename: &str) -> Result<String, CompileError> {
    let module = crate::analyse::analyse(source)?;
    Ok(explain_module_json(&module, source, filename))
}

/// The report as one line of JSON, for editors:
///
/// ```text
/// {"version":1,"file":"app.py","components":[{"name","line","column",
///   "values":[{"name","kind","detail","line","column","handler_reads",
///     "wires":[{"target","line","column","context"}]}],
///   "static_elements","static_texts"}],
///  "totals":{"components","values","wires","static_elements","static_texts"}}
/// ```
///
/// Lines are 1-based and columns count characters from 1, as in `spidder
/// check --json`. A place that has none (shared state, defined in another
/// file; text with no element around it) is `null`. `kind` is one of
/// `state`, `fetched`, `sent`, `computed`, `url`, `prop`, `row`, `given`,
/// `navigation` and `shared`; `detail` says whose a `row` or `given` value
/// is, and is `null` for the others. `context` is when a wire is written,
/// if that is limited: `"in each row"`.
pub fn explain_module_json(module: &ModuleIR, source: &str, filename: &str) -> String {
    use crate::check::json_string;
    let number = |n: usize| if n == 0 { "null".to_string() } else { n.to_string() };
    let mut totals = Totals::default();
    let mut components = Vec::new();
    for component in &module.components {
        let report = Explainer::new(source, component).run();
        totals.add(&report);
        let (line, column) = crate::error::line_col(source, component.at as usize);
        let values: Vec<String> = report
            .live
            .iter()
            .map(|live| {
                let wires: Vec<String> = live
                    .wires
                    .iter()
                    .map(|wire| {
                        format!(
                            r#"{{"target":{},"line":{},"column":{},"context":{}}}"#,
                            json_string(&wire.target),
                            number(wire.line),
                            number(wire.column),
                            wire.context.as_deref().map_or("null".to_string(), json_string),
                        )
                    })
                    .collect();
                let detail = match live.kind {
                    Kind::Row | Kind::Given => json_string(&live.detail),
                    _ => "null".to_string(),
                };
                format!(
                    r#"{{"name":{},"kind":"{}","detail":{},"line":{},"column":{},"handler_reads":{},"wires":[{}]}}"#,
                    json_string(&live.name),
                    live.code(),
                    detail,
                    number(live.line),
                    number(live.column),
                    live.handler_reads,
                    wires.join(","),
                )
            })
            .collect();
        components.push(format!(
            r#"{{"name":{},"line":{line},"column":{column},"values":[{}],"static_elements":{},"static_texts":{}}}"#,
            json_string(&component.name),
            values.join(","),
            report.static_elements,
            report.static_texts,
        ));
    }
    format!(
        r#"{{"version":1,"file":{},"components":[{}],"totals":{{"components":{},"values":{},"wires":{},"static_elements":{},"static_texts":{}}}}}"#,
        json_string(filename),
        components.join(","),
        module.components.len(),
        totals.values,
        totals.wires,
        totals.static_elements,
        totals.static_texts,
    )
}

/// What can change.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    State,
    Prop,
    /// A list row's item, which is live inside its row.
    Row,
    /// The URL's path, which a `Router` reads.
    Url,
    /// A parameter of a caller's lambda for a prop that builds elements:
    /// live, given by the component that calls it.
    Given,
    /// State at the top of a file, which every component shares.
    Shared,
}

/// One live value and where it goes.
struct Live {
    /// Its Python name.
    name: String,
    /// Its name in the JavaScript: a name the body sets again is a new
    /// value each time, `total$2` after `total`.
    js: String,
    kind: Kind,
    /// Where it is defined; 0 for nowhere in this file.
    line: usize,
    column: usize,
    /// For a row item: the list it belongs to.
    detail: String,
    wires: Vec<Wire>,
    /// How many event handlers read it. Reading in a handler is not a wire:
    /// it happens when the event fires and writes nothing by itself.
    handler_reads: usize,
}

/// One compiled write.
struct Wire {
    target: String,
    /// Where the write is; 0 for nowhere in particular.
    line: usize,
    column: usize,
    /// Where the write lives, when that limits when it happens.
    context: Option<String>,
}

/// The surroundings of the node being walked.
#[derive(Clone, Default)]
struct Context {
    /// The enclosing element's tag, line and column.
    element: Option<(String, usize, usize)>,
    /// List rows in scope, innermost last: loop variable and its `Live` index.
    rows: Vec<(String, usize)>,
    /// Why a write is conditional, e.g. inside a branch or a row.
    note: Option<String>,
}

impl Context {
    /// Add a condition; outer ones are kept, so a row inside a branch
    /// reads "while <ul> shows, in each row".
    fn with_note(&self, note: String) -> Self {
        let note = match &self.note {
            Some(outer) => format!("{outer}, {note}"),
            None => note,
        };
        Self { note: Some(note), ..self.clone() }
    }
}

struct Explainer<'a> {
    source: &'a str,
    component: &'a ComponentIR,
    live: Vec<Live>,
    static_elements: usize,
    static_texts: usize,
}

impl<'a> Explainer<'a> {
    fn new(source: &'a str, component: &'a ComponentIR) -> Self {
        let mut live = Vec::new();
        let at_def = place(source, component.at);
        for prop in &component.props {
            // Callbacks and children are not values that change.
            if prop.role == PropRole::Value {
                live.push(Live::new(&prop.name, Kind::Prop, at_def, String::new()));
            }
        }
        for signal in &component.signals {
            // What a block works out together, read through the values
            // it sets.
            if signal.name.starts_with('$') {
                continue;
            }
            if signal.origin == crate::ir::Origin::Shared {
                live.push(Live::new(&signal.name, Kind::Shared, (0, 0), String::new()));
                continue;
            }
            let detail = match signal.origin {
                crate::ir::Origin::State if signal.saved.is_some() => "saved".to_string(),
                crate::ir::Origin::State => String::new(),
                crate::ir::Origin::Fetch => "fetched".to_string(),
                crate::ir::Origin::Send => "sent".to_string(),
                crate::ir::Origin::Clipboard => "copied".to_string(),
                crate::ir::Origin::Computed => "computed".to_string(),
                crate::ir::Origin::UrlPath | crate::ir::Origin::UrlQuery => "from the URL".to_string(),
                crate::ir::Origin::Shared => "shared".to_string(),
            };
            let at = name_in_targets(source, signal.at, python_name(&signal.name));
            live.push(Live::new(&signal.name, Kind::State, place(source, at), detail));
        }
        Self { source, component, live, static_elements: 0, static_texts: 0 }
    }

    fn run(mut self) -> Report {
        // What lifetime functions read counts like a handler's reads, and a
        // fetch's URL is a wire: it makes the request again.
        for item in &self.component.lifecycle {
            self.handler_reads(&Callback::Lambda { params: Vec::new(), action: item.action.clone(), at: 0 }, &Context::default());
        }
        for title in &self.component.titles {
            let at = self.place(title.at);
            self.wire(&title.text, "the page's title".to_string(), at, &Context::default());
        }
        for fetch in &self.component.fetches {
            let at = self.place(fetch.at);
            let what = if fetch.text.is_some() { "the file `{}` is read from" } else { "the URL `{}` fetches" };
            self.wire(&fetch.url, what.replace("{}", &fetch.data), at, &Context::default());
            if let Some(headers) = &fetch.options.headers {
                self.wire(headers, format!("the headers `{}` fetches with", fetch.data), at, &Context::default());
            }
        }
        // A sending function reads its URL and headers when it is called,
        // like a handler.
        for send in &self.component.sends {
            let mut action = vec![send.url.clone()];
            action.extend(send.options.headers.clone());
            let read = Callback::Lambda {
                params: Vec::new(),
                action: crate::ir::Action::Call { callback: send.function.clone(), args: action },
                at: 0,
            };
            self.handler_reads(&read, &Context::default());
            if let Some(then) = &send.then {
                self.handler_reads(then, &Context::default());
            }
        }
        // A computed value is a wire from what it reads.
        for signal in &self.component.signals {
            if signal.origin == crate::ir::Origin::Computed && !signal.name.starts_with('$') {
                let name = python_name(&signal.name);
                let at = self.place(name_in_targets(self.source, signal.at, name));
                self.wire(&signal.initial, format!("`{name}`, computed"), at, &Context::default());
            }
        }
        self.node(&self.component.root, &Context::default());
        // Every component can see shared state; show only what this one reads.
        self.live.retain(|live| live.kind != Kind::Shared || !live.wires.is_empty() || live.handler_reads > 0);
        Report {
            live: self.live,
            static_elements: self.static_elements,
            static_texts: self.static_texts,
        }
    }

    fn place(&self, at: u32) -> (usize, usize) {
        place(self.source, at)
    }

    /// The live value a name read refers to here: an enclosing row's item
    /// first, then a prop, then state.
    fn resolve(&self, name: &str, context: &Context) -> Option<usize> {
        if let Some((_, index)) = context.rows.iter().rev().find(|(var, _)| var == name) {
            return Some(*index);
        }
        self.live
            .iter()
            .position(|live| live.js == name && matches!(live.kind, Kind::Prop | Kind::State | Kind::Shared))
    }

    /// Record a wire from every live value `expr` reads.
    fn wire(&mut self, expr: &Expr, target: String, (line, column): (usize, usize), context: &Context) {
        for name in reads(self.component, expr) {
            if let Some(index) = self.resolve(&name, context) {
                self.live[index].wires.push(Wire {
                    target: target.clone(),
                    line,
                    column,
                    context: context.note.clone(),
                });
            }
        }
    }

    fn handler_reads(&mut self, callback: &Callback, context: &Context) {
        let (params, names) = match callback {
            Callback::Lambda { params, action, .. } => {
                (params.as_slice(), action.exprs().into_iter().flat_map(|arg| reads(self.component, arg)).collect::<Vec<_>>())
            }
            // A function the component defines reads when it is called.
            Callback::Forward(name) if self.component.functions.iter().any(|function| &function.name == name) => {
                (&[][..], reads(self.component, &Expr::Own { name: name.clone(), args: Vec::new() }))
            }
            _ => return,
        };
        let mut read = Vec::new();
        for name in names {
            // A lambda's own parameters shadow everything else.
            if params.contains(&name) {
                continue;
            }
            if let Some(index) = self.resolve(&name, context)
                && !read.contains(&index) {
                    read.push(index);
                }
        }
        for index in read {
            self.live[index].handler_reads += 1;
        }
    }

    fn node(&mut self, node: &Node, context: &Context) {
        match node {
            Node::Element { at, tag, class_name, attrs, handlers, uses, children } => {
                let line = self.place(*at);
                let mut dynamic = false;
                if let Some(class) = class_name.as_ref().filter(|class| class.is_dynamic()) {
                    dynamic = true;
                    self.wire(class, format!("class of <{tag}>"), line, context);
                }
                for (name, value) in attrs.iter().filter(|(_, value)| value.is_dynamic()) {
                    dynamic = true;
                    self.wire(value, format!("`{name}` of <{tag}>"), line, context);
                }
                for handler in handlers {
                    self.handler_reads(&handler.callback, context);
                }
                // `use=`: the JavaScript runs again when what it reads changes.
                for given in uses.iter().filter(|given| given.body.is_dynamic()) {
                    dynamic = true;
                    self.wire(&given.body, format!("the JavaScript `use=` gives <{tag}>"), line, context);
                }
                if !dynamic {
                    self.static_elements += 1;
                }
                let inner = Context { element: Some((tag.clone(), line.0, line.1)), ..context.clone() };
                for child in children {
                    self.node(child, &inner);
                }
            }

            Node::Text(expr) => {
                if !expr.is_dynamic() {
                    self.static_texts += 1;
                    return;
                }
                let (target, line) = match &context.element {
                    Some((tag, line, column)) => (format!("text in <{tag}>"), (*line, *column)),
                    None => ("text".to_string(), (0, 0)),
                };
                self.wire(expr, target, line, context);
            }

            Node::Show { at, test, then, otherwise } => {
                let line = self.place(*at);
                let shown = |branch: &Option<Box<Node>>| match branch.as_deref() {
                    Some(node) => describe(node),
                    None => "nothing".to_string(),
                };
                let (then_label, else_label) = (shown(then), shown(otherwise));
                self.wire(test, format!("whether {then_label} or {else_label} shows"), line, context);
                if let Some(node) = then {
                    self.node(node, &context.with_note(format!("while {then_label} shows")));
                }
                if let Some(node) = otherwise {
                    self.node(node, &context.with_note(format!("while {else_label} shows")));
                }
            }

            Node::Each { at, source, var, unpack, row, .. } => {
                let line = self.place(*at);
                let list = match &context.element {
                    Some((tag, ..)) => format!("the list in <{tag}>"),
                    None => "the list".to_string(),
                };
                self.wire(source, format!("which rows {list} has"), line, context);

                // The row's item is live inside the row. Unpacked
                // (`for i, item in ...`), it is shown by the names written;
                // reads of either are reads of the one item behind them.
                let index = self.live.len();
                let shown = if unpack.is_empty() { var.clone() } else { unpack.join(", ") };
                self.live.push(Live::new(&shown, Kind::Row, line, list.clone()));
                let mut inner = context.with_note("in each row".to_string());
                inner.rows.push((var.clone(), index));
                self.node(row, &inner);
            }

            Node::Component { at, name, args } => {
                let line = self.place(*at);
                for (prop, arg) in args {
                    match arg {
                        Arg::Value(expr) => {
                            self.wire(expr, format!("prop `{prop}` of {name}"), line, context);
                        }
                        Arg::Callback(callback) => self.handler_reads(callback, context),
                        Arg::Children(nodes) => {
                            let inner = context.with_note(format!("inside {name}'s children"));
                            for node in nodes {
                                self.node(node, &inner);
                            }
                        }
                        // The lambda's parameters are live inside it, like a
                        // row's item: what it builds updates when they change.
                        Arg::Builder(Builder::Lambda { params, choice }) => {
                            let place = format!("{name}'s `{prop}`");
                            let mut inner = context.with_note(format!("inside {place}"));
                            for param in params {
                                inner.rows.push((param.clone(), self.live.len()));
                                self.live.push(Live::new(param, Kind::Given, line, place.clone()));
                            }
                            self.choice(choice, &place, line, &inner);
                        }
                        Arg::Builder(Builder::Forward(_)) => {}
                    }
                }
            }

            // What the caller's lambda builds is explained in the caller;
            // here, the values given to it, and the component's own cell.
            Node::Pick { at, builder, args, fallback } => {
                self.given(*at, builder, args, context);
                if let Some(node) = fallback {
                    self.node(node, &context.with_note(format!("while `{builder}` gives None")));
                }
            }

            // The caller's elements: explained in the caller.
            Node::Slot(_) => {}

            // The path decides which page shows; within one route, it sets
            // the page's params and nothing else.
            Node::Router { at, routes, .. } => {
                let (line, column) = self.place(*at);
                let mut url = Live::new("the URL's path", Kind::Url, (line, column), String::new());
                let note = context.note.clone();
                url.wires.push(Wire {
                    target: "which page the Router shows".to_string(),
                    line,
                    column,
                    context: note.clone(),
                });
                for route in routes {
                    for param in route.params() {
                        url.wires.push(Wire {
                            target: format!("prop `{param}` of {}", route.page),
                            line,
                            column,
                            context: Some(match &note {
                                Some(outer) => format!("{outer}, while `{}` shows", route.pattern),
                                None => format!("while `{}` shows", route.pattern),
                            }),
                        });
                    }
                }
                self.live.push(url);
            }
        }
    }
}

impl Explainer<'_> {
    /// `cell(row, key)`: the values a component gives to its prop.
    fn given(&mut self, at: u32, builder: &str, args: &[Expr], context: &Context) {
        let line = self.place(at);
        for (index, arg) in args.iter().enumerate() {
            self.wire(arg, format!("argument {} of `{builder}`", index + 1), line, context);
        }
    }

    /// A builder lambda's branches: the tests that choose, and what each builds.
    fn choice(&mut self, choice: &Choice, place: &str, line: (usize, usize), context: &Context) {
        match choice {
            Choice::Nothing => {}
            Choice::Build(node) => self.node(node, context),
            Choice::When { test, then, otherwise } => {
                self.wire(test, format!("which branch of {place} builds"), line, context);
                self.choice(then, place, line, context);
                self.choice(otherwise, place, line, context);
            }
            Choice::Given { at, builder, args, otherwise } => {
                self.given(*at, builder, args, context);
                self.choice(otherwise, place, line, &context.with_note(format!("while `{builder}` gives None")));
            }
        }
    }
}

/// The values `expr` reads: through the functions the component defines (its
/// blocks among them), and what a block works out together.
pub(crate) fn reads(component: &ComponentIR, expr: &Expr) -> Vec<String> {
    let mut found = Vec::new();
    collect_reads(component, expr, &mut found, &mut Vec::new());
    found
}

fn collect_reads(component: &ComponentIR, expr: &Expr, found: &mut Vec<String>, seen: &mut Vec<String>) {
    for name in expr.dependencies() {
        if seen.contains(&name) {
            continue;
        }
        if let Some(signal) = component.signals.iter().find(|signal| signal.name == name && name.starts_with('$')) {
            seen.push(name);
            collect_reads(component, &signal.initial, found, seen);
        } else if let Some(function) = component.functions.iter().find(|function| function.name == name) {
            seen.push(name);
            let defaults = function.params.iter().filter_map(|(_, default)| default.as_ref());
            for inner in Statement::exprs(&function.body).into_iter().chain(defaults) {
                collect_reads(component, inner, found, seen);
            }
        } else if !found.contains(&name) {
            found.push(name);
        }
    }
}

/// A short name for what a branch shows.
fn describe(node: &Node) -> String {
    match node {
        Node::Element { tag, .. } => format!("<{tag}>"),
        Node::Component { name, .. } => name.clone(),
        Node::Text(_) => "text".to_string(),
        Node::Show { .. } => "a nested conditional".to_string(),
        Node::Each { .. } => "a list".to_string(),
        Node::Slot(name) => format!("`{name}`"),
        Node::Router { .. } => "the Router's page".to_string(),
        Node::Pick { builder, .. } => format!("what `{builder}` builds"),
    }
}

impl Live {
    fn new(name: &str, kind: Kind, (line, column): (usize, usize), detail: String) -> Self {
        Self { name: python_name(name).to_string(), js: name.to_string(), kind, line, column, detail, wires: Vec::new(), handler_reads: 0 }
    }

    /// Its kind, as `spidder explain --json` names it.
    fn code(&self) -> &'static str {
        match self.kind {
            Kind::State => match self.detail.as_str() {
                "fetched" => "fetched",
                "sent" => "sent",
                "copied" => "copied",
                "computed" => "computed",
                "from the URL" => "url",
                _ => "state",
            },
            Kind::Prop => "prop",
            Kind::Row => "row",
            Kind::Url => "navigation",
            Kind::Given => "given",
            Kind::Shared => "shared",
        }
    }
}

struct Report {
    live: Vec<Live>,
    static_elements: usize,
    static_texts: usize,
}

impl Report {
    fn write(&self, component: &ComponentIR, source: &str, out: &mut String) {
        let _ = writeln!(out, "{} (line {})", component.name, line_of(source, component.at));
        if self.live.is_empty() {
            let _ = writeln!(out, "  no live values: built once, never written again");
            return;
        }
        for live in &self.live {
            let kind = match live.kind {
                Kind::State if live.detail == "fetched" => "fetched".to_string(),
                Kind::State if live.detail == "sent" => "set by a request".to_string(),
                Kind::State if live.detail == "copied" => "set by copying".to_string(),
                Kind::State if live.detail == "computed" => "computed".to_string(),
                Kind::State if live.detail == "saved" => "saved state".to_string(),
                Kind::State if live.detail == "from the URL" => "from the URL".to_string(),
                Kind::State => "state".to_string(),
                Kind::Prop => "prop".to_string(),
                Kind::Row => format!("row item of {}", live.detail),
                Kind::Url => "changes on navigation".to_string(),
                Kind::Given => format!("given by {}", live.detail),
                Kind::Shared => "shared state".to_string(),
            };
            if live.kind == Kind::Shared {
                let _ = writeln!(out, "  {}  {kind}", live.name);
            } else {
                let _ = writeln!(out, "  {}  {kind}, line {}", live.name, live.line);
            }
            for wire in &live.wires {
                let place = if wire.line == 0 { String::new() } else { format!("line {}", wire.line) };
                let context = wire.context.as_deref().map(|note| format!("  ({note})")).unwrap_or_default();
                let _ = writeln!(out, "    → {:<40} {place}{context}", wire.target);
            }
            // A value the body sets again before anything reads it.
            let again = self.live.iter().find(|later| {
                later.name == live.name && later.js != live.js && later.kind == Kind::State && later.line > live.line
            });
            if live.wires.is_empty()
                && live.handler_reads == 0
                && let Some(later) = again
            {
                let _ = writeln!(out, "    · set again on line {} before anything reads it", later.line);
            } else if live.wires.is_empty() {
                let reason = match (live.handler_reads, live.kind) {
                    (0, Kind::Prop) => "not used",
                    (0, _) => "never read",
                    _ => "not on the page: only event handlers read it",
                };
                let _ = writeln!(out, "    · {reason}");
            }
        }
    }
}

#[derive(Default)]
struct Totals {
    values: usize,
    wires: usize,
    static_elements: usize,
    static_texts: usize,
}

impl Totals {
    fn add(&mut self, report: &Report) {
        self.values += report.live.len();
        self.wires += report.live.iter().map(|live| live.wires.len()).sum::<usize>();
        self.static_elements += report.static_elements;
        self.static_texts += report.static_texts;
    }
}

fn static_summary(elements: usize, texts: usize) -> String {
    format!(
        "{elements} {} and {texts} text {} are",
        plural(elements, "element", "elements"),
        plural(texts, "node", "nodes"),
    )
}

/// The Python name of a value the body sets again: `total` for `total$2`.
pub(crate) fn python_name(js: &str) -> &str {
    match js.split_once('$') {
        Some((python, _)) if !python.is_empty() => python,
        _ => js,
    }
}

fn plural<'w>(count: usize, one: &'w str, many: &'w str) -> &'w str {
    if count == 1 { one } else { many }
}

/// Where `name` is among the targets of the assignment at `at`: in
/// `data, loading, error = fetch(...)` every value is made by the one
/// statement at `at`, and `loading` is placed at its own name. `at` if the
/// name is not found before the `=`.
pub(crate) fn name_in_targets(source: &str, at: u32, name: &str) -> u32 {
    let start = (at as usize).min(source.len());
    let rest = &source[start..];
    let targets = &rest[..rest.find('=').unwrap_or(0)];
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut from = 0;
    while let Some(found) = targets[from..].find(name) {
        let begin = from + found;
        let end = begin + name.len();
        let before = targets[..begin].chars().next_back();
        let after = targets[end..].chars().next();
        if !before.is_some_and(word) && !after.is_some_and(word) {
            return (start + begin) as u32;
        }
        from = end;
    }
    at
}

/// The 1-based line and column, in characters, of a byte offset.
fn place(source: &str, at: u32) -> (usize, usize) {
    crate::error::line_col(source, at as usize)
}

/// The 1-based line of a byte offset.
fn line_of(source: &str, at: u32) -> usize {
    let at = (at as usize).min(source.len());
    source[..at].matches('\n').count() + 1
}
