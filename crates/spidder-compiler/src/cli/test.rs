//! `spidder test`: run the app's tests in a browser on this machine.
//!
//! ```text
//! spidder test                      every test file under this folder
//! spidder test tests/test_cart.py   these files, or the test files in these folders
//! spidder test -k "cart and not empty"
//! spidder test --open               in your own browser, to look at what failed
//! spidder test --json               the results as JSON
//! ```
//!
//! A test file is named `test_*.py` or `*_test.py` and imports
//! `spidder.testing`: other test files, such as a backend's pytest tests,
//! are left alone. Each is compiled with what it imports, as a development
//! build held in memory, and served on 127.0.0.1 with a page that runs the
//! tests one after another, each in a fresh iframe, and posts each result
//! back as it finishes. One headless browser runs them all, so starting it
//! is most of what a run takes.
//!
//! Exit status, as pytest's: 0 all passed, 1 some failed, 2 the tests could
//! not run (a compile error, no browser), 5 no tests found.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, IsTerminal, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::browser;
use super::dev::{self, JS};
use crate::analyse;
use crate::check::json_string;
use crate::project::Project;

/// Where there are no test files: what one is, a test to start from, and
/// where to read more. The test is of the counter `spidder new` makes;
/// tests/test_command.rs runs it in a new project.
const NO_TEST_FILES: &str = r#"no tests found. A test file is named test_*.py or *_test.py and imports spidder.testing, such as:

    # tests/test_counter.py
    from spidder.testing import click, render

    from components.counter import Counter


    def test_counts_clicks():
        screen = render(Counter())
        click(screen.find(role="button", name="Click me"))
        assert screen.has(text="1")

How to write tests: https://spidder.in/docs/testing"#;

/// The page the browser opens, which runs the tests.
const PAGE: &str = include_str!("test.html");
/// The page each test runs in, at `/__spidder/frame.html`.
const FRAME: &str = include_str!("test-frame.html");

/// How long a browser may take to open the page: Firefox's first start in
/// a new profile is slow.
const START_LIMIT: Duration = Duration::from_secs(60);
/// How long between two results before the browser counts as stuck. The
/// page gives up on a test after 30 s, so only a page that stopped
/// answering, in a loop that never ends, gets here.
const STEP_LIMIT: Duration = Duration::from_secs(45);

/// Folders never looked in for tests, besides hidden ones.
const SKIPPED: &[&str] = &["node_modules", "dist", "build", "venv", "__pycache__", "public"];

struct Options {
    paths: Vec<PathBuf>,
    keyword: Option<Keyword>,
    open: bool,
    json: bool,
    browser: Option<String>,
}

