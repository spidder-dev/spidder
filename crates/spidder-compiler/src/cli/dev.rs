//! `spidderc dev` — a development server with live reload.
//!
//! Serves one component file as a page, recompiles it whenever it is saved,
//! and reloads the open browser tab. A compile error replaces the page with
//! the compiler's report, Python line and all, until the file is fixed.
//!
//! Standard library only. It listens on 127.0.0.1, never on the network, and
//! is not meant for production: `spidderc <file>` writes a static build.
//!
//! How the reload works: every compile bumps a version number. The page
//! embeds the version it was built from and opens `/__events?v=N`, a
//! server-sent-events stream that the server holds open until the version
//! moves past N, then answers "reload". If the server restarts, the browser
//! reconnects by itself.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, SystemTime};

use super::inspect::Inspect;

/// How often the source file is checked for changes.
const POLL: Duration = Duration::from_millis(150);

/// The result of the latest compile.
struct Build {
    /// Increases on every compile, successful or not.
    version: u64,
    /// The compiled module, or the error report.
    outcome: Result<Compiled, String>,
}

struct Compiled {
    /// Every module of the project: (URL path without the leading `/`, code).
    modules: Vec<(String, String)>,
    /// The entry file's module, which `/` imports.
    entry: String,
    /// The component that `/` mounts.
    component: String,
    /// Whether the app shows pages with a `Router`, so a path such as
    /// `/users/42` is one of its pages.
    router: bool,
    /// What each element on the page is: see `crate::inspect`. None when
    /// the page isn't to say.
    places: Option<String>,
}

/// The latest build, and a signal for waiting until it changes.
struct Shared {
    build: Mutex<Build>,
    changed: Condvar,
    /// `public/` beside the entry file: images and other files, served as
    /// they are.
    public: PathBuf,
    /// The backend that `/api/` requests go to.
    api: Option<String>,
    /// See `Options`.
    api_path: Option<String>,
    /// Host names answered besides localhost's (`--allow-host`).
    allow_hosts: Vec<String>,
    /// See `Options`.
    inspect: Option<Inspect>,
}

pub struct Options {
    pub input: PathBuf,
    pub port: u16,
    /// Mount this component instead of the last one in the file.
    pub component: Option<String>,
    /// Forward requests under `/api/` to this backend, e.g.
    /// `http://127.0.0.1:5000`, so the app can call its own API without the
    /// browser's cross-origin rules getting in the way.
    pub api: Option<String>,
    /// Forward requests under this path instead of `/api/`, without it:
    /// `/shop/orders` is the backend's `/orders`, as behind a server that
    /// puts the backend at `/shop`.
    pub api_path: Option<String>,
    /// More host names to answer, for a forwarded address (a Codespace, a
    /// tunnel). Localhost's are always answered.
    pub allow_hosts: Vec<String>,
    /// How the page is asked which Python makes a part of it, None for not
    /// at all.
    pub inspect: Option<Inspect>,
}

/// Run the server until the process is stopped.
pub fn serve(options: Options) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", options.port))
        .map_err(|err| format!("cannot listen on port {}: {err}", options.port))?;
    let address = listener.local_addr().map_err(|err| err.to_string())?;

    let entry = std::slice::from_ref(&options.input);
    let editor = options.inspect.as_ref().map(|inspect| inspect.editor.as_str());
    let (first, sources, seen) = compile_watched(&options.input, options.component.as_deref(), editor, entry);
    report(&first, &options.input);
    let shared = Arc::new(Shared {
        build: Mutex::new(Build { version: 1, outcome: first }),
        changed: Condvar::new(),
        public: options.input.parent().unwrap_or(Path::new("")).join("public"),
        api: options.api.clone(),
        api_path: options.api_path.clone(),
        allow_hosts: options.allow_hosts.clone(),
        inspect: options.inspect,
    });

    // Printed before serving, so a test or a script can read the port.
    println!("serving {} at http://{address}/", options.input.display());
    println!("watching for changes; press Ctrl+C to stop");
    if let Some(inspect) = &shared.inspect {
        println!("press {} on the page, then click a part of it to see its Python", inspect.shortcut.shown());
    }
    let _ = std::io::stdout().flush();

    {
        let shared = Arc::clone(&shared);
        thread::spawn(move || {
            watch(&options.input, options.component.as_deref(), &shared, sources, seen);
        });
    }

    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let shared = Arc::clone(&shared);
        thread::spawn(move || {
            // A closed tab mid-response is normal; nothing to report.
            let _ = handle(stream, &shared);
        });
    }
    Ok(())
}

