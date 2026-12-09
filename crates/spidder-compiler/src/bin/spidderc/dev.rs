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
    module: String,
    /// The component that `/` mounts.
    component: String,
}

/// The latest build, and a signal for waiting until it changes.
struct Shared {
    build: Mutex<Build>,
    changed: Condvar,
}

pub struct Options {
    pub input: PathBuf,
    pub port: u16,
    /// Mount this component instead of the last one in the file.
    pub component: Option<String>,
}

/// Run the server until the process is stopped.
pub fn serve(options: Options) -> Result<(), String> {
    let listener = TcpListener::bind(("127.0.0.1", options.port))
        .map_err(|err| format!("cannot listen on port {}: {err}", options.port))?;
    let address = listener.local_addr().map_err(|err| err.to_string())?;

    let first = compile(&options.input, options.component.as_deref());
    report(&first, &options.input);
    let shared = Arc::new(Shared {
        build: Mutex::new(Build { version: 1, outcome: first }),
        changed: Condvar::new(),
    });

    // Printed before serving, so a test or a script can read the port.
    println!("serving {} at http://{address}/", options.input.display());
    println!("watching for changes; press Ctrl+C to stop");
    let _ = std::io::stdout().flush();

    {
        let shared = Arc::clone(&shared);
        thread::spawn(move || watch(&options.input, options.component.as_deref(), &shared));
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

/// Recompile whenever the file's modification time changes.
fn watch(input: &Path, component: Option<&str>, shared: &Shared) {
    let mut seen = modified(input);
    loop {
        thread::sleep(POLL);
        let now = modified(input);
        if now == seen {
            continue;
        }
        seen = now;
        let outcome = compile(input, component);
        report(&outcome, input);
        let mut build = shared.build.lock().expect("build lock");
        build.version += 1;
        build.outcome = outcome;
        shared.changed.notify_all();
    }
}

fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|meta| meta.modified()).ok()
}

/// Compile `input`, choosing the component to mount.
fn compile(input: &Path, component: Option<&str>) -> Result<Compiled, String> {
    let filename = input.display().to_string();
    let source = std::fs::read_to_string(input)
        .map_err(|err| format!("error: cannot read {filename}: {err}"))?;
    let module = spidder_compiler::analyse::analyse(&source)
        .map_err(|err| err.report(&source, &filename))?;

    let names: Vec<&str> = module.components.iter().map(|c| c.name.as_str()).collect();
    let component = match component {
        Some(wanted) if names.contains(&wanted) => wanted.to_string(),
        Some(wanted) => {
            return Err(format!(
                "error: no component named `{wanted}` in {filename} (found: {})",
                names.join(", ")
            ));
        }
        // By convention the app comes last, after the pieces it uses.
        None => names.last().expect("analyse requires a component").to_string(),
    };
    Ok(Compiled { module: spidder_compiler::codegen::emit(&module), component })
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
    // Skip the headers; nothing here depends on them.
    let mut header = String::new();
    while reader.read_line(&mut header)? > 2 {
        header.clear();
    }

    let target = request_line.split_whitespace().nth(1).unwrap_or("/");
    let (path, query) = target.split_once('?').unwrap_or((target, ""));

    match path {
        "/" | "/index.html" => {
            let build = shared.build.lock().expect("build lock");
            let page = page(&build);
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", &page)
        }
        "/app.js" => {
            let build = shared.build.lock().expect("build lock");
            match &build.outcome {
                Ok(compiled) => respond(&mut stream, "200 OK", JS, &compiled.module),
                Err(_) => respond(&mut stream, "503 Service Unavailable", JS, ""),
            }
        }
        "/runtime.js" => respond(&mut stream, "200 OK", JS, spidder_compiler::RUNTIME_JS),
        "/__events" => {
            let since = query
                .split('&')
                .find_map(|pair| pair.strip_prefix("v="))
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            events(&mut stream, shared, since)
        }
        _ => respond(&mut stream, "404 Not Found", "text/plain", "not found"),
    }
}

const JS: &str = "text/javascript; charset=utf-8";

fn respond(stream: &mut TcpStream, status: &str, kind: &str, body: &str) -> std::io::Result<()> {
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

/// The page: the app, or the compile error, plus the reload hook.
fn page(build: &Build) -> String {
    let body = match &build.outcome {
        Ok(compiled) => format!(
            r#"<div id="app"></div>
    <script type="module">
      import {{ mount }} from "/runtime.js";
      import {{ {name} }} from "/app.js";
      mount({name}, document.getElementById("app"));
    </script>"#,
            name = compiled.component,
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
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>spidder dev</title>
    <script src="https://cdn.tailwindcss.com"></script>
  </head>
  <body>
    {body}
    <script>
      // Live reload: the server answers once the file has been recompiled.
      new EventSource("/__events?v={version}").onmessage = () => location.reload();
    </script>
  </body>
</html>
"#,
        version = build.version,
    )
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