pub fn command(args: &[String]) -> ExitCode {
    let started = Instant::now();
    let options = match parse(args) {
        Ok(options) => options,
        Err(message) => return super::usage_error(&message),
    };
    let files = match discover(&options.paths) {
        Ok(files) => files,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::from(2);
        }
    };
    let suite = match compile(&files, options.keyword.as_ref()) {
        Ok(suite) => Arc::new(suite),
        Err(reports) => {
            for report in &reports {
                eprintln!("{report}");
            }
            let files = if reports.len() == 1 { "a test file" } else { "test files" };
            eprintln!("error: {files} did not compile, so no test ran");
            return ExitCode::from(2);
        }
    };
    if suite.tests.is_empty() {
        let message = match (&options.keyword, files.is_empty()) {
            (_, true) => NO_TEST_FILES,
            (Some(_), false) => "no tests match -k",
            (None, false) => "no tests found: a test is a function named test_... in a test file",
        };
        if options.json {
            println!("{}", Report::new(true, false, "", started).json());
        }
        eprintln!("{message}");
        return ExitCode::from(5);
    }
    let browser = if options.open {
        None
    } else {
        match browser::find(options.browser.as_deref()) {
            Ok(browser) => Some(browser),
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::from(2);
            }
        }
    };

    let listener = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("error: cannot listen on 127.0.0.1: {err}");
            return ExitCode::from(2);
        }
    };
    let url = match listener.local_addr() {
        Ok(address) => format!("http://{address}/"),
        Err(err) => {
            eprintln!("error: {err}");
            return ExitCode::from(2);
        }
    };
    let (events, received) = mpsc::channel();
    let shared = Arc::new(Shared {
        suite: Mutex::new(Arc::clone(&suite)),
        files,
        keyword: options.keyword,
        open: options.open,
        events,
        runs: AtomicUsize::new(0),
    });
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let shared = Arc::clone(&shared);
            // A page closed mid-answer is nothing to report.
            thread::spawn(move || {
                let _ = handle(stream, &shared);
            });
        }
    });

    let shown = browser.as_ref().map_or("your browser".to_string(), |browser| format!("{} (headless)", browser.name));
    let mut running = None;
    if let Some(browser) = &browser {
        match browser::launch(browser, &url) {
            Ok(started) => running = Some(started),
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::from(2);
            }
        }
    } else {
        println!("the tests run in your browser at {url}, and report here; reload the page to run them again");
        println!("press Ctrl+C to stop");
        if let Err(message) = browser::open(&url) {
            eprintln!("{message}");
        }
    }

    let color = !options.json && std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let mut report = Report::new(options.json, color, &shown, started);
    let mut last = Instant::now();
    loop {
        match received.recv_timeout(Duration::from_millis(200)) {
            Ok(Event::Started(suite, run)) => report.start(suite, run, options.open),
            Ok(Event::Failed(reports)) => {
                for report in reports {
                    eprintln!("{report}");
                }
            }
            Ok(Event::Result(outcome)) => report.result(outcome),
            Ok(Event::Done(run)) if report.owns(run) => {
                let status = report.finish();
                if !options.open {
                    return status;
                }
            }
            Ok(Event::Done(_)) => {}
            Err(RecvTimeoutError::Disconnected) => return ExitCode::from(2),
            Err(RecvTimeoutError::Timeout) => {
                let Some(running) = running.as_mut() else { continue };
                let name = browser.as_ref().map_or("the browser", |browser| browser.name.as_str());
                if let Some(status) = running.exited() {
                    eprintln!("\nerror: {name} quit before the tests finished ({status})");
                    return ExitCode::from(2);
                }
                let limit = if report.suite.is_some() { STEP_LIMIT } else { START_LIMIT };
                if last.elapsed() > limit {
                    match report.next() {
                        Some(test) => eprintln!(
                            "\nerror: {name} stopped answering during {test}, for {} s: does it loop forever?",
                            limit.as_secs()
                        ),
                        None => eprintln!("\nerror: {name} did not open the test page within {} s", limit.as_secs()),
                    }
                    return ExitCode::from(2);
                }
                continue;
            }
        }
        last = Instant::now();
    }
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut options = Options { paths: Vec::new(), keyword: None, open: false, json: false, browser: None };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-k" => {
                let expression = args.next().ok_or("-k takes what to run: -k cart, -k \"cart and not empty\"")?;
                options.keyword = Some(Keyword::parse(expression)?);
            }
            "--open" => options.open = true,
            "--json" => options.json = true,
            "--browser" => {
                let name = args.next().ok_or_else(|| format!("--browser takes one of {}", browser::NAMES.join(", ")))?;
                options.browser = Some(name.clone());
            }
            flag if flag.starts_with('-') => return Err(format!("spidder test has no option {flag}")),
            path => options.paths.push(PathBuf::from(path)),
        }
    }
    if options.open && (options.json || options.browser.is_some()) {
        return Err("--open runs the tests in your own browser, without --json or --browser".into());
    }
    Ok(options)
}

/// The test files to run, in order: those under each folder given, each
/// file given, or, given nothing, those under this folder.
fn discover(paths: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    if paths.is_empty() {
        walk(Path::new("."), &mut files);
    }
    for path in paths {
        if path.is_dir() {
            walk(path, &mut files);
        } else if path.is_file() {
            let name = path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
            if !analyse::is_test_file(&name) {
                return Err(format!("{} is not a test file: name it test_*.py or *_test.py", path.display()));
            }
            files.push(clean(path));
        } else {
            return Err(format!("{} does not exist", path.display()));
        }
    }
    files.sort();
    files.dedup();
    Ok(files)
}

