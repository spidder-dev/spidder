//! What a later version of spidder will take away, and the warning for each
//! place that uses it. STABILITY.md promises the warning, and how long after
//! it something goes.
//!
//! To deprecate something, add a row to [`DEPRECATED`]. The rest follows:
//!
//! - `spidder check`, `dev`, `build` and `test` warn at every line to change,
//!   and an editor strikes it through. When only the name changes, it offers
//!   the new one as a quick fix.
//! - A setting is found in `pyproject.toml`; a command, an option or an
//!   environment variable, when it is used.
//!
//! Take the row away in the release that takes the thing away.
//!
//! Something that can't be a row needs a warning where the analyser reads it:
//! a kind of Python, or one value of an argument. `spidder.server` runs in
//! Python, so it warns there, with `warnings.warn`.
//!
//! Names are followed as Python finds them: `import *`, an `as` alias, and a
//! name another file of the project passes on. A name that is anything else where it is used, such as a parameter
//! called `label`, says nothing. What the code doesn't show, such as an
//! argument in `**props`, can't be found.

use std::collections::{HashMap, HashSet};

use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, Expr, ExprContext, Pattern, Stmt};
use ruff_text_size::Ranged;

use crate::fields::Source;
use crate::lint::{self, Warning};

/// Everything that is deprecated now.
const DEPRECATED: &[Deprecated] = &[
    // Where `spidder build` kept Tailwind's program, when it downloaded one.
    Deprecated {
        what: What::Variable("SPIDDER_CACHE_DIR"),
        since: "0.24.4",
        instead: Instead::Do("leave it out, spidder downloads nothing now"),
    },
];

/// One thing a later version will take away.
#[derive(Debug, Clone, Copy)]
pub struct Deprecated {
    pub what: What,
    /// The first release that warns: `0.25.0`.
    pub since: &'static str,
    pub instead: Instead,
}