/// Recompile whenever any file of the project changes: the entry, or a file
/// it imports components from. `seen` is how `sources` stood when they were
/// compiled.
fn watch(
    input: &Path,
    component: Option<&str>,
    shared: &Shared,
    mut sources: Vec<PathBuf>,
    mut seen: Vec<Option<SystemTime>>,
) {
    loop {
        thread::sleep(POLL);
        if stamps(&sources) == seen {
            continue;
        }
        let editor = shared.inspect.as_ref().map(|inspect| inspect.editor.as_str());
        let (outcome, now_sources, now_seen) = compile_watched(input, component, editor, &sources);
        report(&outcome, input);
        (sources, seen) = (now_sources, now_seen);
        let mut build = shared.build.lock().expect("build lock");
        build.version += 1;
        build.outcome = outcome;
        shared.changed.notify_all();
    }
}

/// Compile the project, and say which files to watch and how they stood when
/// it read them. The `known` files are stamped before it reads them, so one
/// saved while it compiles, or just after, differs and is built again. A file
/// this compile is the first to find can only be stamped after it. A broken
/// build may not find every file, so the `known` ones stay watched, and
/// fixing any of them is noticed.
fn compile_watched(
    input: &Path,
    component: Option<&str>,
    editor: Option<&str>,
    known: &[PathBuf],
) -> (Result<Compiled, String>, Vec<PathBuf>, Vec<Option<SystemTime>>) {
    let mut seen = stamps(known);
    let (outcome, found) = compile(input, component, editor);
    let mut sources = known.to_vec();
    for source in found {
        if !sources.contains(&source) {
            seen.push(modified(&source));
            sources.push(source);
        }
    }
    (outcome, sources, seen)
}