fn walk(folder: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for path in entries.flatten().map(|entry| entry.path()) {
        let name = path.file_name().map(|name| name.to_string_lossy().to_string()).unwrap_or_default();
        if path.is_dir() {
            if !name.starts_with('.') && !SKIPPED.contains(&name.as_str()) && !name.ends_with(".egg-info") {
                walk(&path, files);
            }
        } else if analyse::is_test_file(&name)
            && std::fs::read_to_string(&path).is_ok_and(|source| source.contains("spidder.testing"))
        {
            files.push(clean(&path));
        }
    }
}

/// `./tests/test_cart.py` as `tests/test_cart.py`.
fn clean(path: &Path) -> PathBuf {
    path.strip_prefix(".").unwrap_or(path).to_path_buf()
}

/// A path as a URL path: `/` between folders on every system.
fn url(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// What a run serves and runs.
#[derive(Default)]
struct Suite {
    /// Every file served, by URL path: (content type, contents).
    files: HashMap<String, (&'static str, Vec<u8>)>,
    /// Each test file: its path as shown, and its Python.
    sources: Vec<(String, String)>,
    tests: Vec<Test>,
}

struct Test {
    /// Its file, in `sources`.
    file: usize,
    /// Its file's JavaScript, by URL path.
    module: String,
    name: String,
}

impl Suite {
    /// `tests/test_cart.py::test_adds`.
    fn id(&self, test: &Test) -> String {
        format!("{}::{}", self.sources[test.file].0, test.name)
    }

    /// Where a test failed, `tests/test_cart.py:12`, and the line, from
    /// the byte offset the test runtime reported.
    fn place(&self, test: &Test, at: Option<usize>) -> (String, Option<(usize, String)>) {
        let (path, source) = &self.sources[test.file];
        let line = at.and_then(|at| source.get(..at)).map(|before| {
            let number = before.matches('\n').count() + 1;
            let text = source.lines().nth(number - 1).unwrap_or("").trim().to_string();
            (number, text)
        });
        (path.clone(), line)
    }
}

/// Compile every test file, each with what it imports, keeping the tests
/// `keyword` picks. Every file's errors, if any do not compile.
fn compile(files: &[PathBuf], keyword: Option<&Keyword>) -> Result<Suite, Vec<String>> {
    let mut suite = Suite::default();
    let mut errors = Vec::new();
    // Nothing else checks a test's own code, and two tests can import a file.
    let mut warned = HashSet::new();
    for path in files {
        let project = match Project::load_test(path, Path::new(""), super::library()) {
            Ok(project) => project,
            Err(report) => {
                errors.push(report);
                continue;
            }
        };
        for (module, warning) in crate::project::deprecated(&project.modules) {
            let report = warning.report(&module.source, &module.path.display().to_string());
            if warned.insert(report.clone()) {
                eprintln!("{report}");
            }
        }
        for (out, js) in project.emit() {
            let kind = if out.extension().is_some_and(|extension| extension == "map") { "application/json" } else { JS };
            suite.files.insert(url(&out), (kind, js.into_bytes()));
        }
        for script in &project.scripts {
            suite.files.insert(url(&script.out), (JS, script.contents.clone().into_bytes()));
        }
        let entry = project.entry();
        let shown = url(path);
        let file = suite.sources.len();
        for name in entry.analysis.ir.tests() {
            if keyword.is_none_or(|keyword| keyword.matches(&format!("{shown}::{name}"))) {
                suite.tests.push(Test { file, module: url(&entry.out), name: name.to_string() });
            }
        }
        suite.sources.push((shown, entry.source.clone()));
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    suite.files.insert("runtime.js".into(), (JS, crate::RUNTIME_JS.as_bytes().to_vec()));
    suite.files.insert("testing.js".into(), (JS, crate::TESTING_JS.as_bytes().to_vec()));
    Ok(suite)
}

/// What the server tells the command. Each time the page opens is a run,
/// numbered, and what it posts says which.
enum Event {
    /// The page opened, to run these tests.
    Started(Arc<Suite>, usize),
    /// The page opened again (`--open`), and the tests did not compile.
    Failed(Vec<String>),
    Result(Outcome),
    Done(usize),
}

/// One test's result, as the page posted it.
struct Outcome {
    run: usize,
    index: usize,
    passed: bool,
    error: String,
    message: String,
    at: Option<usize>,
    ms: f64,
}

struct Shared {
    suite: Mutex<Arc<Suite>>,
    /// What to compile again when the page is reloaded, in `--open`.
    files: Vec<PathBuf>,
    keyword: Option<Keyword>,
    open: bool,
    events: Sender<Event>,
    /// How many times the page has opened.
    runs: AtomicUsize,
}

/// Answer one request from the page.
fn handle(mut stream: TcpStream, shared: &Shared) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    // A connection the browser opened ahead of time and closed unused.
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? <= 2 {
            break;
        }
        headers.push(header.trim_end().to_string());
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let target = parts.next().unwrap_or("/");
    let path = target.split('?').next().unwrap_or("/");

    // Only this machine's pages: see `host_allowed` in dev.rs.
    if dev::header(&headers, "host").is_some_and(|host| !dev::host_allowed(host, &[])) {
        return dev::respond(&mut stream, "403 Forbidden", "text/plain", "spidder test answers localhost only");
    }
    let length: usize = dev::header(&headers, "content-length").and_then(|value| value.parse().ok()).unwrap_or(0);
    let mut body = vec![0u8; length.min(1 << 20)];
    reader.read_exact(&mut body)?;
    let form = form(&String::from_utf8_lossy(&body));

    match (method, path) {
        // A test's page that left for the app's root, as a form sent
        // without a handler does: not the run's page opening again.
        ("GET", "/" | "/index.html") if dev::header(&headers, "sec-fetch-dest") == Some("iframe") => {
            dev::respond(&mut stream, "404 Not Found", "text/plain", "a test's page left it for /")
        }
        ("GET", "/" | "/index.html") => {
            // `--open`: each load compiles again, so a reload runs what
            // was just saved.
            if shared.open {
                match compile(&shared.files, shared.keyword.as_ref()) {
                    Ok(suite) => *shared.suite.lock().expect("suite") = Arc::new(suite),
                    Err(reports) => {
                        let page = format!("<!doctype html><pre>{}</pre>", escape(&reports.join("\n\n")));
                        let _ = shared.events.send(Event::Failed(reports));
                        return dev::respond(&mut stream, "200 OK", "text/html; charset=utf-8", &page);
                    }
                }
            }
            let suite = Arc::clone(&shared.suite.lock().expect("suite"));
            let run = shared.runs.fetch_add(1, Ordering::SeqCst);
            let page = page(&suite, shared.open, run);
            let _ = shared.events.send(Event::Started(suite, run));
            dev::respond(&mut stream, "200 OK", "text/html; charset=utf-8", &page)
        }
        ("POST", "/__spidder/result") => {
            let field = |name: &str| form.get(name).cloned().unwrap_or_default();
            let outcome = Outcome {
                run: field("run").parse().unwrap_or(usize::MAX),
                index: field("index").parse().unwrap_or(usize::MAX),
                passed: field("passed") == "1",
                error: field("error"),
                message: field("message"),
                at: field("at").parse().ok(),
                ms: field("ms").parse().unwrap_or(0.0),
            };
            let suite = Arc::clone(&shared.suite.lock().expect("suite"));
            let place = suite.tests.get(outcome.index).map_or(String::new(), |test| match suite.place(test, outcome.at) {
                (path, Some((number, text))) => format!("{path}:{number}\n    {text}"),
                (path, None) => path,
            });
            let _ = shared.events.send(Event::Result(outcome));
            dev::respond(&mut stream, "200 OK", "text/plain; charset=utf-8", &place)
        }
        ("GET", "/__spidder/frame.html") => dev::respond(&mut stream, "200 OK", "text/html; charset=utf-8", FRAME),
        ("POST", "/__spidder/done") => {
            let _ = shared.events.send(Event::Done(form.get("run").and_then(|run| run.parse().ok()).unwrap_or(usize::MAX)));
            dev::respond(&mut stream, "200 OK", "text/plain", "")
        }
        (_, file) => {
            let suite = Arc::clone(&shared.suite.lock().expect("suite"));
            match suite.files.get(file.trim_start_matches('/')) {
                Some((kind, contents)) => dev::respond_bytes(&mut stream, "200 OK", kind, contents),
                // Images and other files the app shows, from `public/`.
                None => match dev::public_file(Path::new("public"), file) {
                    Some((contents, kind)) => dev::respond_file(&mut stream, &headers, kind, &contents, false, ""),
                    None => dev::respond(&mut stream, "404 Not Found", "text/plain", "not found"),
                },
            }
        }
    }
}

/// The page that runs `suite`'s tests.
fn page(suite: &Suite, open: bool, run: usize) -> String {
    let tests: Vec<String> = suite
        .tests
        .iter()
        .map(|test| {
            format!(
                "{{\"path\": {}, \"module\": {}, \"name\": {}}}",
                json_string(&suite.sources[test.file].0),
                json_string(&test.module),
                json_string(&test.name)
            )
        })
        .collect();
    // Inside a <script>: `</` written as `<\/`, so no name ends it.
    let tests = format!("[{}]", tests.join(", ")).replace("</", "<\\/");
    PAGE.replace("/*TESTS*/[]", &tests)
        .replace("/*KEEP*/false", if open { "true" } else { "false" })
        .replace("/*RUN*/0", &run.to_string())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// A form the page posted: `a=1&b=two+words`.
pub(super) fn form(body: &str) -> HashMap<String, String> {
    body.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decode(name), decode(value))
        })
        .collect()
}

