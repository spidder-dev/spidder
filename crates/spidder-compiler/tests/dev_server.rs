//! End-to-end test of `spidderc dev`: the real binary, over real HTTP.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Stops the server even when an assertion fails.
struct Server {
    child: Child,
    address: String,
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start(file: &Path, extra: &[&str]) -> Server {
    start_in(Path::new("."), file, extra)
}

/// Started in `folder`, whose `pyproject.toml` it reads.
fn start_in(folder: &Path, file: &Path, extra: &[&str]) -> Server {
    let mut child = Command::new(env!("CARGO_BIN_EXE_spidder"))
        .current_dir(folder)
        .arg("dev")
        .arg(file)
        .args(["--port", "0"])
        .args(extra)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start spidderc dev");
    let stdout = child.stdout.take().expect("stdout");
    let mut lines = BufReader::new(stdout).lines();
    let address = loop {
        let line = lines.next().expect("server printed its address").expect("utf-8");
        if let Some(rest) = line.split("http://").nth(1) {
            break rest.trim_end_matches('/').to_string();
        }
    };
    // Keep draining stdout so the server never blocks on a full pipe.
    std::thread::spawn(move || for _ in lines {});
    Server { child, address }
}

/// GET `path`, returning the status line and body.
fn get(server: &Server, path: &str) -> (String, String) {
    let mut stream = TcpStream::connect(&server.address).expect("connect");
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    write!(stream, "GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    let (head, body) = response.split_once("\r\n\r\n").expect("headers end");
    (head.lines().next().unwrap_or_default().to_string(), body.to_string())
}

/// The page's live-reload version, from `/__events?v=N`.
fn version(page: &str) -> u64 {
    let start = page.find("/__events?v=").expect("reload hook") + "/__events?v=".len();
    page[start..].chars().take_while(char::is_ascii_digit).collect::<String>().parse().unwrap()
}

/// Wait until the server reports a build newer than `since`.
fn wait_for_reload(server: &Server, since: u64) {
    let mut stream = TcpStream::connect(&server.address).expect("connect");
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    write!(stream, "GET /__events?v={since} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut seen = String::new();
    let mut buffer = [0u8; 256];
    while !seen.contains("data: reload") {
        let read = stream.read(&mut buffer).expect("event stream stays open until a change");
        assert!(read > 0, "event stream closed without a reload:\n{seen}");
        seen.push_str(&String::from_utf8_lossy(&buffer[..read]));
    }
}

/// Write `source`, making sure the modification time moves on.
fn save(file: &Path, source: &str) {
    let before = std::fs::metadata(file).and_then(|m| m.modified()).ok();
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        std::fs::write(file, source).unwrap();
        let after = std::fs::metadata(file).and_then(|m| m.modified()).ok();
        if after != before || Instant::now() > deadline {
            return;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn temp_file(name: &str, source: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-dev-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("app.py");
    std::fs::write(&file, source).unwrap();
    file
}

const APP: &str = r#"
@component
def Badge(label: str):
    return span(label)

@component
def App():
    count, set_count = state(0)
    return div(Badge(f"Count {count}"), button("Add", on_click=lambda: set_count(count + 1)))
"#;

#[test]
fn serves_recompiles_and_reports_errors() {
    let file = temp_file("main", APP);
    let server = start(&file, &[]);

    // The page mounts the last component, the app.
    let (status, page) = get(&server, "/");
    assert!(status.contains("200"), "{status}");
    assert!(page.contains("import { App } from \"/app.js\""), "{page}");
    assert!(page.contains("mount(App,"), "{page}");

    let (_, module) = get(&server, "/app.js");
    assert!(module.contains("export function App()"), "{module}");
    let (_, runtime) = get(&server, "/runtime.js");
    assert!(runtime.contains("export function mount("), "runtime is served");
    let (status, _) = get(&server, "/nope");
    assert!(status.contains("404"), "{status}");

    // Saving the file recompiles it and tells the open page to reload.
    let first = version(&page);
    save(&file, &APP.replace("\"Add\"", "\"Add one\""));
    wait_for_reload(&server, first);
    let (_, module) = get(&server, "/app.js");
    assert!(module.contains("\"Add one\""), "the new source is served:\n{module}");

    // A compile error replaces the page with the report, Python line and all.
    let (_, page) = get(&server, "/");
    let second = version(&page);
    assert!(second > first);
    save(&file, &APP.replace("count + 1", "count + mising"));
    wait_for_reload(&server, second);
    let (_, page) = get(&server, "/");
    assert!(page.contains("`mising` is not defined in this component"), "{page}");
    assert!(page.contains("app.py:9:"), "the report names the line:\n{page}");
    assert!(!page.contains("mount("), "a broken build mounts nothing:\n{page}");
    let (status, _) = get(&server, "/app.js");
    assert!(status.contains("503"), "{status}");

    // Fixing it brings the app back.
    let third = version(&page);
    save(&file, APP);
    wait_for_reload(&server, third);
    let (_, page) = get(&server, "/");
    assert!(page.contains("mount(App,"), "{page}");
}

/// The page can ask what each of its elements is: see tests/inspect.rs.
#[test]
fn the_places_on_the_page_are_those_of_the_last_save() {
    let source = "from spidder import button, component, state\n\n@component\ndef App():\n    n, set_n = state(0)\n    return button(f\"{n}\", on_click=lambda: set_n(n + 1))\n";
    let file = temp_file("places", source);
    let server = start(&file, &[]);
    let line = |server: &Server| {
        let (status, body) = get(server, "/__spidder/places.json");
        assert!(status.contains("200"), "{status}");
        let places: serde_json::Value = serde_json::from_str(&body).expect("JSON");
        let app = places["files"]["app.py"].clone();
        let value = &app["components"]["App"]["values"]["n"];
        assert_eq!(value["set_by"][0]["event"], "click", "{body}");
        app["places"].as_object().expect("places").values().next().expect("a button")["line"].clone()
    };
    assert_eq!(line(&server), 6);

    // Two lines more above it.
    let before = version(&get(&server, "/").1);
    save(&file, &format!("# One\n# Two\n{source}"));
    wait_for_reload(&server, before);
    assert_eq!(line(&server), 8);

    // While the app doesn't compile, the page shows why: it has no places.
    let before = version(&get(&server, "/").1);
    save(&file, "def broken(:\n");
    wait_for_reload(&server, before);
    let (status, _) = get(&server, "/__spidder/places.json");
    assert!(status.contains("503"), "{status}");
}

/// `inspect = false`: the page is as it would be without click to code, and
/// the server says nothing about its Python.
#[test]
fn the_page_says_nothing_of_its_python_when_told_not_to() {
    let folder = std::env::temp_dir().join(format!("spidder-dev-inspect-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("app.py"), APP).unwrap();
    for (setting, status) in [("inspect = \"alt+i\"", "200"), ("inspect = false", "404")] {
        std::fs::write(folder.join("pyproject.toml"), format!("[tool.spidder]\n{setting}\n")).unwrap();
        let server = start_in(&folder, Path::new("app.py"), &[]);
        for path in ["/__spidder/inspect.js", "/__spidder/places.json"] {
            assert!(get(&server, path).0.contains(status), "{path} with {setting}");
        }
        let page = get(&server, "/").1;
        assert_eq!(page.contains("data-shortcut=\"alt+i\""), status == "200", "{page}");
        assert_eq!(get(&server, "/app.js").1.contains("$from"), status == "200", "{setting}");
    }
}

#[test]
fn component_can_be_chosen() {
    let file = temp_file("choose", APP);
    let server = start(&file, &["--component", "Badge"]);
    let (_, page) = get(&server, "/");
    assert!(page.contains("mount(Badge,"), "{page}");
}

#[test]
fn a_page_path_serves_an_app_with_pages() {
    let source = "@component\ndef Home():\n    return p(\"home\")\n\n\
                  @component\ndef App():\n    return div(Router({\"/\": Home}))\n";
    let file = temp_file("paths", source);
    let server = start(&file, &[]);
    let (status, page) = get(&server, "/users/42");
    assert!(status.contains("200"), "{status}");
    assert!(page.contains("mount(App,"), "{page}");
    // A missing file is still a 404, not the app.
    let (status, _) = get(&server, "/missing.png");
    assert!(status.contains("404"), "{status}");
}

#[test]
fn error_reports_are_escaped() {
    // `<` in the source must not become markup in the error page.
    let source = "@component\ndef App():\n    return p(\"<b>\" + nope)\n";
    let file = temp_file("escape", source);
    let server = start(&file, &[]);
    let (_, page) = get(&server, "/");
    assert!(page.contains("&lt;b&gt;"), "{page}");
    assert!(!page.contains("\"<b>\""), "{page}");
}

#[test]
fn imported_files_are_served_and_watched() {
    let file = temp_file("imports", "from ui import Badge\n\n@component\ndef App():\n    return Badge(\"hi\")\n");
    let ui = file.with_file_name("ui.py");
    let badge = "@component\ndef Badge(label: str):\n    return span(label)\n";
    std::fs::write(&ui, badge).unwrap();
    let server = start(&file, &[]);

    let (_, module) = get(&server, "/app.js");
    assert!(module.contains(r#"import { Badge } from "./ui.js";"#), "{module}");
    let (status, ui_module) = get(&server, "/ui.js");
    assert!(status.contains("200") && ui_module.contains("export function Badge("), "{ui_module}");

    // Saving the imported file, not the entry, reloads the page.
    let (_, page) = get(&server, "/");
    let first = version(&page);
    save(&ui, &badge.replace("return span(label)", "return p(label)"));
    wait_for_reload(&server, first);
    let (_, ui_module) = get(&server, "/ui.js");
    assert!(ui_module.contains(r#"createElement("p")"#), "{ui_module}");
}

#[test]
fn public_files_are_served_and_kept_inside_their_folder() {
    let file = temp_file("public", APP);
    let public = file.with_file_name("public");
    std::fs::create_dir_all(public.join("img")).unwrap();
    std::fs::write(public.join("img/logo.svg"), "<svg/>").unwrap();
    let server = start(&file, &[]);

    let (status, body) = get(&server, "/img/logo.svg");
    assert!(status.contains("200") && body == "<svg/>", "{status} {body}");
    // Nothing outside public/, however the path is written.
    for path in ["/../app.py", "/img/../../app.py", "/%2e%2e/app.py", "/missing.png"] {
        let (status, _) = get(&server, path);
        assert!(status.contains("404"), "{path}: {status}");
    }
}

#[test]
fn a_public_file_answers_a_range_so_media_can_be_seeked() {
    let file = temp_file("range", APP);
    let public = file.with_file_name("public");
    std::fs::create_dir_all(&public).unwrap();
    std::fs::write(public.join("clip.mp4"), "0123456789".repeat(20)).unwrap();
    let server = start(&file, &[]);
    let (status, body) = request(&server, "GET /clip.mp4 HTTP/1.1\r\nHost: 127.0.0.1\r\nRange: bytes=0-9\r\nConnection: close\r\n\r\n");
    assert!(status.contains("206 Partial Content") && body == "0123456789", "{status} {body}");
    let (status, _) = request(&server, "GET /clip.mp4 HTTP/1.1\r\nHost: 127.0.0.1\r\nRange: bytes=500-\r\nConnection: close\r\n\r\n");
    assert!(status.contains("416"), "{status}");
}

#[cfg(unix)]
#[test]
fn a_link_inside_public_cannot_reach_outside_it() {
    let file = temp_file("symlink", APP);
    let public = file.with_file_name("public");
    std::fs::create_dir_all(&public).unwrap();
    // A link with an innocent name, pointing at the app's source.
    let link = public.join("notes.txt");
    let _ = std::fs::remove_file(&link);
    std::os::unix::fs::symlink(&file, &link).unwrap();
    let server = start(&file, &[]);

    let (status, body) = get(&server, "/notes.txt");
    assert!(status.contains("404"), "a link out of public/ is refused: {status} {body}");
}

/// A stand-in backend: answers each request with what it received.
fn fake_backend() -> u16 {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            let mut length = 0usize;
            let mut auth = String::new();
            loop {
                let mut header = String::new();
                if reader.read_line(&mut header).unwrap() <= 2 {
                    break;
                }
                let lower = header.to_ascii_lowercase();
                if let Some(value) = lower.strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                if lower.starts_with("authorization:") {
                    auth = header.trim_end().to_string();
                }
            }
            let mut body = vec![0u8; length];
            reader.read_exact(&mut body).unwrap();
            let answer = format!("{} | {} | {}", first.trim_end(), auth, String::from_utf8_lossy(&body));
            write!(
                stream,
                "HTTP/1.1 201 Created\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}",
                answer.len()
            )
            .unwrap();
        }
    });
    port
}

/// Send any request, returning the status line and body.
fn request(server: &Server, raw: &str) -> (String, String) {
    let mut stream = TcpStream::connect(&server.address).expect("connect");
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    stream.write_all(raw.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).expect("read response");
    let (head, body) = response.split_once("\r\n\r\n").expect("headers end");
    (head.lines().next().unwrap_or_default().to_string(), body.to_string())
}

#[test]
fn api_requests_are_forwarded_to_the_backend() {
    let backend = fake_backend();
    let file = temp_file("proxy", APP);
    let server = start(&file, &["--api", &format!("http://127.0.0.1:{backend}")]);

    let body = r#"{"text":"milk"}"#;
    let (status, answer) = request(
        &server,
        &format!(
            "POST /api/todos?x=1 HTTP/1.1\r\nHost: localhost\r\nAuthorization: Bearer abc\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        ),
    );
    // The backend's own status and answer come back unchanged.
    assert!(status.contains("201"), "{status}");
    assert_eq!(answer, r#"POST /api/todos?x=1 HTTP/1.1 | Authorization: Bearer abc | {"text":"milk"}"#);

    // Everything else is still served by spidder itself.
    let (status, page) = get(&server, "/");
    assert!(status.contains("200") && page.contains("mount(App,"), "{status}");
}

/// `api-path = "/shop"`: what is under it goes to the backend without it, as
/// a server that puts the backend at `/shop` sends it. Nothing else does.
#[test]
fn a_backend_at_a_path_gets_requests_without_it() {
    let backend = fake_backend();
    let file = temp_file("proxy-path", APP);
    let folder = file.parent().unwrap().join(format!("proxy-path-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let settings = |path: &str, api: &str| {
        let text = format!("[tool.spidder]\napi-path = \"{path}\"  # behind nginx\napi = \"http://127.0.0.1:{backend}{api}\"\n");
        std::fs::write(folder.join("pyproject.toml"), text).unwrap();
    };
    let asked = |server: &Server, target: &str| {
        let (status, answer) = get(server, target);
        if status.contains("201") { answer.split(" HTTP/1.1").next().unwrap().to_string() } else { status }
    };

    settings("/shop/", "");
    let server = start_in(&folder, &file, &[]);
    for (target, expected) in [
        ("/shop/api/todos?x=/shop/1", "GET /api/todos?x=/shop/1"),
        ("/shop", "GET /"),
        ("/shop?x=1", "GET /?x=1"),
        ("/shop/", "GET /"),
        ("/shop/shop/a", "GET /shop/a"),
    ] {
        assert_eq!(asked(&server, target), expected, "{target}");
    }
    for own in ["/", "/shopping", "/api/todos", "/a/shop/b"] {
        let said = asked(&server, own);
        assert!(!said.starts_with("GET"), "{own} went to the backend: {said}");
    }

    // The backend's own folder is in its address.
    settings("/v1", "/v1");
    let server = start_in(&folder, &file, &[]);
    assert_eq!(asked(&server, "/v1/todos"), "GET /v1/todos");

    // A setting that isn't a path here stops it, and says why.
    settings("//evil.example", "");
    let mut child = Command::new(env!("CARGO_BIN_EXE_spidder"))
        .args([Path::new("dev"), &file, Path::new("--port"), Path::new("0")])
        .current_dir(&folder)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let ended = (0..100).any(|_| {
        std::thread::sleep(Duration::from_millis(50));
        child.try_wait().unwrap().is_some()
    });
    // One that started would run on.
    let _ = child.kill();
    let output = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(ended, "it started with a bad api-path");
    assert!(!output.status.success() && said.contains("api-path must be a path on the app's own server"), "{said}");
}

#[test]
fn an_unreachable_backend_is_reported() {
    // A port with nothing listening on it.
    let unused = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let file = temp_file("proxy-down", APP);
    let server = start(&file, &["--api", &format!("http://127.0.0.1:{unused}")]);
    let (status, body) = get(&server, "/api/todos");
    assert!(status.contains("502"), "{status}");
    assert!(body.contains("could not reach the API") && body.contains("Is the backend running?"), "{body}");
}

/// What a page asks its backend for, and doesn't reach it: the answer says
/// which setting is missing, and is never the app's own page.
#[test]
fn a_request_that_finds_no_backend_names_the_setting() {
    let backend = fake_backend();
    let app = "from spidder import Router, component, p\n\n\n@component\ndef Home():\n    return p(\"hi\")\n\n\n\
               @component\ndef App():\n    return Router({\"/\": Home})\n";
    let file = temp_file("no-backend", app);
    let folder = file.parent().unwrap().join(format!("no-backend-{}", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    let start = |settings: &str| {
        let settings = settings.replace("BACKEND", &format!("http://127.0.0.1:{backend}"));
        std::fs::write(folder.join("pyproject.toml"), format!("[tool.spidder]\n{settings}\n")).unwrap();
        start_in(&folder, &file, &[])
    };
    let ask = |server: &Server, method: &str, target: &str, from: &str| {
        request(server, &format!("{method} {target} HTTP/1.1\r\nHost: localhost\r\n{from}Content-Length: 2\r\n\r\n{{}}"))
    };
    const CODE: &str = "Sec-Fetch-Dest: empty\r\n";
    let both = "Name yours: api = \\\"http://127.0.0.1:8000\\\", and api-path = \\\"/backend\\\"";
    for (settings, target, expected) in [
        ("", "/api/todos?x=1", "nothing at /api/todos, and it has no backend to ask. Name yours: api = \\\"http://127.0.0.1:8000\\\" (pyproject.toml"),
        ("", "/products", both),
        ("", "/apiary", both),
        ("api-path = \"/shop\"", "/shop/a", "api-path has no backend to go with. Name yours: api = "),
        ("api = \"BACKEND\"", "/products/7", "only /api/... goes to the backend. Add api-path = "),
        ("api = \"BACKEND\"\napi-path = \"/shop\"", "/api/todos", "api-path sends only /shop/... to the backend. Run `spidder api` again"),
    ] {
        let server = start(settings);
        for method in ["GET", "POST", "DELETE"] {
            let (status, body) = ask(&server, method, target, CODE);
            assert!(status.contains("404"), "{method} {target}: {status}");
            assert!(body.starts_with("{\"detail\":\"spidder dev has nothing at /") && body.contains(expected), "{method} {target}: {body}");
        }
        // A person who opens the same address sees the app.
        let (status, page) = ask(&server, "GET", target, "Sec-Fetch-Dest: document\r\n");
        assert!(status.contains("200") && page.contains("mount(App,"), "{target}: {status}");
    }

    // A page shows up to 300 characters, and only what is JSON.
    let long = "/shop".repeat(20);
    let server = start(&format!("api = \"BACKEND\"\napi-path = \"{long}\""));
    let (_, body) = ask(&server, "GET", &format!("/\"\\<b>{}", "é".repeat(400)), CODE);
    assert!(body.len() < 330 && body.contains("/\\\"\\\\<b>é") && body.contains("é..., and"), "{} {body}", body.len());
}

#[test]
fn the_page_loads_nothing_from_the_network() {
    let file = temp_file("offline", "@component\ndef App():\n    return p(\"x\", className=\"bg-blue-600\")\n");
    let server = start(&file, &[]);
    let (_, page) = get(&server, "/");
    // Every script the page loads comes from the dev server itself.
    assert!(!page.contains("https://") && !page.contains("http://"), "{page}");
    // It starts light or dark as the built page does, before it is drawn,
    // and `dark:` classes follow that, not the device by itself.
    let (theme, title) = (page.find("spidder-theme").unwrap_or(usize::MAX), page.find("<title>").unwrap_or(0));
    assert!(theme < title, "the theme script comes first: {page}");
    assert!(page.contains("@custom-variant dark (&:where([data-theme=dark], [data-theme=dark] *));"), "{page}");
    let (status, tailwind) = get(&server, "/__spidder/tailwind.js");
    assert!(status.contains("200"), "{status}");
    assert!(tailwind.starts_with("\"use strict\";") && tailwind.len() > 200_000, "Tailwind's in-browser compiler");
    // And the source map of the app, beside it.
    let (status, map) = get(&server, "/app.js.map");
    assert!(status.contains("200") && map.contains("\"sources\":[\"app.py\"]"), "{status}\n{map}");
}

#[test]
fn only_requests_for_localhost_are_answered() {
    // DNS rebinding: another website's name pointed at 127.0.0.1. The
    // browser still sends that name, and nothing is answered for it: not
    // the page, the app's code, its files, or the API behind --api.
    let backend = fake_backend();
    let file = temp_file("rebinding", APP);
    let server = start(&file, &["--api", &format!("http://127.0.0.1:{backend}")]);
    for path in ["/", "/rebinding.js", "/runtime.js", "/__spidder/places.json", "/__spidder/inspect.js", "/api/todos"] {
        let (status, body) = request(&server, &format!("GET {path} HTTP/1.1\r\nHost: evil.example:8000\r\n\r\n"));
        assert!(status.contains("403"), "{path}: {status}");
        assert!(body.contains("spidder dev --allow-host evil.example"), "{body}");
    }
    // The names of this machine are answered, as are requests with no name.
    for host in ["localhost:8000", "127.0.0.1:8000", "[::1]:8000", "app.localhost:8000"] {
        let (status, _) = request(&server, &format!("GET / HTTP/1.1\r\nHost: {host}\r\n\r\n"));
        assert!(status.contains("200"), "{host}: {status}");
    }
    let (status, _) = request(&server, "GET / HTTP/1.0\r\n\r\n");
    assert!(status.contains("200"), "{status}");

    // A forwarded address, once allowed.
    let allowed = start(&file, &["--allow-host", "abc-8000.app.github.dev"]);
    let (status, _) = request(&allowed, "GET / HTTP/1.1\r\nHost: abc-8000.app.github.dev\r\n\r\n");
    assert!(status.contains("200"), "{status}");
}