fn stamps(sources: &[PathBuf]) -> Vec<Option<SystemTime>> {
    sources.iter().map(|source| modified(source)).collect()
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

/// Compile the project, returning the build and the source files it read.
fn compile(
    input: &Path,
    component: Option<&str>,
    editor: Option<&str>,
) -> (Result<Compiled, String>, Vec<PathBuf>) {
    match crate::project::Project::load_with(input, super::library()) {
        Ok(project) => {
            let sources = project.sources();
            super::build::print_warnings(&project, component);
            (build(&project, input, component, editor), sources)
        }
        Err(report) => (Err(report), vec![input.to_path_buf()]),
    }
}

fn build(
    project: &crate::project::Project,
    input: &Path,
    component: Option<&str>,
    editor: Option<&str>,
) -> Result<Compiled, String> {
    let component = super::mounted_component(&project.entry().analysis.ir, component, input)?;
    let url = |path: &Path| path.to_string_lossy().replace('\\', "/");
    let emitted = if editor.is_some() { project.emit_inspected() } else { project.emit() };
    let modules = emitted.into_iter().map(|(path, js)| (url(&path), js)).collect();
    let places = editor.map(|editor| crate::inspect::inspect(project, editor));
    Ok(Compiled { modules, entry: url(&project.entry().out), component, router: project.has_router(), places })
}

fn report(outcome: &Result<Compiled, String>, input: &Path) {
    match outcome {
        Ok(compiled) => println!("compiled {} (mounting {})", input.display(), compiled.component),
        Err(report) => eprintln!("{report}"),
    }
}

/// Answer one HTTP request.
fn handle(mut stream: TcpStream, shared: &Shared) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    reader.read_line(&mut request_line)?;
    let mut headers = Vec::new();
    loop {
        let mut header = String::new();
        if reader.read_line(&mut header)? <= 2 {
            break;
        }
        headers.push(header.trim_end().to_string());
    }

    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET").to_string();
    let target = parts.next().unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));

    // DNS rebinding: a website can point its own name at 127.0.0.1, and
    // its pages could then read this server's answers (the app's code, its
    // files, the API behind --api). A browser always says which name it
    // asked for, so only localhost's names are answered.
    if let Some(host) = header(&headers, "host")
        && !host_allowed(host, &shared.allow_hosts)
    {
        let name = host_name(host);
        let message = format!(
            "spidder dev answers requests for localhost only, and this one was for `{host}`. \
             That keeps other websites from reading your app. If you opened it through a \
             forwarded address (a Codespace, a tunnel), run: spidder dev --allow-host {name}\n"
        );
        return respond(&mut stream, "403 Forbidden", "text/plain; charset=utf-8", &message);
    }

    // The app's own API, on the developer's backend.
    if let Some(api) = &shared.api
        && let Some(target) = for_backend(target, shared.api_path.as_deref())
    {
        return proxy(&mut stream, &mut reader, api, &method, &target, &headers);
    }
    let mut missing = |stream: &mut TcpStream| {
        // An unread body would end the connection before the answer is read.
        let length = header(&headers, "content-length").and_then(|value| value.parse().ok()).unwrap_or(0);
        std::io::copy(&mut std::io::Read::take(&mut reader, length), &mut std::io::sink())?;
        let detail = crate::check::json_string(&no_backend(path, shared.api.as_deref(), shared.api_path.as_deref()));
        respond(stream, "404 Not Found", "application/json", &format!("{{\"detail\":{detail}}}"))
    };
    if !matches!(method.as_str(), "GET" | "HEAD") {
        return missing(&mut stream);
    }

    match path {
        "/" | "/index.html" => {
            let build = shared.build.lock().expect("build lock");
            let page = page(&build, shared.inspect.as_ref());
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", &page)
        }
        "/runtime.js" => respond(&mut stream, "200 OK", JS, crate::RUNTIME_JS),
        // Tailwind's in-browser compiler, the version production builds
        // use, shipped inside spidder: the dev page needs no network.
        "/__spidder/tailwind.js" => respond(&mut stream, "200 OK", JS, super::tailwind::BROWSER_JS),
        "/__events" => {
            let since = query
                .split('&')
                .find_map(|pair| pair.strip_prefix("v="))
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            events(&mut stream, shared, since)
        }
        // Click to code: the box that says which Python made a part of the
        // page.
        "/__spidder/inspect.js" if shared.inspect.is_some() => respond(&mut stream, "200 OK", JS, super::inspect::JS),
        // What the elements on the page are, and what changes them.
        "/__spidder/places.json" if shared.inspect.is_some() => {
            let build = shared.build.lock().expect("build lock");
            match &build.outcome {
                Ok(compiled) => respond(&mut stream, "200 OK", "application/json", compiled.places.as_deref().unwrap_or("{}")),
                Err(_) => respond(&mut stream, "503 Service Unavailable", "application/json", "{}"),
            }
        }
        // A module of the project: the entry, or a file it imports.
        module if module.ends_with(".js") || module.ends_with(".mjs") || module.ends_with(".js.map") => {
            let build = shared.build.lock().expect("build lock");
            match &build.outcome {
                Ok(compiled) => match compiled.modules.iter().find(|(url, _)| *url == module[1..]) {
                    Some((_, js)) => {
                        let kind = if module.ends_with(".map") { "application/json" } else { JS };
                        respond(&mut stream, "200 OK", kind, js)
                    }
                    None => respond(&mut stream, "404 Not Found", "text/plain", "not found"),
                },
                // The page shows the error; no module is served meanwhile.
                Err(_) => respond(&mut stream, "503 Service Unavailable", JS, ""),
            }
        }
        other => match public_file(&shared.public, other) {
            Some((bytes, kind)) => respond_file(&mut stream, &headers, kind, &bytes, method == "HEAD", ""),
            // In an app with pages, a path that is not a file, `/users/42`,
            // is one of them: the app is served, and its `Router` shows the
            // page. While the app does not compile, the error is served, so
            // reloading any page shows it.
            //
            // But not to code that asked for it, `fetch("/products")`,
            // which would take the page for its data.
            None if from_code(&headers) => missing(&mut stream),
            None if !other.rsplit('/').next().unwrap_or("").contains('.') => {
                let build = shared.build.lock().expect("build lock");
                if build.outcome.as_ref().map_or(true, |compiled| compiled.router) {
                    let page = page(&build, shared.inspect.as_ref());
                    respond(&mut stream, "200 OK", "text/html; charset=utf-8", &page)
                } else {
                    respond(&mut stream, "404 Not Found", "text/plain", "not found")
                }
            }
            None => respond(&mut stream, "404 Not Found", "text/plain", "not found"),
        },
    }
}

