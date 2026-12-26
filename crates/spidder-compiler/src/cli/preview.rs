//! `spidder preview`: the built folder, served the way a host serves it, so
//! what you try on your machine is what a visitor gets.
//!
//! - **Compressed**: text files go out gzipped to a browser that accepts it,
//!   as GitHub Pages, Netlify, Vercel and Cloudflare send them. A `.gz` copy
//!   next to a file (`spidder build --precompress`) is sent as it is, as
//!   nginx's `gzip_static` does.
//! - **At the app's folder**: an app built with `--base /docs/` is served at
//!   `/docs/`.
//! - **Every path of an app with pages**: a page's own HTML file
//!   (`about/index.html` for `/about`) when the build wrote one, else the
//!   app's page, for its `Router` to show the path.
//!
//! It serves `dist/` as the last build left it: `spidder build` first.
//! `spidder dev` is what serves the source, with live reload.

use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use super::compress;
use super::dev::{header, host_allowed, public_path, respond_file};
use super::test::decode;

pub struct Options {
    /// The built folder.
    pub dir: PathBuf,
    pub port: u16,
    /// The folder of the site the app was built for: `/`, or `/docs/`.
    pub base: String,
    /// More host names to answer, for a forwarded address. Localhost's are
    /// always answered.
    pub allow_hosts: Vec<String>,
}

/// Serve until the process is stopped.
pub fn serve(options: Options) -> Result<(), String> {
    let index = options.dir.join("index.html");
    if !index.is_file() {
        return Err(format!(
            "{} has no index.html to serve: run `spidder build` first{}",
            options.dir.display(),
            if options.dir == Path::new("dist") { "" } else { ", with the same --out-dir" }
        ));
    }
    let listener = TcpListener::bind(("127.0.0.1", options.port))
        .map_err(|err| format!("cannot listen on port {}: {err}", options.port))?;
    let address = listener.local_addr().map_err(|err| err.to_string())?;
    // Printed before serving, so a test or a script can read the port. One
    // that reads only that line and closes its end must not stop the server.
    let mut out = std::io::stdout();
    let _ = writeln!(out, "serving {}/ at http://{address}{}, compressed as a host sends it", options.dir.display(), options.base);
    let _ = writeln!(out, "this is the last build: run `spidder build` again after a change; press Ctrl+C to stop");
    let _ = out.flush();

    let options = Arc::new(options);
    for stream in listener.incoming() {
        let Ok(stream) = stream else { continue };
        let options = Arc::clone(&options);
        thread::spawn(move || {
            // A closed tab mid-response is normal; nothing to report.
            let _ = handle(stream, &options);
        });
    }
    Ok(())
}

fn handle(mut stream: TcpStream, options: &Options) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? <= 2 {
            break;
        }
        headers.push(line.trim_end().to_string());
    }
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("GET");
    let target = parts.next().unwrap_or("/");
    let path = target.split(['?', '#']).next().unwrap_or("/");
    let head = method == "HEAD";

    // As `spidder dev`: only localhost's names, so another website pointed
    // at 127.0.0.1 cannot read the app.
    if let Some(host) = header(&headers, "host")
        && !host_allowed(host, &options.allow_hosts)
    {
        let message = format!(
            "spidder preview answers requests for localhost only, and this one was for `{host}`. \
             For a forwarded address, run: spidder preview --allow-host NAME\n"
        );
        return send(&mut stream, "403 Forbidden", "text/plain; charset=utf-8", message.as_bytes(), false, head);
    }
    if method != "GET" && !head {
        let message = format!("spidder preview {NO_BACKEND}\n");
        return send(&mut stream, "405 Method Not Allowed", "text/plain; charset=utf-8", message.as_bytes(), false, false);
    }

    // The app lives at its folder: `/docs/` for `--base /docs/`.
    let base = options.base.as_str();
    let Some(inside) = path.strip_prefix(base.trim_end_matches('/')).filter(|rest| rest.is_empty() || rest.starts_with('/'))
    else {
        if path == "/" {
            return redirect(&mut stream, base);
        }
        let message = format!("not found: this app was built for {base}, so it is served there\n");
        return send(&mut stream, "404 Not Found", "text/plain; charset=utf-8", message.as_bytes(), false, head);
    };
    if inside.is_empty() {
        return redirect(&mut stream, base);
    }
    // In a path, `+` is itself.
    let inside = decode(&inside.replace('+', "%2B"));

    let found = public_path(&options.dir, &inside)
        // A page's own HTML, as the build wrote it: `about/index.html`.
        .or_else(|| public_path(&options.dir, &format!("{}/index.html", inside.trim_end_matches('/'))));
    let (file, kind, status) = match found {
        Some((file, kind)) => (file, kind, "200 OK"),
        // A page the build has no file for: the app's page, for its
        // `Router` to show, as the host rules a build writes do. A missing
        // file the page asked for is missing.
        None if wants_page(&headers, &inside) => (options.dir.join("index.html"), "text/html; charset=utf-8", "200 OK"),
        None => {
            let code = header(&headers, "sec-fetch-dest") == Some("empty");
            let why = if code { format!(". spidder preview {NO_BACKEND}") } else { String::new() };
            let message = format!("not found: {inside} is not in {}{why}\n", options.dir.display());
            return send(&mut stream, "404 Not Found", "text/plain; charset=utf-8", message.as_bytes(), false, head);
        }
    };
    let body = std::fs::read(&file)?;

    if !accepts_gzip(&headers) || !compress::is_text(&file) || body.len() < compress::SMALLEST {
        // As it is, with a `Range` answered as hosts answer it, so a video
        // can be seeked.
        return respond_file(&mut stream, &headers, kind, &body, head, "Vary: Accept-Encoding\r\n");
    }
    // A `.gz` copy the build wrote, as it is, unless the file is newer.
    let copy = PathBuf::from(format!("{}.gz", file.display()));
    let modified = |path: &Path| std::fs::metadata(path).and_then(|meta| meta.modified()).ok();
    let packed = match (modified(&copy), modified(&file)) {
        (Some(copy_time), Some(file_time)) if copy_time >= file_time => std::fs::read(&copy)?,
        _ => compress::gzip(&body),
    };
    send(&mut stream, status, kind, &packed, true, head)
}

