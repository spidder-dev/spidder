//! Test files: `def test_...()` functions that put components on a page,
//! act on it and `assert` what it shows, using `spidder.testing`.
//!
//! A test is a helper with three more things it can do: call the test
//! runtime (`testing.js`), `assert`, and wait. What acts on the page or finds
//! on it waits for the page to settle, so a test is an async function and
//! each such call is awaited; the Python reads as plain steps. A read, such
//! as `el.text`, does not wait.
//!
//! The other helpers of a test file can do the same, so tests share steps
//! (`add_todo(screen, "Milk")`). One that waits is async and awaited where
//! it is called; one that does not stays a plain function.
//!
//! Only a file named like a test (`test_*.py`, `*_test.py`) is read this
//! way, so an app's helper named `test_connection` stays a helper.

use super::*;
use crate::ir::{Assertion, Statement, TestCall};
use ruff_python_ast::visitor::{self, Visitor};

/// A function a test file can import from `spidder.testing`.
pub(super) struct Testing {
    pub(super) python: &'static str,
    /// Its function in the test runtime.
    runtime: &'static str,
    /// The fewest and most arguments by position.
    fewest: usize,
    most: usize,
    /// The keyword arguments it takes.
    keywords: &'static [&'static str],
    /// Whether it waits for the page, so is awaited.
    waits: bool,
}

const fn testing(
    python: &'static str,
    runtime: &'static str,
    fewest: usize,
    most: usize,
    keywords: &'static [&'static str],
    waits: bool,
) -> Testing {
    Testing { python, runtime, fewest, most, keywords, waits }
}

pub(super) const TESTING: &[Testing] = &[
    testing("render", "render", 1, 1, &["url", "theme"], true),
    testing("click", "click", 1, 1, &[], true),
    testing("fill", "fill", 2, 2, &[], true),
    testing("choose", "choose", 2, 2, &[], true),
    testing("check", "check", 1, 2, &[], true),
    testing("press", "press", 2, 2, &[], true),
    testing("submit", "submit", 1, 1, &[], true),
    // `scroll(box, 400)`: how far down an element that scrolls is.
    testing("scroll", "scroll", 2, 2, &[], true),
    // `pick(field, "a.png", "b.png")`: any number of files.
    testing("pick", "pick", 2, usize::MAX, &["type"], true),
    // `fire(video, "timeupdate", current_time=30)`: what a video, an audio or
    // an image does by itself, which a test says happens.
    testing("fire", "fire", 2, 2, &["current_time", "duration", "volume", "muted", "playback_rate", "width", "height"], true),
    // Sets up an answer: nothing on the page to wait for.
    testing("mock_fetch", "mockFetch", 1, 1, &["json", "text", "status", "method", "delay", "pieces", "every", "cut_off"], false),
    // A callback that keeps what it is called with: `saved = calls()`.
    testing("calls", "calls", 0, 0, &[], false),
    // Moves the page's clock on, firing its `after` and `every` on the way.
    testing("wait", "wait", 1, 1, &[], true),
];

/// The classes of `spidder.testing`, imported only for type hints.
pub(super) const TYPES: &[&str] = &["Screen", "Element", "FetchMock", "FetchRequest", "Calls"];

/// What `find`, `find_all` and `has` look for.
const FIND_OPTIONS: &[&str] = &["text", "role", "name", "label", "css"];

/// The methods a screen and the elements found on it have: (Python name,
/// test runtime function, whether it waits).
const TEST_METHODS: &[(&str, &str, bool)] =
    &[("find", "find", true), ("find_all", "findAll", true), ("has", "has", true), ("attr", "attribute", false)];

/// The Python name of a test runtime function, for errors.
fn python_name(function: &str) -> &str {
    TESTING
        .iter()
        .map(|testing| (testing.python, testing.runtime))
        .chain(TEST_METHODS.iter().map(|(python, runtime, _)| (*python, *runtime)))
        .find(|(_, runtime)| *runtime == function)
        .map_or(function, |(python, _)| python)
}