/// The names are as `docs/PUBLIC.md` has them.
#[derive(Debug, Clone, Copy)]
pub enum What {
    /// A name to import: `Name("spidder.ui", "Stat")`.
    Name(&'static str, &'static str),
    /// An argument of one, or an attribute of an element: `Argument("spidder.ui", "Badge", "tone", Some(1))`:
    /// the last is its place, from 0, when it can be given without its name.
    Argument(&'static str, &'static str, &'static str, Option<usize>),
    /// A key under `[tool.spidder]`.
    Setting(&'static str),
    /// `Command("explain")`.
    Command(&'static str),
    /// `Flag("build", "--split")`.
    Flag(&'static str, &'static str),
    /// An environment variable.
    Variable(&'static str),
}

/// What to write in its place.
#[derive(Debug, Clone, Copy)]
pub enum Instead {
    /// The same under a new name, which an editor can put there.
    Rename(&'static str),
    /// Anything else, as the end of a sentence: "leave it out, every build
    /// does it now".
    Do(&'static str),
}

impl Deprecated {
    fn message(&self) -> String {
        let what = match self.what {
            What::Name(module, name) => format!("`{name}` from `{module}`"),
            What::Argument(_, name, argument, _) => format!("`{argument}=` of `{name}`"),
            What::Setting(key) => format!("`{key}` under `[tool.spidder]`"),
            What::Command(command) => format!("`spidder {command}`"),
            What::Flag(command, flag) => format!("`{flag}` of `spidder {command}`"),
            What::Variable(name) => format!("the environment variable `{name}`"),
        };
        let instead = match (self.what, self.instead) {
            (What::Argument(..), Instead::Rename(name)) => format!("write `{name}=` instead"),
            (What::Command(_), Instead::Rename(name)) => format!("use `spidder {name}` instead"),
            (What::Flag(..) | What::Variable(_), Instead::Rename(name)) => format!("use `{name}` instead"),
            (_, Instead::Rename(name)) => format!("write `{name}` instead"),
            (_, Instead::Do(what)) => what.to_string(),
        };
        format!("{what} will be removed in a later version: {instead} (deprecated since {})", self.since)
    }

    /// The warning at the byte offset `at`, where its old name is.
    fn warning(&self, at: usize) -> Warning {
        let suggestion = match self.instead {
            Instead::Rename(name) => Some(name.to_string()),
            Instead::Do(_) => None,
        };
        Warning { at: at as u32, len: None, code: "deprecated", message: self.message(), suggestion }
    }
}

/// The rows in use.
fn table() -> &'static [Deprecated] {
    // What is deprecated changes, so a test brings its own.
    #[cfg(test)]
    if let Some(planted) = tests::PLANTED.get() {
        return planted;
    }
    DEPRECATED
}

/// The deprecated settings in the text of a `pyproject.toml`.
pub fn settings(pyproject: &str) -> Vec<Warning> {
    let mut found = Vec::new();
    let mut in_section = false;
    let mut start = 0;
    for whole in pyproject.split_inclusive('\n') {
        let line = crate::cli::without_comment(whole);
        if line.starts_with('[') {
            in_section = line == "[tool.spidder]";
        } else if in_section && let Some((key, _)) = line.split_once('=') {
            let indent = whole.len() - whole.trim_start().len();
            let named = |row: &&Deprecated| matches!(row.what, What::Setting(name) if name == key.trim());
            found.extend(table().iter().filter(named).map(|row| row.warning(start + indent)));
        }
        start += whole.len();
    }
    found
}

/// What is deprecated in a command, such as `["build", "--split"]`, and in
/// the environment it is given in.
pub fn on_the_command_line(args: &[String], is_set: impl Fn(&str) -> bool) -> Vec<String> {
    let command = args.first().map_or("", String::as_str);
    let used = |row: &&Deprecated| match row.what {
        What::Command(name) => name == command,
        What::Flag(of, flag) => of == command && args[1..].iter().any(|arg| arg == flag),
        What::Variable(name) => is_set(name),
        What::Name(..) | What::Argument(..) | What::Setting(_) => false,
    };
    table().iter().filter(used).map(Deprecated::message).collect()
}

/// The warnings for each file's Python, in the order of `sources`.
pub fn warnings(sources: &[Source]) -> Vec<Vec<Warning>> {
    let table = table();
    let nothing = || sources.iter().map(|_| Vec::new()).collect();
    let mut names = table.iter().filter_map(|row| match row.what {
        What::Name(_, name) | What::Argument(_, name, ..) => Some(name),
        _ => None,
    });
    if !names.any(|name| sources.iter().any(|source| !source.library && source.text.contains(name))) {
        return nothing();
    }
    lint::apart("deprecated", nothing, || check(table, sources))
}

fn check(table: &[Deprecated], sources: &[Source]) -> Vec<Vec<Warning>> {
    let parsed: Vec<_> = sources
        .iter()
        .map(|source| (!source.library).then(|| ruff_python_parser::parse_module(source.text).ok()).flatten())
        .collect();
    let bodies: Vec<&[Stmt]> = parsed.iter().map(|parsed| parsed.as_ref().map_or(&[][..], |parsed| parsed.suite())).collect();
    let files: Vec<File> = sources.iter().zip(&bodies).map(|(source, body)| File::new(source, body)).collect();
    let look = |(index, body): (usize, &&[Stmt])| {
        let mut uses = Uses { table, files: &files, file: index, hidden: Vec::new(), found: Vec::new() };
        uses.visit_body(body);
        uses.found.sort_by_key(|warning| warning.at);
        uses.found.dedup();
        uses.found
    };
    bodies.iter().enumerate().map(look).collect()
}

/// One of spidder's modules, by any name it has.
fn module(name: &str) -> Option<&'static str> {
    match name {
        "spidder" => Some("spidder"),
        "spidder.ui" | "spidder_ui" => Some("spidder.ui"),
        "spidder.testing" => Some("spidder.testing"),
        _ => None,
    }
}

/// What a name in a file stands for.
enum Thing<'a> {
    /// A name of one of spidder's modules.
    Spidder(&'static str, &'a str),
    /// A name of another file of the project, by its place in the list.
    File(usize, &'a str),
}

/// A file's names, as its top level has them.
struct File<'a> {
    imports: HashMap<&'a str, Thing<'a>>,
    /// The module of a `from spidder import *`.
    star: Option<&'static str>,
    /// What it defines itself.
    own: HashSet<&'a str>,
}

/// How many files a name is followed through. An import cycle is an error,
/// so this is only reached by more files than anyone passes a name through.
const FURTHEST: usize = 32;

impl<'a> File<'a> {
    fn new(source: &Source<'a>, body: &&'a [Stmt]) -> File<'a> {
        let mut file = File { imports: HashMap::new(), star: None, own: bound(body) };
        for stmt in *body {
            // Nothing of spidder's compiles as `spidder.div`, after `import spidder`.
            let Stmt::ImportFrom(import) = stmt else { continue };
            let from = import.module.as_ref().map_or("", |name| name.as_str());
            let of_spidder = module(from).filter(|_| import.level == 0);
            let written = ".".repeat(import.level as usize) + from;
            let other = source.deps.iter().find(|(name, _)| *name == written).map(|(_, index)| *index);
            for alias in &import.names {
                let name = alias.name.as_str();
                let local = alias.asname.as_ref().map_or(name, |local| local.as_str());
                match (of_spidder, other) {
                    (Some(module), _) if name == "*" => file.star = Some(module),
                    (Some(module), _) => drop(file.imports.insert(local, Thing::Spidder(module, name))),
                    (None, Some(index)) => drop(file.imports.insert(local, Thing::File(index, name))),
                    (None, None) => {}
                }
            }
        }
        file
    }
}

/// The names a function's, a class's or a file's body gives a value, which
/// hide the ones outside it.
fn bound(body: &[Stmt]) -> HashSet<&str> {
    let mut names = Bound(HashSet::new());
    names.visit_body(body);
    names.0
}

struct Bound<'a>(HashSet<&'a str>);

impl<'a> Visitor<'a> for Bound<'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(function) => {
                self.0.insert(function.name.as_str());
            }
            Stmt::ClassDef(class) => {
                self.0.insert(class.name.as_str());
            }
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        match expr {
            Expr::Name(name) if name.ctx != ExprContext::Load => {
                self.0.insert(name.id.as_str());
            }
            // Their names are their own.
            Expr::Lambda(_) | Expr::ListComp(_) | Expr::SetComp(_) | Expr::DictComp(_) | Expr::Generator(_) => {}
            _ => visitor::walk_expr(self, expr),
        }
    }

    fn visit_except_handler(&mut self, handler: &'a ast::ExceptHandler) {
        let ast::ExceptHandler::ExceptHandler(except) = handler;
        self.0.extend(except.name.as_ref().map(|name| name.as_str()));
        visitor::walk_except_handler(self, handler);
    }

    fn visit_pattern(&mut self, pattern: &'a Pattern) {
        let name = match pattern {
            Pattern::MatchAs(pattern) => pattern.name.as_ref(),
            Pattern::MatchStar(pattern) => pattern.name.as_ref(),
            Pattern::MatchMapping(pattern) => pattern.rest.as_ref(),
            _ => None,
        };
        self.0.extend(name.map(|name| name.as_str()));
        visitor::walk_pattern(self, pattern);
    }
}

