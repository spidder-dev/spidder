//! `spidder preview`: the built folder, served as a host serves it, and
//! `spidder build --precompress`, the `.gz` copies it sends as they are.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};

fn spidder(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spidder")).args(args).current_dir(dir).output().expect("run spidder")
}

/// A project for one test: `files` written in a new, empty folder.
fn project(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidder-preview-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for (path, contents) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, contents).unwrap();
    }
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const PAGES: &str = r#"from spidder import component, div, h1, p, a, nav, state, Router


@component
def Home():
    return div(h1("Welcome"), p("A page long enough to be worth compressing. " * 20))


@component
def About():
    return h1("About us")


@component
def Person(id: str):
    return h1(f"Person {id}")


@component
def App():
    return div(nav(a("Home", href="/"), a("About", href="/about")), Router({"/": Home, "/about": About, "/people/<id>": Person}))
"#;

/// Built without a browser's pages or Tailwind: what these tests look at
/// is how the files are served.
fn build(dir: &Path, more: &[&str]) {
    let mut args = vec!["build", "app.py", "--no-css", "--no-prerender"];
    args.extend(more);
    let built = spidder(dir, &args);
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
}

/// `spidder preview` on a port of its own, stopped when dropped.
struct Preview {
    child: Child,
    address: String,
    /// Kept open: what it prints after the address still has somewhere to go.
    _output: BufReader<std::process::ChildStdout>,
}