/// The helpers of a test file that wait, so are async and awaited where
/// they are called: those that call `spidder.testing`, find on the page, or
/// call a helper that waits. Read from the source before any body is, so a
/// call is awaited whichever comes first; a name a local hides may count,
/// which makes a helper async without need, never the other way.
pub(super) fn waiting_helpers(tops: &[Top], testing: &[(String, String)]) -> Vec<String> {
    let helpers: Vec<&ast::StmtFunctionDef> =
        tops.iter().filter_map(|top| if let Top::Function(func) = top { Some(*func) } else { None }).collect();
    let mut waiting: Vec<String> = Vec::new();
    loop {
        let before = waiting.len();
        for func in &helpers {
            if waiting.iter().any(|name| name == func.name.as_str()) {
                continue;
            }
            let mut scan = Waits { testing, waiting: &waiting, found: false };
            for stmt in &func.body {
                scan.visit_stmt(stmt);
            }
            if scan.found {
                waiting.push(func.name.to_string());
            }
        }
        if waiting.len() == before {
            return waiting;
        }
    }
}

/// Whether a body has a call that waits.
struct Waits<'w> {
    testing: &'w [(String, String)],
    waiting: &'w [String],
    found: bool,
}

impl<'a> Visitor<'a> for Waits<'_> {
    fn visit_expr(&mut self, expr: &'a PyExpr) {
        if let PyExpr::Call(call) = expr {
            self.found |= match call.func.as_ref() {
                PyExpr::Name(name) => {
                    let id = name.id.as_str();
                    self.testing.iter().any(|(local, imported)| {
                        local == id && TESTING.iter().any(|testing| testing.python == imported && testing.waits)
                    }) || self.waiting.iter().any(|helper| helper == id)
                }
                PyExpr::Attribute(attribute) => TEST_METHODS.iter().any(|(python, _, waits)| {
                    *waits
                        && *python == attribute.attr.as_str()
                        && (*python != "find" || call.arguments.args.is_empty())
                }),
                _ => false,
            };
        }
        visitor::walk_expr(self, expr);
    }
}

/// Whether a file is a test file, by its name, as pytest decides.
pub fn is_test_file(name: &str) -> bool {
    name.ends_with(".py") && (name.starts_with("test_") || name.ends_with("_test.py"))
}

impl<'a> Analyser<'a> {
    /// A test: a helper with no parameters, whose body may wait.
    pub(super) fn test_function(mut self, func: &ast::StmtFunctionDef) -> Result<Definition, CompileError> {
        let at = func.range().start();
        if func.is_async {
            return Err(CompileError::new(
                ErrorKind::TestFunction { problem: "is a plain `def`: spidder waits for the page itself" },
                at,
            ));
        }
        let parameters = &func.parameters;
        if !parameters.args.is_empty()
            || !parameters.posonlyargs.is_empty()
            || !parameters.kwonlyargs.is_empty()
            || parameters.vararg.is_some()
            || parameters.kwarg.is_some()
        {
            return Err(CompileError::new(
                ErrorKind::TestFunction { problem: "takes no parameters: make what it needs inside it" },
                at,
            ));
        }
        self.in_test = true;
        let (locals, body) = self.helper_body(func, &[])?;
        Ok(Definition::Test { name: func.name.to_string(), locals, body, at: at.to_u32() })
    }

    /// The names a test body sets to `calls()` and to nothing else: they
    /// are callbacks too, so `Saver(on_save=saved)` takes one.
    pub(super) fn recorders(&self, body: &[Stmt]) -> Vec<String> {
        let mut found = Vec::new();
        let mut other = Vec::new();
        for stmt in body {
            let Stmt::Assign(assign) = stmt else { continue };
            let [PyExpr::Name(target)] = assign.targets.as_slice() else { continue };
            let is_calls = matches!(assign.value.as_ref(), PyExpr::Call(call)
                if self.testing_of(call).is_some_and(|testing| testing.python == "calls"));
            if is_calls { &mut found } else { &mut other }.push(target.id.to_string());
        }
        found.retain(|name| !other.contains(name));
        found
    }