/// What a page that asks its backend for something is told.
const NO_BACKEND: &str = "serves the built files only, with no backend";

/// Whether the request is for a page, which an app with pages shows at any
/// path: what a browser asks for when it opens an address, not a file its
/// page loads.
fn wants_page(headers: &[String], inside: &str) -> bool {
    match header(headers, "sec-fetch-dest") {
        Some(dest) => dest == "document" || dest == "iframe",
        // An older browser, or a tool: by the path, a page has no extension.
        None => !inside.rsplit('/').next().unwrap_or("").contains('.'),
    }
}

/// Whether the browser takes gzip: `Accept-Encoding` names it with a
/// weight above 0, or names `*` and doesn't refuse gzip by name
/// (`gzip;q=0, *` refuses it).
fn accepts_gzip(headers: &[String]) -> bool {
    let Some(value) = header(headers, "accept-encoding") else { return false };
    let codings: Vec<(String, bool)> = value
        .split(',')
        .map(|coding| {
            let mut parts = coding.split(';');
            let name = parts.next().unwrap_or("").trim().to_ascii_lowercase();
            let weight = parts
                .filter_map(|param| param.trim().strip_prefix("q=").and_then(|q| q.trim().parse::<f32>().ok()))
                .next()
                .unwrap_or(1.0);
            (name, weight > 0.0)
        })
        .collect();
    let named = codings.iter().find(|(name, _)| name == "gzip" || name == "x-gzip");
    match named {
        Some((_, taken)) => *taken,
        None => codings.iter().any(|(name, taken)| name == "*" && *taken),
    }
}

fn send(stream: &mut TcpStream, status: &str, kind: &str, body: &[u8], gzipped: bool, head: bool) -> std::io::Result<()> {
    let encoding = if gzipped { "Content-Encoding: gzip\r\n" } else { "" };
    write!(
        stream,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n{encoding}Vary: Accept-Encoding\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len(),
    )?;
    if !head {
        stream.write_all(body)?;
    }
    stream.flush()
}

fn redirect(stream: &mut TcpStream, to: &str) -> std::io::Result<()> {
    write!(stream, "HTTP/1.1 302 Found\r\nLocation: {to}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")?;
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn headers(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| line.to_string()).collect()
    }

    #[test]
    fn gzip_is_sent_only_to_a_browser_that_takes_it() {
        assert!(accepts_gzip(&headers(&["Accept-Encoding: gzip, deflate, br, zstd"])));
        assert!(accepts_gzip(&headers(&["accept-encoding: br;q=1.0, gzip;q=0.8"])));
        assert!(accepts_gzip(&headers(&["Accept-Encoding: *"])));
        assert!(!accepts_gzip(&headers(&["Accept-Encoding: gzip;q=0, br"])));
        // Refused by name, it isn't taken through `*`.
        assert!(!accepts_gzip(&headers(&["Accept-Encoding: gzip;q=0, *"])));
        assert!(!accepts_gzip(&headers(&["Accept-Encoding: br, *;q=0"])));
        assert!(accepts_gzip(&headers(&["Accept-Encoding: br, *;q=0.5"])));
        assert!(!accepts_gzip(&headers(&["Accept-Encoding: identity"])));
        assert!(!accepts_gzip(&headers(&[])));
    }

    #[test]
    fn a_page_is_what_a_browser_opens() {
        assert!(wants_page(&headers(&["Sec-Fetch-Dest: document"]), "/data.json"));
        assert!(!wants_page(&headers(&["Sec-Fetch-Dest: script"]), "/people"));
        assert!(wants_page(&headers(&[]), "/people/ada"));
        assert!(!wants_page(&headers(&[]), "/missing.js"));
    }
}
