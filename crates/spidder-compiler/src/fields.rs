//! Fields a `TypedDict` doesn't have: `product["stok"]`, where `Product`
//! has `stock`. Python raises a `KeyError` there and the page fails, so it is
//! worth a warning while the code is written. It is most useful with the
//! file `spidder api` makes: after a field is renamed in the backend, each
//! place that still uses the old name is marked.
//!
//! It follows a typed value from where its type is written, a parameter or
//! a line such as `products: list[Product] | None = data`, through loops,
//! comprehensions, `sorted()` and the like, state, props, and the columns of
//! a `Table`. Three rules keep it from marking code that is right:
//!
//! - **Only a name that doesn't exist.** Reading a field that may be missing
//!   (`NotRequired`) says nothing, and nor does leaving one out.
//! - **Unsure is silent.** A value whose type isn't written, may be one of
//!   two, or comes from something this doesn't follow is `Kind::Unsure`, and
//!   nothing is said about it. So a new case here can only add a mistake by
//!   giving something a kind it doesn't have.
//! - **Code that looks first is right**: `"note" in order`, or a read in a
//!   `try` with an `except KeyError`.
//!
//! It works on the Python, not on the IR: a warning is about what the
//! developer wrote, and changes nothing that is compiled.

use std::collections::{HashMap, HashSet};

use ruff_python_ast::visitor::{self, Visitor};
use ruff_python_ast::{self as ast, Expr, ModModule, Pattern, Stmt};
use ruff_python_parser::Parsed;
use ruff_text_size::{Ranged, TextRange};

use crate::lint::Warning;

/// A file of the project, and where each module it imports is in the list.
pub struct Source<'a> {
    pub text: &'a str,
    pub deps: &'a [(String, usize)],
    /// The component library: nothing in it is marked.
    pub library: bool,
}

/// What a value is known to be.
#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Unsure,
    /// `None`, `[]` or `{}`: whatever stands beside it says what it is.
    Nothing,
    /// Text, a number, a bool.
    Plain,
    /// A `TypedDict`, by its place in `World::types`.
    Dict(usize),
    /// A list, or anything else to loop over.
    List(Box<Kind>),
    /// A dict with any keys, by what its values are.
    Map(Box<Kind>),
    /// A tuple: `enumerate()`, `zip()` and `items()` give them.
    Pair(Vec<Kind>),
    /// A function, by what it takes and what it gives.
    Call(Vec<Kind>, Box<Kind>),
}

use Kind::*;

impl Kind {
    fn list(of: Kind) -> Kind {
        List(Box::new(of))
    }

    /// One or the other. Two different kinds are neither.
    fn or(self, other: Kind) -> Kind {
        match (self, other) {
            (Nothing, one) | (one, Nothing) => one,
            (a, b) if a == b => a,
            _ => Unsure,
        }
    }

    /// What a loop over it gives each time.
    fn each(&self) -> Kind {
        match self {
            List(of) => (**of).clone(),
            Map(_) => Plain,
            _ => Unsure,
        }
    }
}

struct Typed<'a> {
    name: &'a str,
    /// Each field, with the file its type is written in: a base class's is
    /// in the base's.
    fields: Vec<(&'a str, usize, &'a Expr)>,
}

/// Where a file's name comes from.
enum Import<'a> {
    /// Another file of the project, or the component library.
    File(usize, &'a str),
    Spidder(&'a str),
    Other,
}

#[derive(Default)]
struct File<'a> {
    text: &'a str,
    body: &'a [Stmt],
    library: bool,
    imports: HashMap<&'a str, Import<'a>>,
    types: HashMap<&'a str, usize>,
    functions: HashMap<&'a str, &'a ast::StmtFunctionDef>,
    /// `cart: list[Order] = []`, by its type.
    hints: HashMap<&'a str, &'a Expr>,
    /// `Orders = list[Order]`, and any other value given once.
    values: HashMap<&'a str, &'a Expr>,
    /// Names a function changes with `global` or `nonlocal`: any of them may
    /// be something else by the time it is read.
    loose: HashSet<&'a str>,
}

struct World<'a> {
    files: Vec<File<'a>>,
    types: Vec<Typed<'a>>,
}

/// What a name that is called stands for.
enum Called<'a> {
    Type(usize),
    Function(usize, &'a ast::StmtFunctionDef),
}

/// The components of spidder.ui that take `rows=` and the names of their
/// fields, and the parameters that are such names.
const CHARTS: &[&str] = &[
    "BarChart", "LineChart", "AreaChart", "SegmentedBar", "Donut", "Histogram", "Waterfall", "FunnelChart", "GoalBars",
    "ScatterChart", "Heatmap",
];
const CHART_FIELDS: &[&str] = &["x", "y", "name", "value", "goal", "date", "group"];

/// How far a type written with other names is followed.
const DEEPEST: usize = 16;

/// How deep in one expression this looks. Code goes to about 50.
const DEEPEST_CODE: usize = 1000;

/// Room for that many levels, several times over.
const STACK: usize = 32 << 20;

/// The warnings for each file, in the order of `sources`.
///
/// On a thread of its own, with the stack it needs: code that compiles must
/// not fail for a warning. That goes for a mistake in here as well, which in
/// a release is printed, and the build goes on.
pub fn warnings(sources: &[Source]) -> Vec<Vec<Warning>> {
    let nothing = || sources.iter().map(|_| Vec::new()).collect();
    if !sources.iter().any(|source| !source.library && source.text.contains("TypedDict")) {
        return nothing();
    }
    std::thread::scope(|scope| {
        let thread = std::thread::Builder::new().name("fields".into()).stack_size(STACK);
        match thread.spawn_scoped(scope, || check(sources)).map(|thread| thread.join()) {
            Ok(Ok(found)) => found,
            Ok(Err(panic)) if cfg!(debug_assertions) => std::panic::resume_unwind(panic),
            _ => nothing(),
        }
    })
}

fn check(sources: &[Source]) -> Vec<Vec<Warning>> {
    let parsed: Vec<Option<Parsed<ModModule>>> =
        sources.iter().map(|source| ruff_python_parser::parse_module(source.text).ok()).collect();
    let mut world = World { files: Vec::new(), types: Vec::new() };
    for (source, parsed) in sources.iter().zip(&parsed) {
        world.add(source, parsed.as_ref().map_or(&[], |parsed| parsed.suite()));
    }
    let look = |(index, file): (usize, &File)| {
        if file.library {
            return Vec::new();
        }
        let mut check = Check {
            world: &world,
            file: index,
            frames: Vec::new(),
            guarded: HashSet::new(),
            forgiving: 0,
            returns: Unsure,
            depth: 0,
            found: Vec::new(),
        };
        check.module(file.body);
        check.found.sort_by_key(|warning| warning.at);
        check.found.dedup();
        check.found
    };
    world.files.iter().enumerate().map(look).collect()
}