    /// The `spidder.testing` function a call is to, by the name this file
    /// imported it as, unless a local name hides it.
    fn testing_of(&self, call: &ast::ExprCall) -> Option<&'static Testing> {
        let PyExpr::Name(name) = call.func.as_ref() else { return None };
        let id = name.id.as_str();
        if self.local(id).is_some() {
            return None;
        }
        let (_, imported) = self.testing.iter().find(|(local, _)| local == id)?;
        TESTING.iter().find(|testing| testing.python == imported)
    }

    /// The method of a screen or element a call is to: `screen.find(...)`.
    /// `find` with a value given by position is `str.find`.
    fn test_method_of(&self, call: &ast::ExprCall) -> Option<&'static (&'static str, &'static str, bool)> {
        let PyExpr::Attribute(attribute) = call.func.as_ref() else { return None };
        let method = TEST_METHODS.iter().find(|(python, ..)| *python == attribute.attr.as_str())?;
        if method.0 == "find" && !call.arguments.args.is_empty() {
            return None;
        }
        Some(method)
    }

    /// Whether a line on its own is a call test code makes for what it
    /// does: `click(button)`, or a helper's, `add_todo(screen, "Milk")`.
    pub(super) fn is_testing_call(&self, line: &PyExpr) -> bool {
        let PyExpr::Call(call) = line else { return false };
        self.testing_of(call).is_some()
            || (self.in_test && (self.test_method_of(call).is_some() || self.helper_of(call).is_some()))
    }

    /// An expression that calls the test runtime, if it is one: a
    /// `spidder.testing` function, a method of a screen or element, or (in
    /// a test) a read such as `el.text`.
    pub(super) fn testing_expr(&self, expr: &PyExpr) -> Option<Result<Expr, CompileError>> {
        let at = expr.range().start();
        match expr {
            PyExpr::Call(call) if self.testing_of(call).is_some() => {
                let testing = self.testing_of(call).expect("checked");
                if !self.in_test {
                    return Some(Err(CompileError::new(ErrorKind::TestingOutsideTest { name: testing.python.into() }, at)));
                }
                Some(self.testing_call(call, testing))
            }
            PyExpr::Call(call) if self.in_test && self.test_method_of(call).is_some() => {
                let &(python, function, waits) = self.test_method_of(call).expect("checked");
                Some(self.test_method(call, python, function, waits))
            }
            // `el.text`, `screen.text`: a read, from an element or the screen,
            // and otherwise a record's field, as anywhere else.
            PyExpr::Attribute(attribute) if self.in_test => Some(self.expr(&attribute.value).map(|value| {
                Expr::Test(Box::new(TestCall {
                    function: "read".into(),
                    args: vec![value, Expr::Str(attribute.attr.to_string())],
                    options: Vec::new(),
                    view: None,
                    waits: false,
                    at: at.to_u32(),
                }))
            })),
            _ => None,
        }
    }

    /// `render(view)`, `click(el)`, `fill(el, "text")` and the rest.
    fn testing_call(&self, call: &ast::ExprCall, testing: &Testing) -> Result<Expr, CompileError> {
        let at = call.range().start();
        let python = testing.python;
        let problem = |problem: String| CompileError::new(ErrorKind::TestingArguments { name: format!("{python}()"), problem }, at);
        let args = &call.arguments.args;
        if args.iter().any(|arg| matches!(arg, PyExpr::Starred(_))) {
            return Err(problem("takes each argument as it is, not unpacked with `*`".into()));
        }
        let mut options = Vec::new();
        for keyword in &call.arguments.keywords {
            let name = keyword.arg.as_ref().map(|arg| arg.as_str());
            match name {
                Some(name) if testing.keywords.contains(&name) => options.push((name.to_string(), self.expr(&keyword.value)?)),
                _ if testing.keywords.is_empty() => return Err(problem("takes no keyword arguments".into())),
                found => {
                    let takes: Vec<String> = testing.keywords.iter().map(|keyword| format!("`{keyword}=`")).collect();
                    let found = found.map_or("`**`".to_string(), |name| format!("`{name}=`"));
                    return Err(problem(format!("has no {found}. It takes {}", takes.join(", "))));
                }
            }
        }
        let (fewest, most) = (testing.fewest, testing.most);
        if args.len() < fewest || args.len() > most {
            let takes = match (fewest, most) {
                (low, high) if low == high => format!("{low} argument{}", if low == 1 { "" } else { "s" }),
                (low, usize::MAX) => format!("at least {low} arguments"),
                (low, high) => format!("{low} or {high} arguments"),
            };
            return Err(problem(format!("takes {takes}, found {}", args.len())));
        }
        let (view, values) = if python == "render" {
            // What a component returns: an element, a component, several.
            (Some(self.node(&args[0])?), Vec::new())
        } else {
            (None, args.iter().map(|arg| self.expr(arg)).collect::<Result<Vec<_>, _>>()?)
        };
        Ok(Expr::Test(Box::new(TestCall {
            function: testing.runtime.into(),
            args: values,
            options,
            view,
            waits: testing.waits,
            at: at.to_u32(),
        })))
    }

    /// `screen.find(role="button", name="Add")`, `el.attr("href")`.
    fn test_method(&self, call: &ast::ExprCall, python: &str, function: &str, waits: bool) -> Result<Expr, CompileError> {
        let at = call.range().start();
        let PyExpr::Attribute(attribute) = call.func.as_ref() else { unreachable!("a method") };
        let problem = |problem: String| CompileError::new(ErrorKind::TestingArguments { name: format!(".{python}()"), problem }, at);
        let target = self.expr(&attribute.value)?;
        if python == "attr" {
            let [name] = call.arguments.args.as_ref() else {
                return Err(problem("takes the attribute's name: `el.attr(\"href\")`".into()));
            };
            if !call.arguments.keywords.is_empty() {
                return Err(problem("takes no keyword arguments".into()));
            }
            return Ok(Expr::Test(Box::new(TestCall {
                function: function.into(),
                args: vec![target, self.expr(name)?],
                options: Vec::new(),
                view: None,
                waits,
                at: at.to_u32(),
            })));
        }
        let ways = "`text=`, `role=` (with `name=`), `label=` or `css=`";
        if !call.arguments.args.is_empty() {
            return Err(problem(format!("takes what to look for by name: {ways}")));
        }
        let mut options = Vec::new();
        for keyword in &call.arguments.keywords {
            let Some(name) = keyword.arg.as_ref().map(|arg| arg.as_str()) else {
                return Err(problem(format!("takes what to look for by name, not unpacked with `**`: {ways}")));
            };
            if !FIND_OPTIONS.contains(&name) {
                return Err(problem(format!("has no `{name}=`. It looks for {ways}")));
            }
            options.push((name.to_string(), self.expr(&keyword.value)?));
        }
        let given = |name: &str| options.iter().any(|(option, _)| option == name);
        if options.is_empty() || (options.len() == 1 && given("name")) {
            return Err(problem(format!("needs something to look for: {ways}")));
        }
        if given("name") && !given("role") {
            return Err(problem("takes `name=` with `role=`: `find(role=\"button\", name=\"Add\")`".into()));
        }
        Ok(Expr::Test(Box::new(TestCall { function: function.into(), args: vec![target], options, view: None, waits, at: at.to_u32() })))
    }

    /// `assert test` or `assert test, message`: a comparison shows both sides
    /// when it fails, as pytest does.
    pub(super) fn assertion(&self, check: Assertion, message: Option<Expr>) -> Statement {
        let message = message.map(|message| Expr::Call { function: "str".into(), args: vec![message] });
        Statement::Assert { check, message }
    }

    /// What an `assert` checks, its sides already analysed by `value`.
    pub(super) fn assertion_check(&self, op: ast::CmpOp, left: Expr, right: Expr) -> Assertion {
        let side = |name: &str| Expr::VarRead(name.to_string());
        let test = self.comparison(side("$left"), op, side("$right"));
        Assertion::Compare { left, right, op: op.as_str(), test }
    }
}

/// An error if something in `expr` waits where it cannot: inside a lambda,
/// which a `sorted` key or a handler is. A comprehension can: it is run one
/// item at a time.
pub(super) fn check_waits(expr: &Expr) -> Result<(), CompileError> {
    match waiting_inside(expr) {
        None => Ok(()),
        Some(((name, at), inside)) => {
            Err(CompileError::new(ErrorKind::TestWaitsInside { name, inside }, TextSize::new(at)))
        }
    }
}

fn waiting_inside(expr: &Expr) -> Option<((String, u32), &'static str)> {
    match expr {
        Expr::Lambda { body, .. } | Expr::Function { body, .. } => first_wait(body).map(|wait| (wait, "a lambda")),
        other => other.children().into_iter().find_map(waiting_inside),
    }
}

/// The first call in `expr` that waits: its Python name and where it is.
fn first_wait(expr: &Expr) -> Option<(String, u32)> {
    match expr {
        Expr::Test(call) if call.waits => Some((python_name(&call.function).to_string(), call.at)),
        Expr::Await { name, at, .. } => Some((name.clone(), *at)),
        other => other.children().into_iter().find_map(first_wait),
    }
}
