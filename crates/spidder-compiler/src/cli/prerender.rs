//! `spidder build --prerender`: each page's HTML, made at build time, so a
//! page shows its content before the JavaScript loads, and search engines
//! and link previews read it without running any.
//!
//! The built folder is served from 127.0.0.1, and a browser already on the
//! machine (as `spidder test` finds one) opens a page that loads each path in
//! a frame. Once nothing has changed on a page for a moment, what `#app`
//! holds is sent back and written as `about/index.html` for `/about`.
//!
//! This is not hydration: when the script loads, the app is built again in
//! place of the HTML, in one step, so nothing flickers. A page that differs
//! for each visitor shows them the build's copy until then.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use super::test::{decode, form};
use super::{browser, dev};

/// How long the whole run may take before the pages not yet made are
/// left as they are.
const LIMIT: Duration = Duration::from_secs(60);

/// One page, as the browser built it.
struct Made {
    path: String,
    html: String,
    /// The page's `document.title`: the one `page_title()` gave it, if any.
    title: String,
}

/// Write the HTML of each page at `paths` (`/`, `/about`) into `out`,
/// where the app was just built to be served from `base`. `page` is the
/// built `index.html`, holding an empty `<div id="app"></div>`, and `title`
/// is the one it names itself with (see `head`). `has_pages`:
/// the app has a `Router`, so a host shows its `index.html` for paths with
/// no file of their own. Returns a line for each page written, and one for
/// each that could not be.
pub fn prerender(
    out: &Path,
    base: &str,
    paths: &[String],
    page: &str,
    title: &str,
    has_pages: bool,
) -> Result<Vec<String>, String> {
    let paths: Vec<&String> = paths.iter().filter(|path| file_for(out, path).is_some()).collect();
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let browser = browser::find(None).map_err(|message| format!("--prerender runs the app in a browser: {message}"))?;
    let listener = TcpListener::bind(("127.0.0.1", 0)).map_err(|err| format!("cannot listen on 127.0.0.1: {err}"))?;
    let address = listener.local_addr().map_err(|err| err.to_string())?;

    let (made, received) = mpsc::channel();
    let driver = driver(base, &paths);
    let folder = out.to_path_buf();
    let base_owned = base.to_string();
    // Requests a page's code made for what is not there, such as its
    // backend: the pages are made one at a time, so a page that made one
    // is known when it is sent.
    let missing = Arc::new(AtomicUsize::new(0));
    let missed = Arc::clone(&missing);
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(stream) = stream else { continue };
            let (made, driver, folder, base) = (made.clone(), driver.clone(), folder.clone(), base_owned.clone());
            let missed = Arc::clone(&missed);
            thread::spawn(move || {
                let _ = handle(stream, &folder, &base, &driver, &made, &missed);
            });
        }
    });

    let running = browser::launch(&browser, &format!("http://{address}/__spidder/prerender"))?;
    let started = Instant::now();
    let mut pages: HashMap<String, (String, String, bool)> = HashMap::new();
    let mut seen = 0;
    while pages.len() < paths.len() {
        let left = LIMIT.saturating_sub(started.elapsed());
        match received.recv_timeout(left) {
            Ok(Made { path, html, title }) => {
                let now = missing.load(Ordering::SeqCst);
                pages.insert(path, (html, title, now > seen));
                seen = now;
            }
            Err(_) => break,
        }
    }
    drop(running);

    let mut written = Vec::new();
    for path in paths {
        let Some(file) = file_for(out, path) else { continue };
        match pages.get(path.as_str()) {
            Some((_, _, true)) => written.push(format!(
                "{path} asked for something that is not in the build, such as its backend, so it has no HTML of its own"
            )),
            Some((html, named, false)) if !html.trim().is_empty() => {
                if let Some(parent) = file.parent() {
                    std::fs::create_dir_all(parent).map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
                }
                let full = format!("{}{}", base.trim_end_matches('/'), path);
                let page = retitled(page, title, named);
                std::fs::write(&file, with_html(&page, has_pages.then_some(full.as_str()), html))
                    .map_err(|err| format!("cannot write {}: {err}", file.display()))?;
                let shown = file.strip_prefix(out).unwrap_or(&file).display().to_string().replace('\\', "/");
                written.push(format!("{shown} (the HTML of {path}, made in {})", browser.name));
            }
            Some(_) => written.push(format!("{path} showed nothing when built, so it has no HTML of its own")),
            None => written.push(format!("{path} was not made within {} seconds, so it has no HTML of its own", LIMIT.as_secs())),
        }
    }
    Ok(written)
}