pub(super) const JS: &str = "text/javascript; charset=utf-8";

/// A request header's value, by name in any case.
pub(super) fn header<'a>(headers: &'a [String], name: &str) -> Option<&'a str> {
    headers.iter().find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

/// A `Host` header's name, without its port: `localhost:8000` is
/// `localhost`, `[::1]:8000` is `[::1]`.
fn host_name(host: &str) -> &str {
    if host.starts_with('[') {
        return host.split_inclusive(']').next().unwrap_or(host);
    }
    host.split(':').next().unwrap_or(host)
}

/// Whether `host` names this machine, or a name the developer allowed.
pub(super) fn host_allowed(host: &str, allowed: &[String]) -> bool {
    let name = host_name(host).to_ascii_lowercase();
    let name = name.strip_suffix('.').unwrap_or(&name);
    // `*.localhost` is this machine too: browsers never look it up.
    name == "localhost"
        || name.ends_with(".localhost")
        || name == "127.0.0.1"
        || name == "[::1]"
        || allowed.iter().any(|allowed| allowed.eq_ignore_ascii_case(name))
}

/// What to ask the backend for, if a request is the backend's to answer:
/// one under `/api`, as it is, or one under the path in `api-path`, without
/// that path.
fn for_backend(target: &str, api_path: Option<&str>) -> Option<String> {
    let rest = target.strip_prefix(api_path.unwrap_or("/api"))?;
    let ours = rest.is_empty() || rest.starts_with(['/', '?']);
    ours.then(|| match api_path {
        None => target.to_string(),
        Some(_) if rest.starts_with('/') => rest.to_string(),
        Some(_) => format!("/{rest}"),
    })
}

/// Whether code on a page asked, with `fetch()`, and not the browser for a
/// page, a picture or a script. Every browser says which.
fn from_code(headers: &[String]) -> bool {
    header(headers, "sec-fetch-dest") == Some("empty")
}

/// Why a request for `path` didn't go to a backend, and the setting that
/// sends it there. A page shows it as its `error`, up to 300 characters.
fn no_backend(path: &str, api: Option<&str>, api_path: Option<&str>) -> String {
    let shown: String = path.chars().take(60).collect();
    let more = if shown.len() < path.len() { "..." } else { "" };
    let under = path.strip_prefix("/api").is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
    let why = match (api, api_path) {
        (None, None) if under => "it has no backend to ask. Name yours: api = \"http://127.0.0.1:8000\"".to_string(),
        (None, None) => "it has no backend to ask. Name yours: api = \"http://127.0.0.1:8000\", and api-path = \"/backend\", \
                         as its addresses don't start with /api"
            .to_string(),
        (None, Some(_)) => "api-path has no backend to go with. Name yours: api = \"http://127.0.0.1:8000\"".to_string(),
        (Some(_), None) => "only /api/... goes to the backend. Add api-path = \"/backend\", and run `spidder api` again".to_string(),
        (Some(_), Some(at)) => {
            let at: String = at.chars().take(40).collect();
            format!("api-path sends only {at}/... to the backend. Run `spidder api` again")
        }
    };
    format!("spidder dev has nothing at {shown}{more}, and {why} (pyproject.toml, [tool.spidder])")
}

