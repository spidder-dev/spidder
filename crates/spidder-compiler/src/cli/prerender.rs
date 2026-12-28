//! Each page's HTML, made at build time by `spidder build` and
//! `spidder deploy`, so a page shows its content before the JavaScript
//! loads, and search engines and link previews read it without running any.
//! On whenever a browser is found, unless `--no-prerender` or
//! `prerender = false` turns it off.
//!
//! The built folder is served from 127.0.0.1, and a browser already on the
//! machine (as `spidder test` finds one) opens a page that loads each path in
//! a frame. Once nothing has changed on a page for a moment, what `#app`
//! holds is sent back and written as `about/index.html` for `/about`.
//!
//! This is not hydration: when the script loads, the app is built again in
//! place of the HTML, in one step, so nothing flickers. A page that differs
//! for each visitor shows them the build's copy until then. What a visitor
//! typed into the page's inputs before then is put into the app's inputs,
//! as if typed there (see `KEEP_TYPED`).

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
/// no file of their own. `required`: asked for with `--prerender` or
/// `prerender = true`, so a browser that cannot be found or started fails
/// the build; otherwise the build goes on without the pages' HTML and says
/// so in one line. Returns a line for each page written, and one for each
/// that could not be.
#[allow(clippy::too_many_arguments)]
pub fn prerender(
    out: &Path,
    base: &str,
    paths: &[String],
    page: &str,
    title: &str,
    has_pages: bool,
    required: bool,
) -> Result<Vec<String>, String> {
    let paths: Vec<&String> = paths.iter().filter(|path| file_for(out, path).is_some()).collect();
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    // Not asked for: the build goes on without the pages' HTML, as before
    // pages were made by default, and says why in one line.
    let skipped = |reason: String| -> Result<Vec<String>, String> {
        if required {
            return Err(format!("--prerender runs the app in a browser: {reason}"));
        }
        Ok(vec![format!(
            "pages have no HTML of their own: {reason}. A build makes it when it can run a browser; \
             --no-prerender or prerender = false stops trying"
        )])
    };
    let browser = match browser::find(None) {
        Ok(browser) => browser,
        Err(reason) => return skipped(reason),
    };
    let listener = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(listener) => listener,
        Err(err) => return skipped(format!("cannot listen on 127.0.0.1: {err}")),
    };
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

    let started = Instant::now();
    let mut running = match browser::launch(&browser, &format!("http://{address}/__spidder/prerender")) {
        Ok(running) => running,
        Err(reason) => return skipped(reason),
    };
    let mut pages: HashMap<String, (String, String, bool)> = HashMap::new();
    let mut seen = 0;
    let mut take = |made: Made, pages: &mut HashMap<_, _>| {
        let now = missing.load(Ordering::SeqCst);
        pages.insert(made.path, (made.html, made.title, now > seen));
        seen = now;
    };
    // A browser that quits (one that cannot run here: a library missing, a
    // container without what it needs) is noticed at once, rather than
    // waited for until LIMIT, as `spidder test` does.
    let mut quit = None;
    while pages.len() < paths.len() {
        let left = LIMIT.saturating_sub(started.elapsed());
        if left.is_zero() {
            break;
        }
        match received.recv_timeout(left.min(Duration::from_millis(100))) {
            Ok(made) => take(made, &mut pages),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                if let Some(status) = running.exited() {
                    // What it sent before it quit still counts.
                    while let Ok(made) = received.try_recv() {
                        take(made, &mut pages);
                    }
                    quit = Some(status);
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
    drop(running);
    if let Some(status) = &quit
        && pages.is_empty()
    {
        return skipped(format!("{} quit before making any page ({status})", browser.name));
    }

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
            None => written.push(match &quit {
                Some(status) => format!("{path} was not made, as {} quit ({status}), so it has no HTML of its own", browser.name),
                None => format!("{path} was not made within {} seconds, so it has no HTML of its own", LIMIT.as_secs()),
            }),
        }
    }
    // Making pages opens a browser on each build: say what it cost, and,
    // when it was not asked for, how to stop it.
    let took = format!("making the pages' HTML in {} took {:.1} s", browser.name, started.elapsed().as_secs_f64());
    written.push(if required {
        took
    } else {
        format!("{took} (up to {} s for a slow page; --no-prerender skips it)", LIMIT.as_secs())
    });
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
/// before it is shown, and the project's title back in the tab if the page
/// was named by its `page_title()`. An app without pages is one page,
/// wherever it is.
fn with_html(page: &str, full: Option<&str>, html: &str) -> String {
    let filled = match full {
        None => format!(r#"<div id="app">{html}</div>"#),
        Some(full) => format!(
            r#"<div id="app" data-prerendered="{full}">{html}</div>
    <script>
      // Made for {full}: shown for another path, it is not that page, nor
      // named as it is. The project's title until a page_title() names it.
      (() => {{
        const app = document.getElementById("app");
        const here = decodeURIComponent(location.pathname).replace(/\/+$/, "") || "/";
        if (here === app.dataset.prerendered) return;
        app.replaceChildren();
        const own = document.querySelector('meta[name="spidder-title"]');
        if (own) document.title = own.content;
      }})();
    </script>"#,
            full = attribute(match full.trim_end_matches('/') {
                "" => "/",
                trimmed => trimmed,
            }),
        ),
    };
    take_over(&page.replacen(r#"<div id="app"></div>"#, &filled, 1))
}

/// The page's script, changed to build the app in place of the HTML: what a
/// visitor typed into the HTML's inputs is kept first, `#app` is emptied,
/// the app is mounted, and what was typed is put into the app's inputs.
fn take_over(page: &str) -> String {
    // The mount line first: the line added before it names `#app` too.
    page.replacen(
        r#"document.getElementById("app"));"#,
        "Object.assign(document.getElementById(\"app\"), { textContent: \"\" }));\n      typed();",
        1,
    )
    .replacen("      mount(", "      const typed = keepTyped(document.getElementById(\"app\"));\n      mount(", 1)
    .replacen("    </script>\n  </body>", &format!("{KEEP_TYPED}    </script>\n  </body>"), 1)
}

/// Until the app's code has loaded, a pre-rendered input takes what a
/// visitor types, and the app would replace it with its own, empty one.
/// This keeps what was typed (a value, a tick, a choice: what differs from
/// the HTML, which the driver gave each input's value; of radios, only the
/// one picked), which input had the focus and where its cursor was. Once the app is built, each is put
/// into the app's input that matches it, by `id`, else `name`, else
/// `aria-label`, else `placeholder`, else by its place among the inputs,
/// and an `input` event (and `change`, for ticks and choices) is sent, so
/// the app's `on_input` runs and its state has the text, as if typed there.
/// Inputs that show later, such as a page loaded from its own file with
/// `--split`, are matched as they show, for 5 seconds.
const KEEP_TYPED: &str = r#"
      // What a visitor typed before the app's code arrived, put back in the app.
      function keepTyped(app) {
        const fields = () => [...app.querySelectorAll("input:not([type=file]), textarea, select")];
        const ticked = (field) => field.type === "checkbox" || field.type === "radio";
        const kind = (field) => field.tagName + " " + field.type;
        const keys = (field) => ["id", "name", "aria-label", "placeholder"]
          .map((key) => [key, field.getAttribute(key)]).filter(([, value]) => value);
        // A radio counts once checked: picking one unchecks another, which a
        // browser sends no event, and an app may take any change as a pick.
        const changed = (field) => field.type === "radio" ? field.checked && !field.defaultChecked
          : ticked(field) ? field.checked !== field.defaultChecked
          : field.tagName === "SELECT" ? [...field.options].some((option) => option.selected !== option.defaultSelected)
          : field.value !== field.defaultValue;
        const focused = document.activeElement;
        const saved = fields().flatMap((field, index) => {
          if (!changed(field) && field !== focused) return [];
          let start = null, end = null;
          try { start = field.selectionStart; end = field.selectionEnd; } catch {}
          return [{ keys: keys(field), kind: kind(field), index, value: field.value, checked: field.checked,
                    changed: changed(field), focus: field === focused, start, end }];
        });
        const used = new Set();
        const put = (typed) => {
          const now = fields();
          const fits = (field) => field && !used.has(field) && kind(field) === typed.kind
            && (!ticked(field) || field.value === typed.value);
          const field = typed.keys.map(([key, value]) => now.find((f) => fits(f) && f.getAttribute(key) === value)).find(Boolean)
            ?? (fits(now[typed.index]) ? now[typed.index] : null);
          if (!field) return false;
          used.add(field);
          if (typed.changed) {
            if (ticked(field)) field.checked = typed.checked; else field.value = typed.value;
            field.dispatchEvent(new Event("input", { bubbles: true }));
            if (ticked(field) || field.tagName === "SELECT") field.dispatchEvent(new Event("change", { bubbles: true }));
          }
          if (typed.focus) {
            field.focus();
            try { if (typed.start !== null) field.setSelectionRange(typed.start, typed.end); } catch {}
          }
          return true;
        };
        return () => {
          let left = saved.filter((typed) => !put(typed));
          if (!left.length) return;
          const later = new MutationObserver(() => {
            left = left.filter((typed) => !put(typed));
            if (!left.length) later.disconnect();
          });
          later.observe(app, { childList: true, subtree: true });
          setTimeout(() => later.disconnect(), 5000);
        };
      }
"#;

/// `page`, named `title` instead of `default`, in its tab and its link
/// previews: the title the app gave the page with `page_title()`, so the
/// HTML says what the tab will. A page that gave none keeps `default`.
///
/// A renamed page keeps `default` in `<meta name="spidder-title">`: when the
/// last `page_title()` leaves, the runtime puts that back, not the
/// `document.title` this page starts with.
fn retitled(page: &str, default: &str, title: &str) -> String {
    // The browser's `document.title` runs spaces together.
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    if title.is_empty() || title == default.split_whitespace().collect::<Vec<_>>().join(" ") {
        return page.to_string();
    }
    let tag = |title: &str| format!("<title>{}</title>", super::head::text(title));
    let preview = |title: &str| format!(r#"<meta property="og:title" content="{}" />"#, super::head::attribute(title));
    let own = format!("{}\n    <meta name=\"spidder-title\" content=\"{}\" />", tag(&title), super::head::attribute(default));
    page.replacen(&tag(default), &own, 1).replacen(&preview(default), &preview(&title), 1)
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
      const app = frame.contentDocument.getElementById("app");
      // What an input holds is a property, which its HTML does not show:
      // written as attributes, the saved page shows what the app showed.
      for (const field of app?.querySelectorAll("input, textarea, select") ?? []) {{
        if (field.type === "checkbox" || field.type === "radio") field.toggleAttribute("checked", field.checked);
        else if (field.tagName === "SELECT") for (const option of field.options) option.toggleAttribute("selected", option.selected);
        else if (field.tagName === "TEXTAREA") field.textContent = field.value;
        else if (field.type !== "file" && field.type !== "password") field.setAttribute("value", field.value);
      }}
      html = app?.innerHTML ?? "";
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
        let page = "<div id=\"app\"></div>\n    <script type=\"module\">\n      mount(App, document.getElementById(\"app\"));\n    </script>\n  </body>";
        let made = with_html(page, Some("/myapp/about/"), "<h1>About</h1>");
        assert!(made.contains(r#"<div id="app" data-prerendered="/myapp/about"><h1>About</h1></div>"#), "{made}");
        assert!(made.contains("app.replaceChildren()"), "{made}");
        // There, a page named by its page_title() gives the tab back the project's title.
        assert!(made.contains(r#"document.querySelector('meta[name="spidder-title"]')"#), "{made}");
        assert!(made.contains("if (own) document.title = own.content;"), "{made}");
        assert!(made.contains(r#"mount(App, Object.assign(document.getElementById("app"), { textContent: "" }));"#), "{made}");
        // What was typed is kept before #app is emptied, and put back after.
        let kept = made.find(r#"const typed = keepTyped(document.getElementById("app"));"#).expect("kept");
        let mounted = made.find("mount(App,").expect("mounted");
        let put = made.find("      typed();").expect("put back");
        assert!(kept < mounted && mounted < put, "{made}");
        assert!(made.contains("function keepTyped(app)") && made.ends_with("</script>\n  </body>"), "{made}");
        assert!(with_html(page, Some("/"), "x").contains(r#"data-prerendered="/""#));
        // An app without pages: no guard, as it is one page wherever it is.
        let one = with_html(page, None, "<p>Hi</p>");
        assert!(one.contains(r#"<div id="app"><p>Hi</p></div>"#) && !one.contains("replaceChildren"), "{one}");
        assert!(one.contains("typed();") && one.contains("function keepTyped(app)"), "{one}");
    }

    #[test]
    fn a_renamed_page_keeps_its_own_title_for_the_runtime() {
        let tags = crate::cli::head::Head { title: "Tom & Jerry".into(), description: None, theme: Default::default(), app: "sums".into() }.tags();
        let page = format!("  <head>{tags}\n  </head>");
        let renamed = retitled(&page, "Tom & Jerry", "Reports  ·  sums");
        assert!(
            renamed.contains("\n    <title>Reports · sums</title>\n    <meta name=\"spidder-title\" content=\"Tom &amp; Jerry\" />\n"),
            "{renamed}"
        );
        assert!(renamed.contains(r#"<meta property="og:title" content="Reports · sums" />"#), "{renamed}");
        // No title of its own, or the project's: the page is as it was.
        assert_eq!(retitled(&page, "Tom & Jerry", ""), page);
        assert_eq!(retitled(&page, "Tom & Jerry", " Tom  &  Jerry "), page);
    }

    #[test]
    fn form_fields_are_decoded() {
        let form = form("path=%2Fabout&html=%3Ch1%3EHi+there%3C%2Fh1%3E");
        assert_eq!(form["path"], "/about");
        assert_eq!(form["html"], "<h1>Hi there</h1>");
    }
}