impl Preview {
    fn start(dir: &Path, args: &[&str]) -> Preview {
        let mut child = Command::new(env!("CARGO_BIN_EXE_spidder"))
            .args(["preview", "--port", "0"])
            .args(args)
            .current_dir(dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("run spidder preview");
        let mut line = String::new();
        let mut output = BufReader::new(child.stdout.take().unwrap());
        output.read_line(&mut line).unwrap();
        let address = line.split("http://").nth(1).and_then(|rest| rest.split('/').next()).unwrap_or_default().to_string();
        assert!(!address.is_empty(), "no address in {line:?}");
        Preview { child, address, _output: output }
    }

    /// The response to `method path`, with `headers`: its status line, its
    /// headers (lowercase names) and its body.
    fn request(&self, method: &str, path: &str, headers: &[&str]) -> (String, Vec<String>, Vec<u8>) {
        let mut stream = TcpStream::connect(&self.address).unwrap();
        let extra: String = headers.iter().map(|header| format!("{header}\r\n")).collect();
        write!(stream, "{method} {path} HTTP/1.1\r\nHost: {}\r\n{extra}Connection: close\r\n\r\n", self.address).unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();
        let split = response.windows(4).position(|window| window == b"\r\n\r\n").expect("a response");
        let head = String::from_utf8_lossy(&response[..split]).to_string();
        let mut lines = head.lines();
        let status = lines.next().unwrap_or_default().to_string();
        let headers = lines.map(|line| line.to_ascii_lowercase()).collect();
        (status, headers, response[split + 4..].to_vec())
    }

    fn get(&self, path: &str, headers: &[&str]) -> (String, Vec<String>, Vec<u8>) {
        self.request("GET", path, headers)
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn gunzip(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(bytes).read_to_end(&mut out).expect("gzip");
    out
}

const GZIP: &str = "Accept-Encoding: gzip, deflate, br";

#[test]
fn text_goes_out_gzipped_to_a_browser_that_takes_it() {
    let dir = project("gzip", &[("app.py", PAGES)]);
    build(&dir, &[]);
    let preview = Preview::start(&dir, &[]);
    let app = std::fs::read(dir.join("dist/app.js")).unwrap();

    let (status, headers, body) = preview.get("/app.js", &[GZIP]);
    assert_eq!(status, "HTTP/1.1 200 OK");
    assert!(headers.contains(&"content-encoding: gzip".to_string()), "{headers:?}");
    assert!(headers.contains(&"vary: accept-encoding".to_string()), "{headers:?}");
    assert!(body.len() < app.len() / 2, "{} of {}", body.len(), app.len());
    assert_eq!(gunzip(&body), app);

    // A browser that doesn't take gzip gets the file as it is.
    let (_, headers, body) = preview.get("/app.js", &[]);
    assert!(!headers.iter().any(|header| header.starts_with("content-encoding")), "{headers:?}");
    assert_eq!(body, app);
    let (_, headers, _) = preview.get("/app.js", &["Accept-Encoding: gzip;q=0, br"]);
    assert!(!headers.iter().any(|header| header.starts_with("content-encoding")), "{headers:?}");

    // HEAD: the same headers, no body.
    let (status, headers, body) = preview.request("HEAD", "/app.js", &[]);
    assert_eq!(status, "HTTP/1.1 200 OK");
    assert!(headers.contains(&format!("content-length: {}", app.len())), "{headers:?}");
    assert!(body.is_empty());
}

#[test]
fn each_path_of_an_app_with_pages_shows_its_page() {
    let dir = project("pages", &[("app.py", PAGES)]);
    build(&dir, &[]);
    let index = std::fs::read(dir.join("dist/index.html")).unwrap();
    let preview = Preview::start(&dir, &[]);

    // A path the build has no file for: the app's page, for its Router.
    for (path, headers) in [("/people/ada", &["Sec-Fetch-Dest: document"][..]), ("/people/ada", &[][..])] {
        let (status, _, body) = preview.get(path, headers);
        assert_eq!(status, "HTTP/1.1 200 OK", "{path}");
        assert_eq!(body, index, "{path}");
    }
    // A file a page asks for that isn't there is missing.
    assert!(preview.get("/missing.js", &[]).0.starts_with("HTTP/1.1 404"));
    assert!(preview.get("/data", &["Sec-Fetch-Dest: script"]).0.starts_with("HTTP/1.1 404"));
    // A page that asks its backend is told there is none.
    let (head, _, body) = preview.get("/api/data", &["Sec-Fetch-Dest: empty"]);
    let said = String::from_utf8_lossy(&body);
    assert!(head.starts_with("HTTP/1.1 404") && said.contains("spidder preview serves the built files only, with no backend"), "{said}");

    // A page's own HTML, as a pre-rendering build writes it, at its path.
    std::fs::create_dir_all(dir.join("dist/about")).unwrap();
    std::fs::write(dir.join("dist/about/index.html"), "<h1>About, made at build time</h1>").unwrap();
    for path in ["/about", "/about/"] {
        assert_eq!(preview.get(path, &[]).2, b"<h1>About, made at build time</h1>", "{path}");
    }
    // Only localhost's names are answered.
    let mut stream = TcpStream::connect(&preview.address).unwrap();
    write!(stream, "GET / HTTP/1.1\r\nHost: evil.example\r\nConnection: close\r\n\r\n").unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    assert!(response.starts_with("HTTP/1.1 403"), "{response}");
}

#[test]
fn an_app_built_for_a_folder_is_served_there() {
    let dir = project("base", &[("app.py", PAGES), ("pyproject.toml", "[tool.spidder]\nbase = \"/docs/\"\n")]);
    build(&dir, &[]);
    // The folder comes from pyproject.toml, as the build's did.
    let preview = Preview::start(&dir, &[]);
    for path in ["/", "/docs"] {
        let (status, headers, _) = preview.get(path, &[]);
        assert!(status.starts_with("HTTP/1.1 302"), "{path}: {status}");
        assert!(headers.contains(&"location: /docs/".to_string()), "{path}: {headers:?}");
    }
    let (status, _, body) = preview.get("/docs/", &[]);
    assert_eq!(status, "HTTP/1.1 200 OK");
    assert_eq!(body, std::fs::read(dir.join("dist/index.html")).unwrap());
    assert!(preview.get("/docs/app.js", &[]).0.ends_with("200 OK"));
    assert!(preview.get("/app.js", &[]).0.starts_with("HTTP/1.1 404"));
}

#[test]
fn precompress_writes_gz_copies_that_preview_sends_as_they_are() {
    let dir = project("copies", &[("app.py", PAGES), ("public/tiny.txt", "hi"), ("public/logo.png", "not text")]);
    build(&dir, &["--precompress"]);
    let app = std::fs::read(dir.join("dist/app.js")).unwrap();
    assert_eq!(gunzip(&std::fs::read(dir.join("dist/app.js.gz")).unwrap()), app);
    // Not for a file too small to gain, nor one that isn't text.
    assert!(!dir.join("dist/tiny.txt.gz").exists());
    assert!(!dir.join("dist/logo.png.gz").exists());

    // The copy is what goes out, as nginx's gzip_static sends it.
    let marked = {
        let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(b"the copy").unwrap();
        encoder.finish().unwrap()
    };
    std::fs::write(dir.join("dist/app.js.gz"), &marked).unwrap();
    let preview = Preview::start(&dir, &[]);
    assert_eq!(gunzip(&preview.get("/app.js", &[GZIP]).2), b"the copy");
    // Unless the file is newer than its copy.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    std::fs::write(dir.join("dist/app.js"), &app).unwrap();
    assert_eq!(gunzip(&preview.get("/app.js", &[GZIP]).2), app);
    drop(preview);

    // A build without it removes the copies the last one wrote.
    build(&dir, &[]);
    assert!(!dir.join("dist/app.js.gz").exists());
    // And `precompress = true` asks for them too.
    std::fs::write(dir.join("pyproject.toml"), "[tool.spidder]\nprecompress = true\n").unwrap();
    build(&dir, &[]);
    assert!(dir.join("dist/app.js.gz").is_file());
}

#[test]
fn a_range_is_answered_so_media_can_be_seeked() {
    let clip: Vec<u8> = (0..1000u32).map(|i| (i % 251) as u8).collect();
    let dir = project("range", &[("app.py", PAGES), ("public/captions.vtt", "WEBVTT\n")]);
    std::fs::write(dir.join("public/clip.mp4"), &clip).unwrap();
    build(&dir, &[]);
    let preview = Preview::start(&dir, &[]);

    // The whole file says ranges can be asked for.
    let (status, headers, body) = preview.get("/clip.mp4", &[GZIP]);
    assert_eq!(status, "HTTP/1.1 200 OK");
    assert!(headers.contains(&"accept-ranges: bytes".to_string()) && headers.contains(&"content-type: video/mp4".to_string()), "{headers:?}");
    assert_eq!(body, clip);
    for (asked, start, end) in [("bytes=0-99", 0, 99), ("bytes=990-", 990, 999), ("bytes=-5", 995, 999), ("bytes=900-5000", 900, 999)] {
        let (status, headers, body) = preview.get("/clip.mp4", &[&format!("Range: {asked}")]);
        assert_eq!(status, "HTTP/1.1 206 Partial Content", "{asked}");
        assert!(headers.contains(&format!("content-range: bytes {start}-{end}/1000")), "{asked}: {headers:?}");
        assert_eq!(body, &clip[start..=end], "{asked}");
    }
    let (status, headers, _) = preview.get("/clip.mp4", &["Range: bytes=1000-"]);
    assert!(status.starts_with("HTTP/1.1 416"), "{status}");
    assert!(headers.contains(&"content-range: bytes */1000".to_string()), "{headers:?}");
    // Captions are text, of their own type.
    let (_, headers, _) = preview.get("/captions.vtt", &[]);
    assert!(headers.contains(&"content-type: text/vtt; charset=utf-8".to_string()), "{headers:?}");
}

#[test]
fn without_a_build_preview_says_to_build_first() {
    let dir = project("unbuilt", &[("app.py", PAGES)]);
    let output = spidder(&dir, &["preview", "--port", "0"]);
    assert!(!output.status.success());
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("dist has no index.html to serve: run `spidder build` first"), "{err}");
}