/// Forward one request to the backend at `api` and copy its answer back.
///
/// Plain HTTP only, which is what a backend on the developer's own machine
/// speaks. The request is sent with `Connection: close`, so the answer ends
/// when the backend closes the connection.
fn proxy(
    stream: &mut TcpStream,
    reader: &mut BufReader<TcpStream>,
    api: &str,
    method: &str,
    target: &str,
    headers: &[String],
) -> std::io::Result<()> {
    use std::io::Read;

    let length: usize = headers
        .iter()
        .find_map(|header| {
            let (name, value) = header.split_once(':')?;
            name.trim().eq_ignore_ascii_case("content-length").then(|| value.trim().parse().ok())?
        })
        .unwrap_or(0);
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;

    let Some((host, base)) = api.strip_prefix("http://").map(|rest| match rest.split_once('/') {
        Some((host, base)) => (host.to_string(), format!("/{}", base.trim_end_matches('/'))),
        None => (host_only(rest), String::new()),
    }) else {
        let message = format!("--api must start with http:// (got {api})");
        return respond(stream, "502 Bad Gateway", "text/plain; charset=utf-8", &message);
    };

    let mut upstream = match TcpStream::connect(&host) {
        Ok(upstream) => upstream,
        Err(err) => {
            let message = format!(
                "spidder dev could not reach the API at {api}: {err}. Is the backend running? \
                 (`api` in pyproject.toml, or --api)"
            );
            return respond(stream, "502 Bad Gateway", "text/plain; charset=utf-8", &message);
        }
    };
    let mut request = format!("{method} {base}{target} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n");
    for header in headers {
        let name = header.split(':').next().unwrap_or("").trim();
        if !name.eq_ignore_ascii_case("host") && !name.eq_ignore_ascii_case("connection") {
            request.push_str(header);
            request.push_str("\r\n");
        }
    }
    request.push_str("\r\n");
    upstream.write_all(request.as_bytes())?;
    upstream.write_all(&body)?;
    upstream.flush()?;
    std::io::copy(&mut upstream, stream)?;
    stream.flush()
}

fn host_only(rest: &str) -> String {
    rest.trim_end_matches('/').to_string()
}

/// A file from `public/`, with its content type. Paths that try to leave
/// the folder (`..`) are refused.
pub(super) fn public_file(public: &Path, url: &str) -> Option<(Vec<u8>, &'static str)> {
    let (file, kind) = public_path(public, url)?;
    Some((std::fs::read(file).ok()?, kind))
}

/// Where the file at `url` is in `public`, and its content type: None for
/// a path that is not a file there, or that tries to leave it (`..`).
pub(super) fn public_path(public: &Path, url: &str) -> Option<(PathBuf, &'static str)> {
    let relative = url.trim_start_matches('/');
    if relative.is_empty() || relative.split('/').any(|part| part == ".." || part.is_empty()) {
        return None;
    }
    let root = std::fs::canonicalize(public).ok()?;
    let file = std::fs::canonicalize(root.join(relative)).ok()?;
    if !file.starts_with(&root) || !file.is_file() {
        return None;
    }
    let kind = match file.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => JS,
        "json" | "map" => "application/json",
        "webmanifest" => "application/manifest+json",
        "wasm" => "application/wasm",
        "xml" => "application/xml",
        "txt" => "text/plain; charset=utf-8",
        "csv" => "text/csv; charset=utf-8",
        "md" => "text/markdown; charset=utf-8",
        "html" | "htm" => "text/html; charset=utf-8",
        "vtt" => "text/vtt; charset=utf-8",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "mp3" => "audio/mpeg",
        "m4a" => "audio/mp4",
        "wav" => "audio/wav",
        "ogg" | "oga" => "audio/ogg",
        "ogv" => "video/ogg",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    };
    Some((file, kind))
}

pub(super) fn respond_bytes(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len(),
    )?;
    stream.write_all(body)?;
    stream.flush()
}

/// What a request's `Range` header asks of a file `total` bytes long.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Range {
    /// No range, or one this server answers with the whole file, as HTTP
    /// allows: several ranges, or one it can't read.
    Whole,
    /// The bytes from `.0` to `.1`, both included.
    Part(usize, usize),
    /// A range that starts past the end: `416`.
    Unsatisfiable,
}