fn parameters(parameters: &ast::Parameters) -> impl Iterator<Item = &str> {
    parameters.iter().map(|parameter| parameter.name().as_str())
}

/// Finds each use in one file.
struct Uses<'a, 'w> {
    table: &'w [Deprecated],
    files: &'w [File<'a>],
    file: usize,
    /// The names each function, class and loop around this place has of its own.
    hidden: Vec<HashSet<&'a str>>,
    found: Vec<Warning>,
}

impl<'a> Uses<'a, '_> {
    /// `resolve`, at the top level of a file.
    fn top_level(&self, file: usize, name: &'a str) -> Option<(&'static str, &'a str, bool)> {
        let (mut file, mut name, mut straight) = (file, name, true);
        for _ in 0..FURTHEST {
            let here = self.files.get(file)?;
            if here.own.contains(name) {
                return None;
            }
            match here.imports.get(name) {
                Some(Thing::File(other, passed)) => (file, name, straight) = (*other, *passed, false),
                Some(Thing::Spidder(module, original)) => return Some((module, original, straight)),
                None => return here.star.map(|module| (module, name, straight)),
            }
        }
        None
    }

    /// The module of spidder's and the name in it that `name` stands for
    /// here, and whether this file has it straight from there.
    fn resolve(&self, name: &'a ast::ExprName) -> Option<(&'static str, &'a str, bool)> {
        let name = name.id.as_str();
        if self.hidden.iter().any(|names| names.contains(name)) {
            return None;
        }
        self.top_level(self.file, name)
    }

    /// Warn at `at`, where the `name` of `module` is written.
    fn name(&mut self, of: &str, name: &str, at: impl Ranged) {
        let named = |row: &&Deprecated| matches!(row.what, What::Name(module, old) if module == of && old == name);
        self.found.extend(self.table.iter().filter(named).map(|row| row.warning(at.start().to_usize())));
    }

    /// Warn at each deprecated argument of a call.
    fn arguments(&mut self, call: &'a ast::ExprCall) {
        // `partial(Stat, tone="up")` gives its arguments to `Stat`.
        let partial = matches!(&*call.func, Expr::Name(name) if name.id == "partial");
        let (called, given) = match &*call.arguments.args {
            [first, rest @ ..] if partial => (first, rest),
            given => (&*call.func, given),
        };
        // `div["mt-4"](...)` is a `div` too.
        let called = match called {
            Expr::Subscript(classes) => &*classes.value,
            called => called,
        };
        let Some((of, name, _)) = called.as_name_expr().and_then(|name| self.resolve(name)) else { return };
        for row in self.table {
            let What::Argument(module, owner, argument, place) = row.what else { continue };
            if module != of || owner != name {
                continue;
            }
            for keyword in &call.arguments.keywords {
                if let Some(written) = keyword.arg.as_ref().filter(|written| written.as_str() == argument) {
                    self.found.push(row.warning(written.start().to_usize()));
                }
            }
            // After `*items`, nobody can say which is which.
            let known = given.iter().take_while(|value| !value.is_starred_expr());
            if let Some(value) = place.and_then(|place| known.into_iter().nth(place)) {
                // There is no name here to put another in place of.
                self.found.push(Warning { suggestion: None, ..row.warning(value.start().to_usize()) });
            }
        }
    }

    fn inside(&mut self, names: HashSet<&'a str>, look: impl FnOnce(&mut Self)) {
        self.hidden.push(names);
        look(self);
        self.hidden.pop();
    }
}