/// The last word of a name: `TypedDict` for `typing.TypedDict`.
fn word(expr: &Expr) -> &str {
    match expr {
        Expr::Name(name) => name.id.as_str(),
        Expr::Attribute(attribute) => attribute.attr.as_str(),
        _ => "",
    }
}

/// The text of a string written as one piece.
fn text(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::StringLiteral(string) => string.as_single_part_string().map(|part| &*part.value),
        _ => None,
    }
}

impl<'a> World<'a> {
    /// Files come after those they import.
    fn add(&mut self, source: &Source<'a>, body: &'a [Stmt]) {
        let index = self.files.len();
        self.files.push(File { text: source.text, body, library: source.library, ..File::default() });
        let mut count = Names::default();
        count.visit_body(body);
        let mut loose = Loose::default();
        loose.visit_body(body);
        let mut functional = Vec::new();
        for stmt in body {
            let file = &mut self.files[index];
            match stmt {
                Stmt::ImportFrom(import) => {
                    let mut module = ".".repeat(import.level as usize);
                    module.push_str(import.module.as_ref().map_or("", |name| name.as_str()));
                    let at = source.deps.iter().find(|(dep, _)| *dep == module).map(|(_, at)| *at);
                    for alias in &import.names {
                        let name = alias.name.as_str();
                        let import = match at {
                            Some(at) => Import::File(at, name),
                            None if module == "spidder" => Import::Spidder(name),
                            None => Import::Other,
                        };
                        file.imports.insert(alias.asname.as_ref().map_or(name, |name| name.as_str()), import);
                    }
                }
                Stmt::Import(import) => {
                    for alias in &import.names {
                        file.imports.insert(alias.asname.as_ref().unwrap_or(&alias.name).as_str(), Import::Other);
                    }
                }
                Stmt::FunctionDef(function) => {
                    file.functions.insert(function.name.as_str(), function);
                }
                Stmt::ClassDef(class) => self.class(index, class),
                Stmt::AnnAssign(line) => {
                    if let Expr::Name(name) = &*line.target {
                        file.hints.insert(name.id.as_str(), &line.annotation);
                    }
                }
                Stmt::Assign(line) => {
                    let [Expr::Name(name)] = line.targets.as_slice() else { continue };
                    if count.found.get(name.id.as_str()) != Some(&1) {
                        continue;
                    }
                    match &*line.value {
                        Expr::Call(call) if word(&call.func) == "TypedDict" => functional.push((name.id.as_str(), call)),
                        value => {
                            file.values.insert(name.id.as_str(), value);
                        }
                    }
                }
                // `type Orders = list[Order]`
                Stmt::TypeAlias(line) if line.type_params.is_none() => {
                    if let Expr::Name(name) = &*line.name {
                        file.values.insert(name.id.as_str(), &line.value);
                    }
                }
                _ => {}
            }
        }
        let file = &mut self.files[index];
        file.hints.retain(|name, _| !loose.0.contains(name));
        file.values.retain(|name, _| !loose.0.contains(name));
        file.loose = loose.0;
        for (name, call) in functional {
            self.functional(index, name, call);
        }
    }

    /// `class Order(TypedDict)`, or one that adds to another. With a base
    /// that isn't known, or `extra_items=`, any field may be there.
    fn class(&mut self, file: usize, class: &'a ast::StmtClassDef) {
        let Some(arguments) = &class.arguments else { return };
        if arguments.keywords.iter().any(|keyword| keyword.arg.as_ref().is_none_or(|name| name == "extra_items")) {
            return;
        }
        let mut fields: Vec<(&'a str, usize, &'a Expr)> = Vec::new();
        let mut typed = false;
        for base in &arguments.args {
            if word(base) == "TypedDict" {
                typed = true;
            } else if let Expr::Name(name) = base
                && let Some(parent) = self.named(file, name.id.as_str(), 0)
            {
                typed = true;
                fields.extend(self.types[parent].fields.iter().copied());
            } else if !matches!(base, Expr::Subscript(generic) if word(&generic.value) == "Generic") {
                return;
            }
        }
        if !typed {
            return;
        }
        for line in &class.body {
            if let Stmt::AnnAssign(line) = line
                && let Expr::Name(name) = &*line.target
            {
                fields.retain(|(field, ..)| *field != name.id.as_str());
                fields.push((name.id.as_str(), file, &line.annotation));
            }
        }
        self.files[file].types.insert(class.name.as_str(), self.types.len());
        self.types.push(Typed { name: class.name.as_str(), fields });
    }

    /// `Line = TypedDict("Line", {"unit-price": float})`.
    fn functional(&mut self, file: usize, name: &'a str, call: &'a ast::ExprCall) {
        let [_, Expr::Dict(dict)] = &*call.arguments.args else { return };
        if call.arguments.keywords.iter().any(|keyword| keyword.arg.as_ref().is_none_or(|name| name == "extra_items")) {
            return;
        }
        let fields: Option<Vec<_>> =
            dict.items.iter().map(|item| Some((text(item.key.as_ref()?)?, file, &item.value))).collect();
        if let Some(fields) = fields {
            self.files[file].types.insert(name, self.types.len());
            self.types.push(Typed { name, fields });
        }
    }

    /// The `TypedDict` that `name` is in `file`.
    fn named(&self, file: usize, name: &str, depth: usize) -> Option<usize> {
        match self.called(file, name, depth)? {
            Called::Type(at) => Some(at),
            Called::Function(..) => None,
        }
    }