/// The range `Range: bytes=a-b` (or `a-`, or the last `-n`) asks for.
pub(super) fn range(headers: &[String], total: usize) -> Range {
    let Some(value) = header(headers, "range") else { return Range::Whole };
    let Some(spec) = value.trim().strip_prefix("bytes=") else { return Range::Whole };
    if spec.contains(',') {
        return Range::Whole;
    }
    let Some((start, end)) = spec.split_once('-') else { return Range::Whole };
    let (start, end) = (start.trim(), end.trim());
    let number = |text: &str| text.parse::<usize>().ok();
    match (start.is_empty(), end.is_empty()) {
        // The last n bytes.
        (true, false) => match number(end) {
            Some(0) => Range::Unsatisfiable,
            Some(_) if total == 0 => Range::Unsatisfiable,
            Some(last) => Range::Part(total.saturating_sub(last), total - 1),
            None => Range::Whole,
        },
        (false, _) => match (number(start), if end.is_empty() { Some(usize::MAX) } else { number(end) }) {
            (Some(start), Some(_)) if start >= total => Range::Unsatisfiable,
            (Some(start), Some(end)) if start <= end => Range::Part(start, end.min(total - 1)),
            _ => Range::Whole,
        },
        (true, true) => Range::Whole,
    }
}

/// A file's bytes as the answer, as hosts send files: `Accept-Ranges`, and a
/// `Range` request answered with `206` and just those bytes. Browsers ask
/// for media that way, and Chrome treats a video whose server answers `200`
/// to it as one that can't be seeked. `extra` holds more header lines, each
/// ending in `\r\n`.
pub(super) fn respond_file(
    stream: &mut TcpStream,
    headers: &[String],
    kind: &str,
    body: &[u8],
    head: bool,
    extra: &str,
) -> std::io::Result<()> {
    let total = body.len();
    let (status, part, span) = match range(headers, total) {
        Range::Whole => ("200 OK", body, String::new()),
        Range::Part(start, end) => ("206 Partial Content", &body[start..=end], format!("Content-Range: bytes {start}-{end}/{total}\r\n")),
        Range::Unsatisfiable => {
            write!(
                stream,
                "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{total}\r\nContent-Length: 0\r\n{extra}\
                 Cache-Control: no-store\r\nConnection: close\r\n\r\n"
            )?;
            return stream.flush();
        }
    };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n{span}Accept-Ranges: bytes\r\n{extra}\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n",
        part.len(),
    )?;
    if !head {
        stream.write_all(part)?;
    }
    stream.flush()
}

pub(super) fn respond(stream: &mut TcpStream, status: &str, kind: &str, body: &str) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{body}",
        body.len(),
    )?;
    stream.flush()
}

/// Hold a server-sent-events stream open until the build moves past `since`.
fn events(stream: &mut TcpStream, shared: &Shared, since: u64) -> std::io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\nretry: 500\n\n"
    )?;
    stream.flush()?;

    let mut build = shared.build.lock().expect("build lock");
    loop {
        if build.version > since {
            drop(build);
            write!(stream, "data: reload\n\n")?;
            return stream.flush();
        }
        // Wake up now and then to notice a closed tab: writing a comment to
        // a closed connection fails, which ends this thread.
        let (next, _) = shared
            .changed
            .wait_timeout(build, Duration::from_secs(15))
            .expect("build lock");
        build = next;
        if build.version <= since {
            drop(build);
            write!(stream, ": keep-alive\n\n")?;
            stream.flush()?;
            build = shared.build.lock().expect("build lock");
        }
    }
}