impl<'a> Visitor<'a> for Uses<'a, '_> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::ImportFrom(import) if import.level == 0 => {
                let Some(module) = import.module.as_ref().and_then(|name| module(name.as_str())) else { return };
                for alias in &import.names {
                    self.name(module, alias.name.as_str(), &alias.name);
                }
            }
            Stmt::FunctionDef(function) => {
                for decorator in &function.decorator_list {
                    self.visit_decorator(decorator);
                }
                // The types and defaults are read outside it.
                self.visit_parameters(&function.parameters);
                if let Some(returns) = &function.returns {
                    self.visit_annotation(returns);
                }
                let mut names = bound(&function.body);
                names.extend(parameters(&function.parameters));
                self.inside(names, |uses| uses.visit_body(&function.body));
            }
            Stmt::ClassDef(class) => {
                for decorator in &class.decorator_list {
                    self.visit_decorator(decorator);
                }
                if let Some(arguments) = &class.arguments {
                    self.visit_arguments(arguments);
                }
                self.inside(bound(&class.body), |uses| uses.visit_body(&class.body));
            }
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        let loops = match expr {
            Expr::Name(name) => {
                // Under an `as` alias, only the import has to change, and
                // for a name another file passes on, only that file.
                if let Some((of, original, true)) = self.resolve(name)
                    && original == name.id.as_str()
                {
                    self.name(of, original, name);
                }
                return;
            }
            Expr::Call(call) => {
                self.arguments(call);
                return visitor::walk_expr(self, expr);
            }
            Expr::Lambda(lambda) => {
                let names = lambda.parameters.iter().flat_map(|given| parameters(given)).collect();
                return self.inside(names, |uses| visitor::walk_expr(uses, expr));
            }
            Expr::ListComp(made) => &made.generators[..],
            Expr::SetComp(made) => &made.generators[..],
            Expr::DictComp(made) => &made.generators[..],
            Expr::Generator(made) => &made.generators[..],
            _ => return visitor::walk_expr(self, expr),
        };
        let mut names = Bound(HashSet::new());
        for each in loops {
            names.visit_expr(&each.target);
        }
        self.inside(names.0, |uses| visitor::walk_expr(uses, expr));
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::Path;

    use super::*;
    use crate::check::Problem;
    use crate::library::Library;
    use crate::project::{Project, Unsaved};

    thread_local! {
        /// The rows for the tests of one thread.
        pub static PLANTED: Cell<Option<&'static [Deprecated]>> = const { Cell::new(None) };
    }

    const fn row(what: What, instead: Instead) -> Deprecated {
        Deprecated { what, since: "0.25.0", instead }
    }

    /// As if these names were on their way out.
    const ROWS: &[Deprecated] = &[
        row(What::Name("spidder.ui", "Stat"), Instead::Rename("Metric")),
        row(What::Name("spidder", "label"), Instead::Do("write `span`, or a `TextField` with a label")),
        row(What::Name("spidder.testing", "wait"), Instead::Rename("tick")),
        row(What::Argument("spidder.ui", "Badge", "tone", Some(1)), Instead::Rename("variant")),
        row(What::Argument("spidder", "navigate", "replace", None), Instead::Do("leave it out")),
        row(What::Argument("spidder", "img", "title", None), Instead::Do("write a `Tooltip`")),
        row(What::Setting("split"), Instead::Do("leave it out, every build splits now")),
        row(What::Setting("accent"), Instead::Rename("color")),
        row(What::Command("explain"), Instead::Rename("why")),
        row(What::Flag("build", "--split"), Instead::Do("leave it out")),
        row(What::Variable("SPIDDER_EDITOR"), Instead::Do("set `editor` in `pyproject.toml`")),
    ];

    /// Where each warning is, and what its editor would put there:
    /// `app.py:2:23 Stat -> Metric`.
    fn uses(files: &[(&str, &str)]) -> Vec<String> {
        PLANTED.set(Some(ROWS));
        problems(files)
            .iter()
            .filter(|problem| problem.code == "deprecated")
            .map(|problem| {
                let span = problem.span.unwrap();
                let file = problem.file.as_deref().unwrap();
                let source = files.iter().find(|(name, _)| *name == file).unwrap().1;
                let line = source.lines().nth(span.line - 1).unwrap();
                let word: String = line.chars().skip(span.column - 1).take(span.end_column - span.column).collect();
                let fix = problem.suggestion.as_ref().map(|fix| format!(" -> {fix}")).unwrap_or_default();
                format!("{file}:{}:{} {word}{fix}", span.line, span.column)
            })
            .collect()
    }

    /// What `spidder check` finds in the last file and those it imports. All
    /// of it must compile.
    fn problems(files: &[(&str, &str)]) -> Vec<Problem> {
        let mut unsaved = Unsaved::default();
        for (name, text) in files {
            unsaved.set(Path::new(name), text.to_string());
        }
        let entry = Path::new(files.last().unwrap().0);
        let checked = Project::check_unsaved(entry, Path::new(""), &Library::built_in(), crate::project::Role::Part, &unsaved);
        let wrong: Vec<&Problem> = checked.problems.iter().filter(|p| p.severity == crate::check::Severity::Error).collect();
        assert!(wrong.is_empty(), "{wrong:#?}");
        checked.problems
    }

    /// `uses` of one file, `app.py`, with a component of one line.
    fn in_view(imports: &str, view: &str) -> Vec<String> {
        let app = format!("{imports}\n@component\ndef App():\n    return {view}\n");
        uses(&[("app.py", &app)])
    }

    #[test]
    fn nothing_is_said_when_nothing_is_deprecated() {
        PLANTED.set(Some(&[]));
        let app = "from spidder import component\nfrom spidder.ui import Stat\n@component\ndef App():\n    return Stat(label=\"a\", value=\"1\")\n";
        assert!(problems(&[("app.py", app)]).is_empty());
        assert!(settings("[tool.spidder]\nsplit = true\n").is_empty());
        assert!(on_the_command_line(&["build".into(), "--split".into()], |_| true).is_empty());
    }

    #[test]
    fn a_name_warns_where_it_is_imported_and_where_it_is_used() {
        PLANTED.set(Some(ROWS));
        let app = "from spidder import component\nfrom spidder.ui import Stat\n@component\ndef App():\n    return Stat(label=\"a\", value=\"1\")\n";
        let found = problems(&[("app.py", app)]);
        let said = "`Stat` from `spidder.ui` will be removed in a later version: write `Metric` instead (deprecated since 0.25.0)";
        assert_eq!(found.iter().map(|problem| problem.message.as_str()).collect::<Vec<_>>(), [said, said]);
        assert_eq!(found[0].report(), format!("warning: app.py:2: {said}"));
        assert_eq!(uses(&[("app.py", app)]), ["app.py:2:24 Stat -> Metric", "app.py:5:12 Stat -> Metric"]);
    }

    #[test]
    fn a_name_is_found_in_every_way_it_can_be_reached() {
        // Under another name, only the import has to change.
        let alias = in_view("from spidder import component, div\nfrom spidder.ui import Stat as Number", "div(Number(label=\"a\", value=\"1\"))");
        assert_eq!(alias, ["app.py:2:24 Stat -> Metric"]);
        let star = in_view("from spidder import *", "label(\"a\")");
        assert_eq!(star, ["app.py:4:12 label"]);
        let classes = in_view("from spidder import component, label", "label[\"mt-4\"](\"a\")");
        assert_eq!(classes, ["app.py:1:32 label", "app.py:4:12 label"]);
        let package = in_view("from spidder import component\nfrom spidder_ui import Stat as S", "S(label=\"a\", value=\"1\")");
        assert_eq!(package, ["app.py:2:24 Stat -> Metric"]);
    }

    #[test]
    fn a_name_of_its_own_says_nothing() {
        let app = r#"from spidder import component, div, p

def tidy(label):
    return label.strip()

def first(labels):
    for label in labels:
        return label
    return ""

@component
def Card(label: str, tone: str = "up"):
    shown = [label + "!" for label in [label, tone]]
    return div(tidy(label), p(first(shown)))

@component
def App():
    Stat = "a"
    return div(Card(label=Stat, tone="down"))
"#;
        assert_eq!(uses(&[("app.py", app)]), [""; 0]);
        // Its own component, after spidder's.
        let own = "from spidder import component, div\n@component\ndef Stat(label: str):\n    return div(label)\n\
                   @component\ndef App():\n    return Stat(label=\"a\")\n";
        assert_eq!(uses(&[("app.py", own)]), [""; 0]);
    }

    #[test]
    fn an_argument_warns_by_name_and_by_place() {
        let badge = "from spidder import component\nfrom spidder.ui import Badge";
        assert_eq!(in_view(badge, "Badge(\"a\", tone=\"good\", dot=True)"), ["app.py:5:23 tone -> variant"]);
        assert_eq!(in_view(badge, "Badge(\"a\", dot=True)"), [""; 0]);
        // By its place, there is no name to put the new one in place of.
        assert_eq!(in_view(badge, "Badge(\"a\", \"good\")"), ["app.py:5:23 \"good\""]);
        let link = "from spidder import component, button, navigate";
        assert_eq!(in_view(link, "button(\"a\", on_click=lambda: navigate(\"/a\", replace=True))"), ["app.py:4:56 replace"]);
        assert_eq!(in_view(link, "button(\"a\", on_click=lambda: navigate(\"/a\"))"), [""; 0]);
    }

    #[test]
    fn an_argument_is_found_however_its_component_is_called() {
        let tone = |imports: &str, view: &str| -> Vec<String> {
            let found = in_view(&format!("from spidder import component\n{imports}"), view);
            found.iter().map(|found| found.split_once(' ').unwrap().1.to_string()).collect()
        };
        assert_eq!(tone("from spidder.ui import Badge as B", "B(\"a\", tone=\"good\")"), ["tone -> variant"]);
        assert_eq!(tone("from spidder import img", "img[\"mt-4\"](src=\"a.png\", title=\"a\", alt=\"a\")"), ["title"]);
        // Another file passes `Badge` on. The argument is still written here.
        let app = "from spidder import component\nfrom parts import Badge, Stat as Number\n@component\ndef App():\n    return Badge(\"a\", tone=\"good\")\n";
        let found = uses(&[("parts.py", "from spidder.ui import Badge, Stat\n"), ("app.py", app)]);
        assert_eq!(found, ["parts.py:1:31 Stat -> Metric", "app.py:5:23 tone -> variant"]);
    }

    /// Read alone: these are not all things that compile.
    #[test]
    fn what_the_code_does_not_show_says_nothing() {
        PLANTED.set(Some(ROWS));
        let at = |text: &str| -> Vec<String> {
            let found = warnings(&[Source { text, deps: &[], library: false }]).remove(0);
            found.iter().map(|warning| text[warning.at as usize..].chars().take(4).collect()).collect()
        };
        assert_eq!(at("from functools import partial\nfrom spidder.ui import Badge\nx = partial(Badge, tone='good')"), ["tone"]);
        assert_eq!(at("from functools import partial\nfrom spidder.ui import Badge\nx = partial(Badge, 'a', tone)"), ["tone"]);
        assert_eq!(at("from spidder.ui import Badge\nx = Badge('a', **{'tone': 'good'})"), [""; 0]);
        assert_eq!(at("from spidder.ui import Badge\nx = Badge(*both, 'good')"), [""; 0]);
        assert_eq!(at("from elsewhere import Stat\nx = Stat()"), [""; 0]);
        assert_eq!(at("from .spidder.ui import Stat\nx = Stat()"), [""; 0]);
        // Hidden in the function, the class, the `except` or the `match` it is in.
        let hidden = "def a(x):\n    match x:\n        case [label, *_]:\n            return label\n\
                      def b():\n    try:\n        pass\n    except ValueError as label:\n        return label\n\
                      def c():\n    if (label := 1):\n        return label\n\
                      class D:\n    label: str\n    def e(self):\n        return label\n";
        assert_eq!(at(&format!("from spidder import label\n{hidden}")), ["labe"]);
        // And not outside it.
        assert_eq!(at(&format!("from spidder import label\n{hidden}\nx = label('a')\n")), ["labe", "labe"]);
    }

    #[test]
    fn a_name_passed_on_by_a_file_warns_in_that_file() {
        let parts = "from spidder.ui import Stat\n";
        let app = "from spidder import component\nfrom parts import Stat\n@component\ndef App():\n    return Stat(label=\"a\", value=\"1\")\n";
        assert_eq!(uses(&[("parts.py", parts), ("app.py", app)]), ["parts.py:1:24 Stat -> Metric"]);
    }

    #[test]
    fn a_test_file_warns_too() {
        let test = "from spidder.testing import render, wait\nfrom app import App\n\ndef test_it():\n    render(App())\n    wait(1)\n";
        let app = "from spidder import component, div\n@component\ndef App():\n    return div(\"a\")\n";
        assert_eq!(uses(&[("app.py", app), ("test_app.py", test)]), ["test_app.py:1:37 wait -> tick", "test_app.py:6:5 wait -> tick"]);
    }

    #[test]
    fn a_setting_warns_at_its_line() {
        PLANTED.set(Some(ROWS));
        let text = "[project]\nsplit = 1\n\n[tool.spidder]  # the app\nentry = \"split = true\"\n  split = true # soon\nsplitter = 1\naccent=\"blue-600\"\n[tool.other]\nsplit = 1\n";
        let found: Vec<String> = settings(text).iter().map(|warning| warning.report(text, "pyproject.toml")).collect();
        let said = |line, key, instead| {
            format!("warning: pyproject.toml:{line}: `{key}` under `[tool.spidder]` will be removed in a later version: {instead} (deprecated since 0.25.0)")
        };
        assert_eq!(found, [said(6, "split", "leave it out, every build splits now"), said(8, "accent", "write `color` instead")]);
        assert_eq!(settings(&text.replace('\n', "\r\n")).len(), 2);
    }

    #[test]
    fn a_command_an_option_and_a_variable_warn_when_used() {
        PLANTED.set(Some(ROWS));
        let said = |line: &str, set: bool| on_the_command_line(&line.split(' ').map(String::from).collect::<Vec<_>>(), |_| set);
        let goes = |what, instead| [format!("{what} will be removed in a later version: {instead} (deprecated since 0.25.0)")];
        assert_eq!(said("explain app.py", false), goes("`spidder explain`", "use `spidder why` instead"));
        assert_eq!(said("build app.py --split", false), goes("`--split` of `spidder build`", "leave it out"));
        assert_eq!(said("deploy --split", false), [""; 0]);
        assert_eq!(said("dev", true), goes("the environment variable `SPIDDER_EDITOR`", "set `editor` in `pyproject.toml`"));
    }

    /// Whether `docs/PUBLIC.md` has it. A row with a mistake in its name
    /// would never warn.
    fn is_public(what: What, page: &str) -> bool {
        let section = |title: String| page.split(&format!("## {title}\n")).nth(1).unwrap_or_default().split("\n## ").next().unwrap_or_default();
        let has = |title: &str, line: &str| section(title.to_string()).lines().any(|known| known == line);
        let named = |module: &str, name: &str| {
            let names = section(format!("Names from `{module}`"));
            names.lines().find(|line| line.split('(').next() == Some(name))
        };
        match what {
            What::Name(module, name) => named(module, name).is_some(),
            // An element's line doesn't say what it takes.
            What::Argument(module, name, argument, place) => named(module, name).is_some_and(|line| line == name || {
                let taken = line.trim_end_matches(')').split(['(', ',']).skip(1).map(|one| one.trim().trim_end_matches('='));
                let at = taken.clone().position(|one| one == argument);
                at.is_some() && place.is_none_or(|place| at == Some(place) && taken.take(place).all(|one| !one.starts_with('*')))
            }),
            What::Setting(key) => has("Settings under `[tool.spidder]`", key),
            What::Command(command) => has("Commands", &format!("spidder {command}")),
            What::Flag(command, flag) => has("Commands", &format!("spidder {command} {flag}")),
            What::Variable(name) => has("Environment variables", name),
        }
    }

    #[test]
    fn every_row_names_something_public() {
        let page = include_str!("../../../docs/PUBLIC.md");
        for row in DEPRECATED {
            assert!(is_public(row.what, page), "{:?} is not in docs/PUBLIC.md", row.what);
        }
        for row in ROWS {
            assert!(is_public(row.what, page), "{:?}", row.what);
        }
        for wrong in [
            What::Name("spidder.ui", "Stats"),
            What::Name("spidder", "Stat"),
            What::Argument("spidder.ui", "Badge", "shade", None),
            What::Argument("spidder", "navigate", "replace", Some(2)),
            What::Setting("splits"),
            What::Command("explains"),
            What::Flag("check", "--split"),
            What::Variable("SPIDDER"),
        ] {
            assert!(!is_public(wrong, page), "{wrong:?}");
        }
    }
}