/// `%`-decoding, with `+` for a space.
pub(super) fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                match u8::from_str_radix(std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"), 16) {
                    Ok(byte) => {
                        out.push(byte);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            byte => out.push(byte),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// What `-k` picks: words matched against `file::test`, ignoring case,
/// with `and`, `or`, `not` and brackets, as pytest's `-k`.
#[derive(Debug, PartialEq)]
enum Keyword {
    Word(String),
    Not(Box<Keyword>),
    And(Box<Keyword>, Box<Keyword>),
    Or(Box<Keyword>, Box<Keyword>),
}

impl Keyword {
    fn parse(text: &str) -> Result<Keyword, String> {
        let spaced = text.replace('(', " ( ").replace(')', " ) ");
        let tokens: Vec<&str> = spaced.split_whitespace().collect();
        let mut at = 0;
        let keyword = Keyword::or(&tokens, &mut at)?;
        match tokens.get(at) {
            None => Ok(keyword),
            Some(token) => Err(format!("-k {text:?}: did not expect `{token}`")),
        }
    }

    fn or(tokens: &[&str], at: &mut usize) -> Result<Keyword, String> {
        let mut left = Keyword::and(tokens, at)?;
        while tokens.get(*at) == Some(&"or") {
            *at += 1;
            left = Keyword::Or(Box::new(left), Box::new(Keyword::and(tokens, at)?));
        }
        Ok(left)
    }

    fn and(tokens: &[&str], at: &mut usize) -> Result<Keyword, String> {
        let mut left = Keyword::not(tokens, at)?;
        while tokens.get(*at) == Some(&"and") {
            *at += 1;
            left = Keyword::And(Box::new(left), Box::new(Keyword::not(tokens, at)?));
        }
        Ok(left)
    }

    fn not(tokens: &[&str], at: &mut usize) -> Result<Keyword, String> {
        let token = *tokens.get(*at).ok_or("-k: an expression ended too soon")?;
        *at += 1;
        match token {
            "not" => Ok(Keyword::Not(Box::new(Keyword::not(tokens, at)?))),
            "(" => {
                let inside = Keyword::or(tokens, at)?;
                if tokens.get(*at) != Some(&")") {
                    return Err("-k: a `(` is not closed".into());
                }
                *at += 1;
                Ok(inside)
            }
            ")" | "and" | "or" => Err(format!("-k: did not expect `{token}`")),
            word => Ok(Keyword::Word(word.to_lowercase())),
        }
    }

    fn matches(&self, id: &str) -> bool {
        match self {
            Keyword::Word(word) => id.to_lowercase().contains(word),
            Keyword::Not(inner) => !inner.matches(id),
            Keyword::And(left, right) => left.matches(id) && right.matches(id),
            Keyword::Or(left, right) => left.matches(id) || right.matches(id),
        }
    }
}

/// The report, as results come in: pytest's, or JSON at the end.
struct Report {
    json: bool,
    color: bool,
    browser: String,
    suite: Option<Arc<Suite>>,
    /// The run reported: in `--open`, the page opened last; headless, the
    /// first to post a result, should the browser open the page twice.
    run: Option<usize>,
    outcomes: Vec<Outcome>,
    /// The file whose line of dots is being written.
    file: Option<usize>,
    /// When the run began: headless, when the command started, as pytest
    /// counts; in `--open`, when the page opened.
    began: Instant,
}

impl Report {
    fn new(json: bool, color: bool, browser: &str, began: Instant) -> Report {
        Report { json, color, browser: browser.to_string(), suite: None, run: None, outcomes: Vec::new(), file: None, began }
    }

    fn paint(&self, text: &str, code: &str) -> String {
        if self.color { format!("\x1b[{code}m{text}\x1b[0m") } else { text.to_string() }
    }

    fn start(&mut self, suite: Arc<Suite>, run: usize, open: bool) {
        if !open && self.suite.is_some() {
            return;
        }
        self.run = open.then_some(run);
        if open {
            self.began = Instant::now();
        }
        if !self.json {
            let tests = suite.tests.len();
            let files = suite.tests.iter().map(|test| test.file).collect::<std::collections::BTreeSet<_>>().len();
            println!(
                "spidder test: {tests} test{} in {files} file{}, in {}\n",
                if tests == 1 { "" } else { "s" },
                if files == 1 { "" } else { "s" },
                self.browser
            );
        }
        self.suite = Some(suite);
        self.outcomes.clear();
        self.file = None;
    }

    /// The test that runs next: the one a stuck browser is stuck in.
    fn next(&self) -> Option<String> {
        let suite = self.suite.as_ref()?;
        suite.tests.get(self.outcomes.len()).map(|test| suite.id(test))
    }

    /// Whether what run `run` posts is reported, claiming it if no run is.
    fn owns(&mut self, run: usize) -> bool {
        *self.run.get_or_insert(run) == run
    }

    fn result(&mut self, outcome: Outcome) {
        if !self.owns(outcome.run) {
            return;
        }
        let Some(suite) = self.suite.clone() else { return };
        let Some(test) = suite.tests.get(outcome.index) else { return };
        if !self.json {
            let mut out = std::io::stdout().lock();
            if self.file != Some(test.file) {
                if self.file.is_some() {
                    let _ = writeln!(out);
                }
                let _ = write!(out, "{} ", suite.sources[test.file].0);
                self.file = Some(test.file);
            }
            let mark = if outcome.passed { self.paint(".", "32") } else { self.paint("F", "31") };
            let _ = write!(out, "{mark}");
            let _ = out.flush();
        }
        self.outcomes.push(outcome);
    }

    /// The failures and the count, or the JSON; the exit status.
    fn finish(&mut self) -> ExitCode {
        let failed = self.outcomes.iter().filter(|outcome| !outcome.passed).count();
        if self.json {
            println!("{}", self.json());
        } else if let Some(suite) = self.suite.clone() {
            println!();
            for outcome in self.outcomes.iter().filter(|outcome| !outcome.passed) {
                let Some(test) = suite.tests.get(outcome.index) else { continue };
                println!("\n{}", self.paint(&format!("FAILED {}", suite.id(test)), "1;31"));
                match suite.place(test, outcome.at) {
                    (path, Some((number, text))) => println!("{path}:{number}\n    {text}"),
                    (path, None) => println!("{path}"),
                }
                println!("{}", self.paint(&format!("{}: {}", outcome.error, outcome.message), "31"));
            }
            let passed = self.outcomes.len() - failed;
            let seconds = self.began.elapsed().as_secs_f64();
            let counts = match failed {
                0 => self.paint(&format!("{passed} passed"), "32"),
                _ => self.paint(&format!("{failed} failed, {passed} passed"), "31"),
            };
            println!("\n{counts} in {seconds:.2}s");
        }
        let _ = std::io::stdout().flush();
        if failed > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS }
    }

    /// Every result, as JSON: what an editor or a script reads.
    fn json(&self) -> String {
        let mut tests = Vec::new();
        if let Some(suite) = &self.suite {
            for outcome in &self.outcomes {
                let Some(test) = suite.tests.get(outcome.index) else { continue };
                let (path, line) = suite.place(test, outcome.at);
                let mut fields = vec![
                    format!("\"file\": {}", json_string(&path)),
                    format!("\"name\": {}", json_string(&test.name)),
                    format!("\"outcome\": \"{}\"", if outcome.passed { "passed" } else { "failed" }),
                    format!("\"ms\": {:.1}", outcome.ms),
                ];
                if !outcome.passed {
                    fields.push(format!("\"error\": {}", json_string(&outcome.error)));
                    fields.push(format!("\"message\": {}", json_string(&outcome.message)));
                    match line {
                        Some((number, text)) => {
                            fields.push(format!("\"line\": {number}"));
                            fields.push(format!("\"code\": {}", json_string(&text)));
                        }
                        None => fields.push("\"line\": null".to_string()),
                    }
                }
                tests.push(format!("{{{}}}", fields.join(", ")));
            }
        }
        let failed = self.outcomes.iter().filter(|outcome| !outcome.passed).count();
        format!(
            "{{\"browser\": {}, \"passed\": {}, \"failed\": {failed}, \"seconds\": {:.2}, \"tests\": [{}]}}",
            json_string(&self.browser),
            self.outcomes.len() - failed,
            self.began.elapsed().as_secs_f64(),
            tests.join(", ")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keywords_pick_as_pytest_does() {
        let picks = |expression: &str, id: &str| Keyword::parse(expression).expect("parses").matches(id);
        assert!(picks("cart", "tests/test_cart.py::test_adds"));
        assert!(picks("ADDS", "tests/test_cart.py::test_adds"));
        assert!(!picks("not cart", "tests/test_cart.py::test_adds"));
        assert!(picks("cart and not empty", "tests/test_cart.py::test_adds"));
        assert!(!picks("cart and not empty", "tests/test_cart.py::test_empty"));
        assert!(picks("(menu or cart) and adds", "tests/test_cart.py::test_adds"));
        assert!(picks("a or b and c", "x::a"));
        assert!(Keyword::parse("cart and").is_err());
        assert!(Keyword::parse("(cart").is_err());
        assert!(Keyword::parse("cart)").is_err());
    }

    #[test]
    fn forms_decode() {
        let form = form("index=3&message=assert+%271%27+%3D%3D+%272%27&at=&e=%E2%9C%93&bad=%zz%4");
        assert_eq!(form["index"], "3");
        assert_eq!(form["message"], "assert '1' == '2'");
        assert_eq!(form["at"], "");
        assert_eq!(form["e"], "✓");
        assert_eq!(form["bad"], "%zz%4");
    }

    #[test]
    fn a_failure_is_placed_on_its_line() {
        let suite = Suite {
            sources: vec![("tests/test_x.py".into(), "a = 1\n    assert a == 2\n".into())],
            tests: vec![Test { file: 0, module: "tests/test_x.js".into(), name: "test_x".into() }],
            ..Suite::default()
        };
        let (path, line) = suite.place(&suite.tests[0], Some(10));
        assert_eq!(path, "tests/test_x.py");
        assert_eq!(line, Some((2, "assert a == 2".to_string())));
        assert_eq!(suite.place(&suite.tests[0], None).1, None);
        assert_eq!(suite.id(&suite.tests[0]), "tests/test_x.py::test_x");
    }
}