/// Errors the app raises while it runs, shown in a panel as compile errors
/// are: the Python exception, and the component and file it came from, read
/// from the error's stack. A page with an `error=` page still shows it; this
/// is for whoever is developing the app. Runs before the app, so it sees
/// errors raised while the app is first built.
const RUNTIME_ERRORS: &str = r#"
      (() => {
        let list = null;
        // The component and the Python file of the first frame in the app's own code.
        const locate = async (error) => {
          const stack = (error && error.stack) || "";
          for (const match of stack.matchAll(/(https?:\/\/[^\s)]+?\.js):(\d+):\d+/g)) {
            const url = new URL(match[1]);
            if (url.origin !== location.origin || url.pathname === "/runtime.js") continue;
            const file = url.pathname.slice(1).replace(/\.js$/, ".py");
            try {
              const lines = (await (await fetch(url)).text()).split("\n");
              for (let i = Number(match[2]) - 1; i >= 0; i--) {
                const found = lines[i].match(/^(?:export )?function (\w+)\(/);
                if (found) return `in ${found[1]}, ${file}`;
              }
            } catch {}
            return `in ${file}`;
          }
          return "";
        };
        const show = async (error) => {
          const text = error instanceof Error
            ? (error.message ? `${error.name}: ${error.message}` : error.name)
            : String(error);
          const where = await locate(error);
          if (!list) {
            const panel = document.createElement("div");
            panel.id = "spidder-runtime-error";
            panel.style.cssText = "position:fixed;left:1rem;right:1rem;bottom:1rem;z-index:2147483647;max-height:45vh;overflow:auto;background:#1e1e1e;color:#fee2e2;border:1px solid #f87171;border-radius:8px;padding:1rem 1.25rem;font:13px/1.5 ui-monospace,monospace;box-shadow:0 10px 40px rgba(0,0,0,.5)";
            const head = document.createElement("div");
            head.style.cssText = "display:flex;justify-content:space-between;gap:1rem;color:#fca5a5;font-weight:bold;margin-bottom:.5rem";
            head.textContent = "Your app raised an error while it ran. The browser's console has the full trace.";
            const close = document.createElement("button");
            close.textContent = "×";
            close.title = "Hide until the next error";
            close.style.cssText = "background:none;border:0;color:#fca5a5;font-size:18px;cursor:pointer;line-height:1";
            close.onclick = () => { panel.remove(); list = null; };
            head.appendChild(close);
            list = document.createElement("ol");
            list.style.cssText = "margin:0;padding:0;list-style:none";
            panel.append(head, list);
            document.body.appendChild(panel);
          }
          const item = document.createElement("li");
          item.style.cssText = "padding:.35rem 0;border-top:1px solid rgba(248,113,113,.25);white-space:pre-wrap";
          item.textContent = where ? `${text}\n  ${where}` : text;
          list.appendChild(item);
          while (list.children.length > 5) list.firstChild.remove();
        };
        addEventListener("error", (event) => show(event.error ?? event.message));
        addEventListener("unhandledrejection", (event) => show(event.reason));
      })();
    "#;

/// The page: the app, or the compile error, plus the reload hook.
fn page(build: &Build, inspect: Option<&Inspect>) -> String {
    let head = dev_head(build);
    let inspect = inspect.map_or(String::new(), |inspect| {
        let keys = inspect.shortcut.attribute();
        format!("\n    <script type=\"module\" src=\"/__spidder/inspect.js\" data-shortcut=\"{keys}\"></script>")
    });
    let body = match &build.outcome {
        Ok(compiled) => format!(
            r#"<div id="app"></div>
    <script>{RUNTIME_ERRORS}</script>
    <script type="module">
      import {{ mount, saveDevState }} from "/runtime.js";
      import {{ {name} }} from "/{entry}";
      mount({name}, document.getElementById("app"));
      // Each state() keeps its value over the reload after a save.
      window.__spidderKeep = saveDevState;
    </script>{inspect}"#,
            name = compiled.component,
            entry = compiled.entry,
        ),
        Err(report) => format!(
            r#"<div style="position:fixed;inset:0;overflow:auto;background:#1e1e1e;color:#f87171;padding:2rem;font:14px/1.5 ui-monospace,monospace">
      <div style="color:#fca5a5;font-weight:bold;margin-bottom:1rem">spidder could not compile your file. Save it again once it is fixed.</div>
      <pre id="spidder-error" style="white-space:pre-wrap;color:#fee2e2">{}</pre>
    </div>"#,
            escape(report)
        ),
    };
    format!(
        r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />{theme_script}{app}
    <title>{title}</title>
    <script src="/__spidder/tailwind.js"></script>
    <style type="text/tailwindcss">
{theme}    </style>
  </head>
  <body>
    {body}
    <script>
      // Live reload: the server answers once the file has been recompiled.
      new EventSource("/__events?v={version}").onmessage = () => {{
        window.__spidderKeep?.();
        location.reload();
      }};
    </script>
  </body>
</html>
"#,
        version = build.version,
        // A bad `accent` setting is reported by `spidder build`; here the
        // page keeps the default rather than failing to load.
        theme = super::tailwind::theme().unwrap_or_else(|_| super::tailwind::THEME.to_string()),
        // The tab is named as the built page will be (see `head`), and
        // starts in the same theme. A bad `title` or `theme` is reported by
        // `spidder build`, as `accent` is.
        title = escape(&head.title),
        theme_script = head.theme_script(),
        app = head.app_tag(),
    )
}