/// Where the HTML of the page at `path` goes: `index.html` for `/`,
/// `about/index.html` for `/about`. None for a path that would leave `out`.
fn file_for(out: &Path, path: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    if parts.iter().any(|part| *part == "." || *part == ".." || part.contains(['\\', ':', '?', '#', '*', '<', '>', '|', '"'])) {
        return None;
    }
    Some(parts.iter().fold(out.to_path_buf(), |file, part| file.join(part)).join("index.html"))
}

/// The built `page` holding `html` in `#app`. With `full`, the path it was
/// made for, a host that shows this file for another path, as an app with
/// pages has it shown for any path with no file of its own, gets it emptied
/// before it is shown. An app without pages is one page, wherever it is.
fn with_html(page: &str, full: Option<&str>, html: &str) -> String {
    let Some(full) = full else {
        return page.replacen(r#"<div id="app"></div>"#, &format!(r#"<div id="app">{html}</div>"#), 1).replacen(
            r#"document.getElementById("app"));"#,
            r#"Object.assign(document.getElementById("app"), { textContent: "" }));"#,
            1,
        );
    };
    let guard = format!(
        r#"<div id="app" data-prerendered="{full}">{html}</div>
    <script>
      // Made for {full}: shown for another path, it is not that page.
      (() => {{
        const app = document.getElementById("app");
        const here = decodeURIComponent(location.pathname).replace(/\/+$/, "") || "/";
        if (here !== app.dataset.prerendered) app.replaceChildren();
      }})();
    </script>"#,
        full = attribute(match full.trim_end_matches('/') {
            "" => "/",
            trimmed => trimmed,
        }),
    );
    page.replacen(r#"<div id="app"></div>"#, &guard, 1).replacen(
        r#"document.getElementById("app"));"#,
        r#"Object.assign(document.getElementById("app"), { textContent: "" }));"#,
        1,
    )
}