    /// What `name` is in `file`, there or where it was imported from.
    fn called(&self, file: usize, name: &str, depth: usize) -> Option<Called<'a>> {
        let here = self.files.get(file)?;
        if let Some(at) = here.types.get(name) {
            return Some(Called::Type(*at));
        }
        if let Some(function) = here.functions.get(name) {
            return Some(Called::Function(file, function));
        }
        match here.imports.get(name) {
            Some(Import::File(from, name)) if depth < DEEPEST => self.called(*from, name, depth + 1),
            _ => None,
        }
    }

    /// The type a name of a file is given where it is made: `cart` in
    /// `cart: list[Order] = []`.
    fn global(&self, file: usize, name: &str, depth: usize) -> Kind {
        let here = &self.files[file];
        match (here.hints.get(name), here.imports.get(name)) {
            (Some(hint), _) => self.hint(file, hint, depth),
            (None, Some(Import::File(from, name))) if depth < DEEPEST => self.global(*from, name, depth + 1),
            _ => Unsure,
        }
    }

    /// The kind a type hint of `file` stands for.
    fn hint(&self, file: usize, hint: &Expr, depth: usize) -> Kind {
        if depth > DEEPEST {
            return Unsure;
        }
        let of = |hint: &Expr| self.hint(file, hint, depth + 1);
        match hint {
            Expr::NoneLiteral(_) => Nothing,
            Expr::StringLiteral(_) => match text(hint).map(ruff_python_parser::parse_expression) {
                Some(Ok(parsed)) => of(parsed.expr()),
                _ => Unsure,
            },
            Expr::Name(name) => {
                let name = name.id.as_str();
                if let Some(at) = self.named(file, name, 0) {
                    return Dict(at);
                }
                self.alias(file, name, depth).unwrap_or(match name {
                    "str" | "int" | "float" | "bool" => Plain,
                    _ => Unsure,
                })
            }
            Expr::BinOp(either) if either.op == ast::Operator::BitOr => of(&either.left).or(of(&either.right)),
            Expr::Subscript(outer) => {
                let inside = &*outer.slice;
                let parts = match inside {
                    Expr::Tuple(parts) => parts.elts.as_slice(),
                    one => std::slice::from_ref(one),
                };
                match (word(&outer.value), parts) {
                    ("Optional" | "NotRequired" | "Required" | "ReadOnly" | "Final", [one]) => of(one),
                    ("Annotated", [one, ..]) => of(one),
                    ("Union", parts) => parts.iter().map(of).reduce(Kind::or).unwrap_or(Unsure),
                    (
                        "list" | "List" | "Sequence" | "Iterable" | "Iterator" | "Collection" | "set" | "Set" | "frozenset",
                        [one],
                    ) => Kind::list(of(one)),
                    ("tuple" | "Tuple", [one, Expr::EllipsisLiteral(_)]) => Kind::list(of(one)),
                    ("tuple" | "Tuple", parts) => Pair(parts.iter().map(of).collect()),
                    ("dict" | "Dict" | "Mapping", [_, value]) => Map(Box::new(of(value))),
                    ("Callable", [Expr::List(takes), gives]) => Call(takes.elts.iter().map(of).collect(), Box::new(of(gives))),
                    _ => Unsure,
                }
            }
            _ => Unsure,
        }
    }

    /// A type under another name: `Orders = list[Order]`.
    fn alias(&self, file: usize, name: &str, depth: usize) -> Option<Kind> {
        let here = &self.files[file];
        if let Some(value) = here.values.get(name) {
            let hint = matches!(value, Expr::Subscript(_) | Expr::BinOp(_) | Expr::Name(_));
            return Some(if hint { self.hint(file, value, depth + 1) } else { Unsure });
        }
        match here.imports.get(name) {
            Some(Import::File(from, name)) if depth < DEEPEST => self.alias(*from, name, depth + 1),
            Some(_) => Some(Unsure),
            None => None,
        }
    }

    fn field(&self, of: usize, name: &str) -> Option<Kind> {
        let (_, file, hint) = self.types[of].fields.iter().find(|(field, ..)| *field == name)?;
        Some(self.hint(*file, hint, 0))
    }

    /// What a function takes, as its hints say.
    fn takes(&self, file: usize, function: &ast::StmtFunctionDef) -> Vec<(String, Kind)> {
        let hint = |one: &ast::Parameter| one.annotation.as_deref().map_or(Unsure, |hint| self.hint(file, hint, 0));
        let given = &function.parameters;
        let plain = given.posonlyargs.iter().chain(&given.args);
        plain.map(|one| (one.parameter.name.to_string(), hint(&one.parameter))).collect()
    }
}

/// How often each name is given a value in a body, functions and classes
/// inside it left out: they have names of their own.
#[derive(Default)]
struct Names<'a> {
    found: HashMap<&'a str, usize>,
    /// How many comprehensions this is in, and how deep in an expression.
    inside: usize,
    depth: usize,
}

impl<'a> Names<'a> {
    fn add(&mut self, name: &'a str) {
        *self.found.entry(name).or_default() += 1;
    }
}

impl<'a> Visitor<'a> for Names<'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(function) => self.add(function.name.as_str()),
            Stmt::ClassDef(class) => self.add(class.name.as_str()),
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_alias(&mut self, alias: &'a ast::Alias) {
        let name = alias.asname.as_ref().unwrap_or(&alias.name).as_str();
        self.add(name.split('.').next().unwrap_or(name));
    }

    fn visit_except_handler(&mut self, handler: &'a ast::ExceptHandler) {
        let ast::ExceptHandler::ExceptHandler(one) = handler;
        if let Some(name) = &one.name {
            self.add(name.as_str());
        }
        visitor::walk_except_handler(self, handler);
    }

    fn visit_pattern(&mut self, pattern: &'a Pattern) {
        let name = match pattern {
            Pattern::MatchAs(one) => one.name.as_ref(),
            Pattern::MatchStar(one) => one.name.as_ref(),
            Pattern::MatchMapping(one) => one.rest.as_ref(),
            _ => None,
        };
        if let Some(name) = name {
            self.add(name.as_str());
        }
        visitor::walk_pattern(self, pattern);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        if self.depth == DEEPEST_CODE {
            return;
        }
        self.depth += 1;
        match expr {
            Expr::Lambda(_) => {}
            // A comprehension's own names stay in it, but not `:=`'s.
            Expr::ListComp(_) | Expr::SetComp(_) | Expr::DictComp(_) | Expr::Generator(_) => {
                self.inside += 1;
                visitor::walk_expr(self, expr);
                self.inside -= 1;
            }
            Expr::Named(named) if self.inside > 0 => {
                if let Expr::Name(name) = &*named.target {
                    self.add(name.id.as_str());
                }
                self.visit_expr(&named.value);
            }
            Expr::Name(name) if name.ctx.is_store() && self.inside == 0 => self.add(name.id.as_str()),
            _ => visitor::walk_expr(self, expr),
        }
        self.depth -= 1;
    }
}

/// The names in every `global` and `nonlocal` of a file.
#[derive(Default)]
struct Loose<'a>(HashSet<&'a str>);

impl<'a> Visitor<'a> for Loose<'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::Global(line) => self.0.extend(line.names.iter().map(|name| name.as_str())),
            Stmt::Nonlocal(line) => self.0.extend(line.names.iter().map(|name| name.as_str())),
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn visit_expr(&mut self, _: &'a Expr) {}
}

/// The names of a function, a lambda or a comprehension.
#[derive(Default)]
struct Frame<'a> {
    names: HashMap<&'a str, Kind>,
    /// Those given a value more than once: which one a line reads isn't
    /// followed.
    many: HashSet<&'a str>,
    /// `columns = [{"key": "id"}]`, for a `Table`.
    lists: HashMap<&'a str, &'a Expr>,
}

struct Check<'w, 'a> {
    world: &'w World<'a>,
    file: usize,
    frames: Vec<Frame<'a>>,
    /// Fields the code has looked for: `"note" in order`.
    guarded: HashSet<&'a str>,
    /// How many `try`s that catch a `KeyError` this is in.
    forgiving: usize,
    returns: Kind,
    /// How deep in an expression this is.
    depth: usize,
    found: Vec<Warning>,
}