/// The head the built page will have, or what stands for it here: the
/// component's name, or "spidder dev" over a compile error, and light.
fn dev_head(build: &Build) -> super::head::Head {
    let fallback = |title: &str| super::head::Head { title: title.to_string(), description: None, theme: Default::default(), app: title.to_string() };
    match &build.outcome {
        Ok(compiled) => super::head::read(&compiled.component).unwrap_or_else(|_| fallback(&compiled.component)),
        Err(_) => fallback("spidder dev"),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_range_is_read_as_browsers_ask_for_media() {
        let asked = |value: &str, total: usize| range(&[format!("Range: {value}")], total);
        assert_eq!(asked("bytes=0-99", 1000), Range::Part(0, 99));
        assert_eq!(asked("bytes=990-", 1000), Range::Part(990, 999));
        assert_eq!(asked("bytes=-5", 1000), Range::Part(995, 999));
        assert_eq!(asked("bytes=-5000", 1000), Range::Part(0, 999));
        assert_eq!(asked("bytes=0-99999", 1000), Range::Part(0, 999));
        assert_eq!(asked("bytes=1000-", 1000), Range::Unsatisfiable);
        assert_eq!(asked("bytes=-0", 1000), Range::Unsatisfiable);
        assert_eq!(asked("bytes=0-", 0), Range::Unsatisfiable);
        // Answered with the whole file: no range, several, or one not read.
        assert_eq!(range(&[], 1000), Range::Whole);
        assert_eq!(asked("bytes=0-1,5-9", 1000), Range::Whole);
        assert_eq!(asked("bytes=9-5", 1000), Range::Whole);
        assert_eq!(asked("items=0-5", 1000), Range::Whole);
    }
    use super::*;

    #[test]
    fn only_localhost_names_are_answered() {
        for host in ["localhost", "localhost:8000", "LOCALHOST:8000", "127.0.0.1:8000", "[::1]:8000", "app.localhost:8000", "localhost.:8000"] {
            assert!(host_allowed(host, &[]), "{host}");
        }
        for host in ["evil.example:8000", "127.0.0.1.evil.example", "localhost.evil.example", "localhostx:8000", "[::2]:8000", ""] {
            assert!(!host_allowed(host, &[]), "{host}");
        }
        let allowed = ["abc-8000.app.github.dev".to_string()];
        assert!(host_allowed("abc-8000.app.github.dev", &allowed));
        assert!(!host_allowed("xyz-8000.app.github.dev", &allowed));
    }

    #[test]
    fn the_dev_page_shows_errors_the_app_raises() {
        let ok = Build {
            version: 1,
            outcome: Ok(Compiled { modules: Vec::new(), component: "App".into(), entry: "app.js".into(), router: false, places: None }),
        };
        let html = page(&ok, None);
        let panel = html.find("spidder-runtime-error").expect("the error panel");
        // Before the app, so errors while it is first built are seen.
        assert!(panel < html.find("mount(App").unwrap(), "{html}");
        assert!(html.contains(r#"addEventListener("error""#), "{html}");
        assert!(html.contains(r#"addEventListener("unhandledrejection""#), "{html}");
    }

    #[test]
    fn the_dev_page_uses_the_tailwind_production_builds_use() {
        let html = page(&Build { version: 1, outcome: Err("broken".into()) }, None);
        // Tailwind from the dev server itself: nothing from the network.
        assert!(html.contains("<script src=\"/__spidder/tailwind.js\"></script>"), "{html}");
        assert!(!html.contains("https://"), "{html}");
        // The served compiler is the version `spidder build` uses: Tailwind
        // v4, which has classes the library uses (`bg-linear-to-b`, say).
        let tailwind = super::super::tailwind::BROWSER_JS;
        let version = super::super::tailwind::VERSION;
        assert!(tailwind[..200].contains(&format!("=\"{version}\";")), "the vendored Tailwind is not {version}");
        // And spidder.ui's animations, as production gets them.
        assert!(html.contains("<style type=\"text/tailwindcss\">"), "{html}");
        assert!(html.contains("@keyframes spidder-dots"), "{html}");
    }
}