/// `page`, named `title` instead of `default`, in its tab and its link
/// previews: the title the app gave the page with `page_title()`, so the
/// HTML says what the tab will. A page that gave none keeps `default`.
fn retitled(page: &str, default: &str, title: &str) -> String {
    // The browser's `document.title` runs spaces together.
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() || title == default.split_whitespace().collect::<Vec<_>>().join(" ") {
        return page.to_string();
    }
    let tag = |title: &str| format!("<title>{}</title>", super::head::text(title));
    let preview = |title: &str| format!(r#"<meta property="og:title" content="{}" />"#, super::head::attribute(title));
    page.replacen(&tag(default), &tag(&title), 1).replacen(&preview(default), &preview(&title), 1)
}

fn attribute(text: &str) -> String {
    text.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

/// The page the browser opens: it loads each path in a frame, waits until
/// nothing on it has changed for a moment, and sends back what `#app` holds.
fn driver(base: &str, paths: &[&String]) -> String {
    let urls: Vec<String> = paths
        .iter()
        .map(|path| format!("[{}, {}]", json(path), json(&format!("{}{}", base.trim_end_matches('/'), path))))
        .collect();
    format!(
        r#"<!doctype html>
<meta charset="utf-8">
<title>spidder build --prerender</title>
<script type="module">
  const pages = [{pages}];
  // Quiet: no change for QUIET ms, or at most LONGEST ms after loading.
  const QUIET = 300, LONGEST = 5000;
  const settled = (doc) => new Promise((resolve) => {{
    let quiet;
    const done = () => {{ observer.disconnect(); clearTimeout(quiet); clearTimeout(longest); resolve(); }};
    const observer = new MutationObserver(() => {{ clearTimeout(quiet); quiet = setTimeout(done, QUIET); }});
    observer.observe(doc, {{ subtree: true, childList: true, characterData: true, attributes: true }});
    quiet = setTimeout(done, QUIET);
    const longest = setTimeout(done, LONGEST);
  }});
  for (const [path, url] of pages) {{
    let html = "", title = "";
    try {{
      const frame = document.createElement("iframe");
      const loaded = new Promise((resolve) => (frame.onload = resolve));
      frame.src = url;
      document.body.append(frame);
      await loaded;
      await settled(frame.contentDocument);
      html = frame.contentDocument.getElementById("app")?.innerHTML ?? "";
      title = frame.contentDocument.title;
      frame.remove();
    }} catch {{
      // Sent as nothing: the page is left without HTML of its own.
    }}
    await fetch("/__spidder/prerendered", {{ method: "POST", body: new URLSearchParams({{ path, html, title }}) }});
  }}
</script>
"#,
        pages = urls.join(", "),
    )
}

fn json(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '<' => out.push_str("\\u003c"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Serve the built folder at `base`, the app's page for any path it has no
/// file for, the driver page, and take each page's HTML.
fn handle(
    mut stream: TcpStream,
    folder: &Path,
    base: &str,
    driver: &str,
    made: &mpsc::Sender<Made>,
    missing: &AtomicUsize,
) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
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
    if dev::header(&headers, "host").is_some_and(|host| !dev::host_allowed(host, &[])) {
        return dev::respond(&mut stream, "403 Forbidden", "text/plain", "spidder build answers localhost only");
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let target = parts.next().unwrap_or("/");
    let path = target.split(['?', '#']).next().unwrap_or("/");
    match (method, path) {
        ("GET", "/__spidder/prerender") => dev::respond(&mut stream, "200 OK", "text/html; charset=utf-8", driver),
        ("POST", "/__spidder/prerendered") => {
            let length: usize = dev::header(&headers, "content-length").and_then(|value| value.parse().ok()).unwrap_or(0);
            let mut body = vec![0u8; length.min(64 << 20)];
            reader.read_exact(&mut body)?;
            let form = form(&String::from_utf8_lossy(&body));
            let field = |name: &str| form.get(name).cloned().unwrap_or_default();
            let _ = made.send(Made { path: field("path"), html: field("html"), title: field("title") });
            dev::respond(&mut stream, "204 No Content", "text/plain", "")
        }
        ("GET", _) => {
            let inside = path.strip_prefix(base.trim_end_matches('/')).unwrap_or(path);
            // In a path, `+` is itself.
            let inside = decode(&inside.replace('+', "%2B"));
            match dev::public_file(folder, &inside) {
                Some((bytes, kind)) => dev::respond_bytes(&mut stream, "200 OK", kind, &bytes),
                // No backend here: a request a page's code makes, for
                // `/api/...` say, fails at once rather than getting HTML.
                None if dev::header(&headers, "sec-fetch-dest") == Some("empty") => {
                    missing.fetch_add(1, Ordering::SeqCst);
                    dev::respond(&mut stream, "404 Not Found", "text/plain", "no backend while prerendering")
                }
                // The app's page, for the `Router` to show the path.
                None => match std::fs::read(folder.join("index.html")) {
                    Ok(page) => dev::respond_bytes(&mut stream, "200 OK", "text/html; charset=utf-8", &page),
                    Err(_) => dev::respond(&mut stream, "404 Not Found", "text/plain", "no index.html"),
                },
            }
        }
        _ => dev::respond(&mut stream, "405 Method Not Allowed", "text/plain", ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_path_has_its_own_file_inside_the_folder() {
        let out = Path::new("dist");
        assert_eq!(file_for(out, "/"), Some(PathBuf::from("dist/index.html")));
        assert_eq!(file_for(out, "/docs/intro"), Some(PathBuf::from("dist/docs/intro/index.html")));
        assert_eq!(file_for(out, "/a/../b"), None);
    }

    #[test]
    fn the_page_holds_the_html_and_empties_it_elsewhere() {
        let page = "<div id=\"app\"></div>\n<script type=\"module\">\n  mount(App, document.getElementById(\"app\"));\n</script>";
        let made = with_html(page, Some("/myapp/about/"), "<h1>About</h1>");
        assert!(made.contains(r#"<div id="app" data-prerendered="/myapp/about"><h1>About</h1></div>"#), "{made}");
        assert!(made.contains("app.replaceChildren()"), "{made}");
        assert!(made.contains(r#"mount(App, Object.assign(document.getElementById("app"), { textContent: "" }));"#), "{made}");
        assert!(with_html(page, Some("/"), "x").contains(r#"data-prerendered="/""#));
        // An app without pages: no guard, as it is one page wherever it is.
        let one = with_html(page, None, "<p>Hi</p>");
        assert!(one.contains(r#"<div id="app"><p>Hi</p></div>"#) && !one.contains("replaceChildren"), "{one}");
    }

    #[test]
    fn form_fields_are_decoded() {
        let form = form("path=%2Fabout&html=%3Ch1%3EHi+there%3C%2Fh1%3E");
        assert_eq!(form["path"], "/about");
        assert_eq!(form["html"], "<h1>Hi there</h1>");
    }
}