impl<'a> Visitor<'a> for Check<'_, 'a> {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        self.line(stmt);
    }

    fn visit_expr(&mut self, expr: &'a Expr) {
        self.kind(expr, &Unsure);
    }

    fn visit_annotation(&mut self, _: &'a Expr) {}
}

impl<'a> Check<'_, 'a> {
    /// The lines of a file first, then its functions, which run later.
    fn module(&mut self, body: &'a [Stmt]) {
        let (later, now): (Vec<&Stmt>, Vec<&Stmt>) =
            body.iter().partition(|stmt| matches!(stmt, Stmt::FunctionDef(_) | Stmt::ClassDef(_)));
        let mut count = Names::default();
        now.iter().for_each(|stmt| count.visit_stmt(stmt));
        let File { imports, types, .. } = &self.world.files[self.file];
        count.found.retain(|name, _| !imports.contains_key(name) && !types.contains_key(name));
        self.enter(count);
        now.into_iter().for_each(|stmt| self.line(stmt));
        for stmt in later {
            match stmt {
                Stmt::FunctionDef(function) => self.define(function),
                other => self.line(other),
            }
        }
        self.frames.pop();
    }

    /// A new frame, in which each name is unsure until its line is read.
    fn enter(&mut self, count: Names<'a>) {
        let mut frame = Frame::default();
        for (name, times) in count.found {
            frame.names.insert(name, Unsure);
            if times > 1 {
                frame.many.insert(name);
            }
        }
        self.frames.push(frame);
    }

    fn hint(&self, hint: Option<&Expr>) -> Kind {
        hint.map_or(Unsure, |hint| self.world.hint(self.file, hint, 0))
    }

    /// Whether `expr` is spidder's own `name`.
    fn is_spidder(&self, expr: &Expr, name: &str) -> bool {
        let Expr::Name(called) = expr else { return false };
        matches!(self.world.files[self.file].imports.get(called.id.as_str()), Some(Import::Spidder(real)) if *real == name)
    }

    fn local(&self, name: &str) -> Option<&Kind> {
        self.frames.iter().rev().find_map(|frame| frame.names.get(name))
    }

    fn lookup(&self, name: &str) -> Kind {
        self.local(name).cloned().unwrap_or_else(|| self.world.global(self.file, name, 0))
    }

    /// Whether `of` has the field `name`, and a warning if it doesn't.
    fn has(&mut self, at: TextRange, of: usize, name: &str) -> bool {
        let typed = &self.world.types[of];
        if typed.fields.iter().any(|(field, ..)| *field == name) {
            return true;
        }
        if self.forgiving > 0 || self.guarded.contains(name) {
            return false;
        }
        let fields = || typed.fields.iter().map(|(field, ..)| *field);
        let near = closest(name, fields());
        let mut message = format!("`{}` has no field `{}`", typed.name, shown(name));
        if !near.is_empty() {
            let near: Vec<String> = near.iter().map(|field| format!("`{}`", shown(field))).collect();
            message.push_str(&format!(", did you mean {}?", near.join(" or ")));
        } else if fields().next().is_some() {
            const MOST: usize = 8;
            let some: Vec<String> = fields().take(MOST).map(|field| format!("`{}`", shown(field))).collect();
            let more = fields().count().saturating_sub(MOST);
            let more = if more > 0 { format!(" and {more} more") } else { String::new() };
            message.push_str(&format!(". It has {}{more}", some.join(", ")));
        }
        // What to write in its place, quotes and all, for the editor.
        let written = &self.world.files[self.file].text[at];
        let suggestion = match near.as_slice() {
            [near] if near.chars().all(|c| c.is_alphanumeric() || "_- ".contains(c)) => ["", "\"", "'"]
                .iter()
                .find(|quote| written == format!("{quote}{name}{quote}"))
                .map(|quote| format!("{quote}{near}{quote}")),
            _ => None,
        };
        self.found.push(Warning { at: at.start().to_u32(), code: "unknown-field", message, suggestion });
        false
    }

    // --- What an expression is ---------------------------------------------

    /// What `expr` is, looking at every part of it once. `expected` is what
    /// it is given to: a dict written there must have that type's fields.
    fn kind(&mut self, expr: &'a Expr, expected: &Kind) -> Kind {
        if self.depth == DEEPEST_CODE {
            return Unsure;
        }
        self.depth += 1;
        let kind = self.kind_of(expr, expected);
        self.depth -= 1;
        kind
    }

    fn kind_of(&mut self, expr: &'a Expr, expected: &Kind) -> Kind {
        match expr {
            Expr::NoneLiteral(_) => Nothing,
            Expr::StringLiteral(_) | Expr::NumberLiteral(_) | Expr::BooleanLiteral(_) | Expr::BytesLiteral(_) => Plain,
            Expr::FString(_) => {
                visitor::walk_expr(self, expr);
                Plain
            }
            Expr::Name(name) => self.lookup(name.id.as_str()),
            Expr::Named(named) => {
                let kind = self.kind(&named.value, expected);
                self.bind(&named.target, kind.clone());
                kind
            }
            Expr::Subscript(subscript) => {
                let base = self.kind(&subscript.value, &Unsure);
                let index = &*subscript.slice;
                if let (Dict(of), Some(name)) = (&base, text(index)) {
                    let known = self.has(index.range(), *of, name);
                    return if known { self.world.field(*of, name).unwrap_or(Unsure) } else { Unsure };
                }
                self.kind(index, &Unsure);
                match base {
                    List(_) if matches!(index, Expr::Slice(_)) => base,
                    List(of) | Map(of) => *of,
                    Pair(parts) => number(index).and_then(|at| parts.into_iter().nth(at)).unwrap_or(Unsure),
                    _ => Unsure,
                }
            }
            // In the order Python reads them, so `"note" in order and
            // order["note"]` has looked first.
            Expr::BoolOp(all) => {
                let kinds: Vec<Kind> = all.values.iter().map(|value| self.kind(value, expected)).collect();
                match all.op {
                    ast::BoolOp::And => kinds.into_iter().next_back().unwrap_or(Unsure),
                    ast::BoolOp::Or => kinds.into_iter().reduce(Kind::or).unwrap_or(Unsure),
                }
            }
            Expr::If(either) => {
                self.kind(&either.test, &Unsure);
                let then = self.kind(&either.body, expected);
                then.or(self.kind(&either.orelse, expected))
            }
            Expr::Compare(compare) => {
                for (operator, pair) in compare.ops.iter().zip(compare.operands.windows(2)) {
                    if matches!(operator, ast::CmpOp::In | ast::CmpOp::NotIn)
                        && let Some(name) = text(&pair[0])
                    {
                        self.guarded.insert(name);
                    }
                }
                visitor::walk_expr(self, expr);
                Plain
            }
            Expr::List(list) => self.items(&list.elts, expected),
            Expr::Set(set) => self.items(&set.elts, expected),
            Expr::Tuple(tuple) => match expected {
                List(_) => self.items(&tuple.elts, expected),
                Pair(each) => {
                    let each = tuple.elts.iter().zip(each.iter().chain(std::iter::repeat(&Unsure)));
                    Pair(each.map(|(one, expected)| self.kind(one, expected)).collect())
                }
                _ => Pair(tuple.elts.iter().map(|one| self.kind(one, &Unsure)).collect()),
            },
            Expr::Dict(dict) => self.dict(dict, expected),
            Expr::ListComp(comp) => self.loops(&comp.generators, |this| Kind::list(this.kind(&comp.elt, &expected.each_of_list()))),
            Expr::SetComp(comp) => self.loops(&comp.generators, |this| Kind::list(this.kind(&comp.elt, &expected.each_of_list()))),
            Expr::Generator(comp) => self.loops(&comp.generators, |this| Kind::list(this.kind(&comp.elt, &expected.each_of_list()))),
            Expr::DictComp(comp) => self.loops(&comp.generators, |this| {
                if let Some(key) = &comp.key {
                    this.kind(key, &Unsure);
                }
                let value = if let Map(value) = expected { &**value } else { &Unsure };
                Map(Box::new(this.kind(&comp.value, value)))
            }),
            Expr::Lambda(lambda) => self.lambda(lambda, expected),
            Expr::Call(call) => self.call(call),
            _ => {
                visitor::walk_expr(self, expr);
                Unsure
            }
        }
    }

    /// A list written out, or a set.
    fn items(&mut self, items: &'a [Expr], expected: &Kind) -> Kind {
        let inside = expected.each_of_list();
        let mut all = Nothing;
        for item in items {
            let one = match item {
                Expr::Starred(starred) => self.kind(&starred.value, expected).each(),
                item => self.kind(item, &inside),
            };
            all = all.or(one);
        }
        match expected {
            List(_) => expected.clone(),
            _ if items.is_empty() => Nothing,
            _ => Kind::list(all),
        }
    }

    fn dict(&mut self, dict: &'a ast::ExprDict, expected: &Kind) -> Kind {
        for item in &dict.items {
            let Some(key) = &item.key else {
                self.kind(&item.value, &Unsure);
                continue;
            };
            let value = match (expected, text(key)) {
                (Dict(of), Some(name)) if self.has(key.range(), *of, name) => self.world.field(*of, name).unwrap_or(Unsure),
                (Map(value), _) => (**value).clone(),
                _ => Unsure,
            };
            self.kind(key, &Unsure);
            self.kind(&item.value, &value);
        }
        match expected {
            Dict(_) | Map(_) => expected.clone(),
            _ if dict.items.is_empty() => Nothing,
            _ => Unsure,
        }
    }

    /// The `for`s and `if`s of a comprehension, then what it makes.
    fn loops(&mut self, each: &'a [ast::Comprehension], make: impl FnOnce(&mut Self) -> Kind) -> Kind {
        let guarded = self.guarded.clone();
        self.frames.push(Frame::default());
        for one in each {
            let of = self.kind(&one.iter, &Unsure).each();
            self.bind(&one.target, of);
            for test in &one.ifs {
                self.kind(test, &Unsure);
            }
        }
        let made = make(self);
        self.frames.pop();
        self.guarded = guarded;
        made
    }

    fn lambda(&mut self, lambda: &'a ast::ExprLambda, expected: &Kind) -> Kind {
        let (takes, gives) = match expected {
            Call(takes, gives) => (takes.as_slice(), &**gives),
            _ => (&[][..], &Unsure),
        };
        let mut frame = Frame::default();
        let mut params = Vec::new();
        if let Some(given) = &lambda.parameters {
            for (i, one) in given.posonlyargs.iter().chain(&given.args).chain(&given.kwonlyargs).enumerate() {
                // `lambda row=row: ...` keeps the row it was made with.
                let default = one.default.as_ref().map(|default| self.kind(default, &Unsure));
                let kind = takes.get(i).cloned().or(default).unwrap_or(Unsure);
                params.push(kind.clone());
                frame.names.insert(one.parameter.name.as_str(), kind);
            }
            for one in given.vararg.iter().chain(&given.kwarg) {
                frame.names.insert(one.name.as_str(), Unsure);
            }
        }
        let guarded = self.guarded.clone();
        self.frames.push(frame);
        let made = self.kind(&lambda.body, gives);
        self.frames.pop();
        self.guarded = guarded;
        Call(params, Box::new(made))
    }

    // --- Calls ---------------------------------------------------------------

    fn call(&mut self, call: &'a ast::ExprCall) -> Kind {
        let given = &call.arguments;
        match &*call.func {
            Expr::Attribute(method) => {
                let base = self.kind(&method.value, &Unsure);
                self.method(base, method.attr.as_str(), given)
            }
            Expr::Name(name) => {
                let name = name.id.as_str();
                // A setter, a prop that is a function, or a function here.
                if let Some(local) = self.local(name).cloned() {
                    let (takes, gives) = if let Call(takes, gives) = local { (takes, *gives) } else { (Vec::new(), Unsure) };
                    self.arguments(given, &takes);
                    return gives;
                }
                match self.world.called(self.file, name, 0) {
                    Some(Called::Type(of)) => self.made(of, given),
                    Some(Called::Function(file, function)) => self.function(file, function, given),
                    None if self.world.files[self.file].imports.contains_key(name) => {
                        self.arguments(given, &[]);
                        Unsure
                    }
                    None => self.builtin(name, given),
                }
            }
            func => {
                self.kind(func, &Unsure);
                self.arguments(given, &[]);
                Unsure
            }
        }
    }

    /// Each argument, given to what `takes` says of its place.
    fn arguments(&mut self, given: &'a ast::Arguments, takes: &[Kind]) -> Vec<Kind> {
        let mut known = true;
        let mut kinds = Vec::new();
        for (i, one) in given.args.iter().enumerate() {
            known &= !matches!(one, Expr::Starred(_));
            kinds.push(self.kind(one, takes.get(i).filter(|_| known).unwrap_or(&Unsure)));
        }
        for keyword in &given.keywords {
            self.kind(&keyword.value, &Unsure);
        }
        kinds
    }

    /// `Order(id=1)`. A keyword that isn't a field is an error already.
    fn made(&mut self, of: usize, given: &'a ast::Arguments) -> Kind {
        for one in &given.args {
            self.kind(one, &Dict(of));
        }
        for keyword in &given.keywords {
            let expected = keyword.arg.as_ref().and_then(|name| self.world.field(of, name.as_str())).unwrap_or(Unsure);
            self.kind(&keyword.value, &expected);
        }
        Dict(of)
    }

    /// A function or component of the project, or of the library.
    fn function(&mut self, file: usize, function: &'a ast::StmtFunctionDef, given: &'a ast::Arguments) -> Kind {
        let mut takes = self.world.takes(file, function);
        let places = takes.len();
        for one in &function.parameters.kwonlyargs {
            let hint = one.parameter.annotation.as_deref();
            takes.push((one.parameter.name.to_string(), hint.map_or(Unsure, |hint| self.world.hint(file, hint, 0))));
        }
        let mut named: HashMap<String, (&'a Expr, Kind)> = HashMap::new();
        let mut known = true;
        for (i, one) in given.args.iter().enumerate() {
            known &= !matches!(one, Expr::Starred(_));
            let place = takes.get(i).filter(|_| known && i < places);
            let kind = self.kind(one, place.map_or(&Unsure, |(_, kind)| kind));
            if let Some((name, _)) = place {
                named.insert(name.clone(), (one, kind));
            }
        }
        for keyword in &given.keywords {
            let place = keyword.arg.as_ref().and_then(|name| takes.iter().find(|(one, _)| *one == name.as_str()));
            let kind = self.kind(&keyword.value, place.map_or(&Unsure, |(_, kind)| kind));
            if let Some((name, _)) = place {
                named.insert(name.clone(), (&keyword.value, kind));
            }
        }
        if self.world.files[file].library {
            self.shows_rows(function.name.as_str(), &named);
        }
        function.returns.as_deref().map_or(Unsure, |hint| self.world.hint(file, hint, 0))
    }

    /// `Table([{"key": "total"}], orders)` and `BarChart(orders, x="month")`:
    /// fields of a row, named as text.
    fn shows_rows(&mut self, component: &str, given: &HashMap<String, (&'a Expr, Kind)>) {
        let Some(Dict(of)) = given.get("rows").map(|(_, rows)| rows.each()) else { return };
        if component == "Table" && !given.contains_key("cell") {
            let columns = given.get("columns").and_then(|(columns, _)| self.written(columns));
            for column in columns.into_iter().flatten() {
                let Expr::Dict(column) = column else { continue };
                for item in &column.items {
                    if item.key.as_ref().and_then(text) == Some("key")
                        && let Some(name) = text(&item.value)
                    {
                        self.has(item.value.range(), of, name);
                    }
                }
            }
        } else if CHARTS.contains(&component) {
            for one in CHART_FIELDS {
                let Some((value, _)) = given.get(*one) else { continue };
                let several = self.written(value).unwrap_or(std::slice::from_ref(value));
                for value in several {
                    if let Some(name) = text(value).filter(|name| !name.is_empty()) {
                        self.has(value.range(), of, name);
                    }
                }
            }
        }
    }

    /// The parts of a list written here, or under a name of this file.
    fn written(&self, expr: &'a Expr) -> Option<&'a [Expr]> {
        let list = match expr {
            Expr::Name(name) => {
                let name = name.id.as_str();
                let frame = self.frames.iter().rev().find(|frame| frame.names.contains_key(name))?;
                *frame.lists.get(name)?
            }
            other => other,
        };
        if let Expr::List(list) = list { Some(&list.elts) } else { None }
    }

    fn method(&mut self, base: Kind, method: &str, given: &'a ast::Arguments) -> Kind {
        match (&base, method) {
            (Dict(of), "get" | "pop" | "setdefault") => {
                let [first, rest @ ..] = &*given.args else { return Unsure };
                let Some(name) = text(first) else {
                    self.arguments(given, &[]);
                    return Unsure;
                };
                let field = if self.has(first.range(), *of, name) { self.world.field(*of, name).unwrap_or(Unsure) } else { Unsure };
                rest.iter().fold(field.clone(), |all, default| all.or(self.kind(default, &field)))
            }
            (Dict(of), "update") => {
                self.made(*of, given);
                Unsure
            }
            (Map(of), "get" | "pop" | "setdefault") => {
                let kinds = self.arguments(given, &[Unsure, (**of).clone()]);
                kinds.into_iter().skip(1).fold((**of).clone(), Kind::or)
            }
            (Map(of), "values" | "items" | "keys") => match method {
                "values" => List(of.clone()),
                "items" => Kind::list(Pair(vec![Plain, (**of).clone()])),
                _ => Kind::list(Plain),
            },
            (List(of), "append" | "add" | "remove" | "index" | "count" | "discard") => {
                self.arguments(given, std::slice::from_ref(&**of));
                Unsure
            }
            (List(of), "insert") => {
                self.arguments(given, &[Unsure, (**of).clone()]);
                Unsure
            }
            (List(of), "pop") => {
                self.arguments(given, &[]);
                (**of).clone()
            }
            (List(of), "sort") => {
                self.with_key(given, of);
                Unsure
            }
            (List(_) | Map(_), "extend" | "update") => {
                self.arguments(given, std::slice::from_ref(&base));
                Unsure
            }
            (Dict(_) | List(_) | Map(_), "copy") => base,
            _ => {
                self.arguments(given, &[]);
                Unsure
            }
        }
    }

    /// The keywords of `sorted()` and the like: `key=` takes one of them.
    fn with_key(&mut self, given: &'a ast::Arguments, each: &Kind) -> Kind {
        let mut default = Nothing;
        for keyword in &given.keywords {
            match keyword.arg.as_ref().map(|name| name.as_str()) {
                Some("key") => {
                    self.kind(&keyword.value, &Call(vec![each.clone()], Box::new(Unsure)));
                }
                Some("default") => default = self.kind(&keyword.value, each),
                _ => {
                    self.kind(&keyword.value, &Unsure);
                }
            }
        }
        default
    }

    /// Python's own functions that give back what they are given.
    fn builtin(&mut self, name: &str, given: &'a ast::Arguments) -> Kind {
        let starred = given.args.iter().any(|one| matches!(one, Expr::Starred(_)));
        match (name, &*given.args) {
            _ if starred => {}
            ("sorted", [one]) => {
                let each = self.kind(one, &Unsure).each();
                self.with_key(given, &each);
                return Kind::list(each);
            }
            ("min" | "max", [first, rest @ ..]) => {
                let first = self.kind(first, &Unsure);
                let each = if rest.is_empty() { first.each() } else { rest.iter().fold(first, |all, one| all.or(self.kind(one, &Unsure))) };
                let default = self.with_key(given, &each);
                return each.or(default);
            }
            ("filter" | "map", [test, rest @ ..]) if !rest.is_empty() && given.keywords.is_empty() => {
                let each: Vec<Kind> = rest.iter().map(|one| self.kind(one, &Unsure).each()).collect();
                let made = self.kind(test, &Call(each.clone(), Box::new(Unsure)));
                return Kind::list(match (name, made) {
                    ("filter", _) => each.into_iter().next().unwrap_or(Unsure),
                    (_, Call(_, gives)) => *gives,
                    _ => Unsure,
                });
            }
            ("list" | "tuple" | "set" | "frozenset" | "reversed" | "iter", [one]) => {
                return Kind::list(self.kind(one, &Unsure).each());
            }
            ("next", [one, default @ ..]) => {
                let each = self.kind(one, &Unsure).each();
                return default.iter().fold(each, |all, one| all.or(self.kind(one, &Unsure)));
            }
            ("enumerate", [one, rest @ ..]) => {
                let each = self.kind(one, &Unsure).each();
                rest.iter().for_each(|one| {
                    self.kind(one, &Unsure);
                });
                return Kind::list(Pair(vec![Plain, each]));
            }
            ("zip", _) => {
                let each = self.arguments(given, &[]).iter().map(Kind::each).collect();
                return Kind::list(Pair(each));
            }
            _ => {}
        }
        self.arguments(given, &[]);
        if matches!(name, "str" | "int" | "float" | "bool" | "len" | "round" | "abs") { Plain } else { Unsure }
    }

    // --- Lines ---------------------------------------------------------------

    fn bind(&mut self, target: &'a Expr, kind: Kind) {
        match target {
            Expr::Name(name) => {
                let name = name.id.as_str();
                let loose = self.world.files[self.file].loose.contains(name);
                let frame = self.frames.last_mut().expect("a frame");
                frame.names.insert(name, if loose { Unsure } else { kind });
            }
            Expr::Tuple(ast::ExprTuple { elts, .. }) | Expr::List(ast::ExprList { elts, .. }) => {
                let starred = elts.iter().any(|one| matches!(one, Expr::Starred(_)));
                for (i, one) in elts.iter().enumerate() {
                    let part = match &kind {
                        Pair(parts) if !starred => parts.get(i).cloned().unwrap_or(Unsure),
                        List(of) if !matches!(one, Expr::Starred(_)) => (**of).clone(),
                        _ => Unsure,
                    };
                    self.bind(one, part);
                }
            }
            Expr::Starred(starred) => self.bind(&starred.value, Unsure),
            other => {
                self.kind(other, &Unsure);
            }
        }
    }

    fn body(&mut self, body: &'a [Stmt]) {
        body.iter().for_each(|stmt| self.line(stmt));
    }

    fn line(&mut self, stmt: &'a Stmt) {
        match stmt {
            Stmt::FunctionDef(function) => {
                let takes = self.world.takes(self.file, function).into_iter().map(|(_, kind)| kind).collect();
                let kind = Call(takes, Box::new(self.hint(function.returns.as_deref())));
                let frame = self.frames.last_mut().expect("a frame");
                let sure = !frame.many.contains(function.name.as_str());
                frame.names.insert(function.name.as_str(), if sure { kind } else { Unsure });
                self.define(function);
            }
            Stmt::ClassDef(class) => {
                for line in &class.body {
                    if let Stmt::FunctionDef(function) = line {
                        self.define(function);
                    }
                }
            }
            Stmt::AnnAssign(line) => {
                let kind = self.hint(Some(&line.annotation));
                if let Some(value) = &line.value {
                    self.kind(value, &kind);
                }
                if matches!(&*line.target, Expr::Name(_)) {
                    self.bind(&line.target, kind);
                }
            }
            Stmt::Assign(line) => self.assign(line),
            Stmt::AugAssign(line) => {
                let target = self.kind(&line.target, &Unsure);
                self.kind(&line.value, &target);
            }
            Stmt::For(line) => {
                let each = self.kind(&line.iter, &Unsure).each();
                self.bind(&line.target, each);
                self.body(&line.body);
                self.body(&line.orelse);
            }
            Stmt::Return(line) => {
                if let Some(value) = &line.value {
                    let returns = self.returns.clone();
                    self.kind(value, &returns);
                }
            }
            Stmt::With(line) => {
                let mut forgiving = false;
                for item in &line.items {
                    self.kind(&item.context_expr, &Unsure);
                    // `with raises(KeyError):`, in a test.
                    forgiving |= matches!(&item.context_expr, Expr::Call(call) if matches!(word(&call.func), "raises" | "suppress"));
                    if let Some(name) = &item.optional_vars {
                        self.bind(name, Unsure);
                    }
                }
                self.forgiving += usize::from(forgiving);
                self.body(&line.body);
                self.forgiving -= usize::from(forgiving);
            }
            Stmt::Try(line) => {
                let caught = |handler: &ast::ExceptHandler| {
                    let ast::ExceptHandler::ExceptHandler(one) = handler;
                    let is = |error: &Expr| matches!(word(error), "KeyError" | "LookupError" | "Exception" | "BaseException");
                    match one.type_.as_deref() {
                        None => true,
                        Some(Expr::Tuple(several)) => several.elts.iter().any(is),
                        Some(one) => is(one),
                    }
                };
                let forgiving = usize::from(line.handlers.iter().any(caught));
                self.forgiving += forgiving;
                self.body(&line.body);
                self.forgiving -= forgiving;
                for ast::ExceptHandler::ExceptHandler(handler) in &line.handlers {
                    if let Some(name) = &handler.name {
                        self.frames.last_mut().expect("a frame").names.insert(name.as_str(), Unsure);
                    }
                    self.body(&handler.body);
                }
                self.body(&line.orelse);
                self.body(&line.finalbody);
            }
            Stmt::Match(line) => {
                self.kind(&line.subject, &Unsure);
                for case in &line.cases {
                    let mut names = Names::default();
                    names.visit_pattern(&case.pattern);
                    let frame = self.frames.last_mut().expect("a frame");
                    frame.names.extend(names.found.into_keys().map(|name| (name, Unsure)));
                    if let Some(guard) = &case.guard {
                        self.kind(guard, &Unsure);
                    }
                    self.body(&case.body);
                }
            }
            Stmt::Import(_) | Stmt::ImportFrom(_) | Stmt::TypeAlias(_) => {}
            _ => visitor::walk_stmt(self, stmt),
        }
    }

    fn assign(&mut self, line: &'a ast::StmtAssign) {
        // `form, set_form = state(Customer(name=""))`: the setter takes what
        // the state holds.
        if let ([Expr::Tuple(pair)], Expr::Call(call)) = (line.targets.as_slice(), &*line.value)
            && let [value, setter] = pair.elts.as_slice()
            && self.is_spidder(&call.func, "state")
        {
            let held = match self.arguments(&call.arguments, &[]).into_iter().next() {
                Some(kind @ (Dict(_) | List(_) | Map(_))) => kind,
                _ => Unsure,
            };
            self.bind(value, held.clone());
            self.bind(setter, Call(vec![held], Box::new(Unsure)));
            return;
        }
        // `order["customer"] = {...}` gives a field its type's dict.
        let place = match line.targets.as_slice() {
            [target @ Expr::Subscript(_)] => self.kind(target, &Unsure),
            _ => Unsure,
        };
        let kind = self.kind(&line.value, &place);
        for target in &line.targets {
            match target {
                Expr::Name(name) => {
                    let name = name.id.as_str();
                    let frame = self.frames.last_mut().expect("a frame");
                    let sure = !frame.many.contains(name);
                    if sure && matches!(&*line.value, Expr::List(_)) {
                        frame.lists.insert(name, &line.value);
                    }
                    self.bind(target, if sure { kind.clone() } else { Unsure });
                }
                Expr::Subscript(_) if line.targets.len() == 1 => {}
                target => {
                    // `a, b = b, a`: any of them may be given a value twice.
                    self.bind(target, kind.clone());
                    let frame = self.frames.last_mut().expect("a frame");
                    let mut names = Names::default();
                    names.visit_expr(target);
                    for name in names.found.into_keys().filter(|name| frame.many.contains(name)) {
                        frame.names.insert(name, Unsure);
                    }
                }
            }
        }
    }

    /// A function's body, with its parameters as its hints say.
    fn define(&mut self, function: &'a ast::StmtFunctionDef) {
        let given = &function.parameters;
        for decorator in &function.decorator_list {
            self.kind(&decorator.expression, &Unsure);
        }
        let mut params: Vec<(&'a str, Kind)> = Vec::new();
        for one in given.posonlyargs.iter().chain(&given.args).chain(&given.kwonlyargs) {
            let kind = self.hint(one.parameter.annotation.as_deref());
            if let Some(default) = &one.default {
                self.kind(default, &kind);
            }
            params.push((one.parameter.name.as_str(), kind));
        }
        if let Some(rest) = &given.vararg {
            params.push((rest.name.as_str(), Kind::list(self.hint(rest.annotation.as_deref()))));
        }
        if let Some(rest) = &given.kwarg {
            params.push((rest.name.as_str(), Map(Box::new(self.hint(rest.annotation.as_deref())))));
        }
        let mut count = Names::default();
        count.visit_body(&function.body);
        // One that is given another value may be that wherever it is read.
        params.retain(|(name, _)| !count.found.contains_key(name));
        let guarded = self.guarded.clone();
        let gives = self.hint(function.returns.as_deref());
        let returns = std::mem::replace(&mut self.returns, gives);
        let forgiving = std::mem::take(&mut self.forgiving);
        self.enter(count);
        let loose = &self.world.files[self.file].loose;
        let frame = self.frames.last_mut().expect("a frame");
        frame.names.extend(params.into_iter().map(|(name, kind)| (name, if loose.contains(name) { Unsure } else { kind })));
        self.body(&function.body);
        self.frames.pop();
        self.returns = returns;
        self.guarded = guarded;
        self.forgiving = forgiving;
    }
}

impl Kind {
    /// What a list written where this is expected should hold.
    fn each_of_list(&self) -> Kind {
        if let List(of) = self { (**of).clone() } else { Unsure }
    }
}

/// A whole number written out: the 1 of `pair[1]`.
fn number(expr: &Expr) -> Option<usize> {
    let Expr::NumberLiteral(ast::ExprNumberLiteral { value: ast::Number::Int(number), .. }) = expr else { return None };
    number.as_usize()
}

/// The fields that `name` may stand for, the closest first: one, or a few
/// that are as likely as each other.
///
/// Most names that are gone were renamed in the backend, not misspelt here,
/// so this looks first at how fields are renamed: `inStock` to `in_stock`,
/// `tag` to `tags`, and a word more or less, `stock` to `in_stock`. Then for
/// a misspelling. With nothing close it is empty: a wrong guess is worse than
/// a list of the fields.
fn closest<'f>(name: &str, fields: impl Iterator<Item = &'f str>) -> Vec<&'f str> {
    const LONGEST: usize = 80;
    let fields: Vec<&str> = fields.filter(|field| field.len() <= LONGEST).collect();
    if name.is_empty() || name.len() > LONGEST {
        return Vec::new();
    }
    let ours = words(name);
    let joined = ours.concat();
    let plural = |a: &str, b: &str| a.strip_suffix('s') == Some(b) || a.strip_suffix("es") == Some(b);
    let one = |is: &dyn Fn(&str) -> bool| fields.iter().copied().find(|field| is(&words(field).concat()));
    if let Some(same) = one(&|theirs| theirs == joined).or_else(|| one(&|theirs| plural(theirs, &joined) || plural(&joined, theirs))) {
        return vec![same];
    }
    let within = |few: &[String], many: &[String]| !few.is_empty() && few.iter().all(|word| many.contains(word));
    let mut renamed: Vec<&str> = fields
        .iter()
        .copied()
        .filter(|field| {
            let theirs = words(field);
            within(&ours, &theirs) || within(&theirs, &ours)
        })
        .collect();
    if !renamed.is_empty() {
        renamed.truncate(3);
        return renamed;
    }
    if let Some(near) = crate::error::closest(name, fields.iter().copied()) {
        return fields.into_iter().filter(|field| *field == near).collect();
    }
    let long = |text: &str| text.chars().count() >= 4;
    let alike = |field: &str| {
        let theirs = words(field).concat();
        if !long(&joined) || !long(&theirs) {
            0.0
        } else if theirs.starts_with(&joined) || joined.starts_with(&theirs) {
            1.0
        } else {
            in_common(&joined, &theirs)
        }
    };
    let best = fields.iter().copied().map(|field| (alike(field), field)).filter(|(alike, _)| *alike >= 0.75);
    best.reduce(|best, one| if one.0 > best.0 { one } else { best }).map(|(_, field)| field).into_iter().collect()
}

/// The words of a name, in small letters: `unitPrice`, `unit_price` and
/// `unit-price` are all `unit` and `price`.
fn words(name: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    let mut small = false;
    for c in name.chars() {
        if !c.is_alphanumeric() || (c.is_uppercase() && small) {
            words.push(String::new());
        }
        if c.is_alphanumeric() {
            words.last_mut().expect("a word").extend(c.to_lowercase());
        }
        small = c.is_lowercase() || c.is_numeric();
    }
    words.retain(|word| !word.is_empty());
    words
}

/// How much of two names is the same letters in the same order, from 0 to 1.
fn in_common(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut row = vec![0usize; b.len() + 1];
    for one in &a {
        let mut before = 0;
        for (j, other) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = if one == other { before + 1 } else { above.max(row[j]) };
            before = above;
        }
    }
    2.0 * row[b.len()] as f64 / (a.len() + b.len()).max(1) as f64
}

/// A field's name for a message. A backend's description may hold any text,
/// and this is printed in a terminal: nothing in it may act there.
fn shown(name: &str) -> String {
    const MOST: usize = 60;
    let plain = |c: char| !c.is_control() && !matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}');
    let mut out: String =
        name.chars().take(MOST).map(|c| if plain(c) { c.to_string() } else { c.escape_unicode().to_string() }).collect();
    if name.chars().count() > MOST {
        out.push_str("...");
    }
    out
}
