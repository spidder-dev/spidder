//! `spidder build`: a folder ready to upload to any static host.
//!
//! ```text
//! dist/
//! ├── index.html     the page, mounting the app
//! ├── app.js         the release bundle: app, imports and runtime, minified
//! ├── styles.css     Tailwind's CSS for exactly the classes the app uses
//! ├── _pages/        with --split, each page's own file: _pages/About.js
//! ├── about/         each page's HTML, made in a browser: about/index.html
//! ├── app.js.gz      with --precompress, a gzipped copy of each text file
//! └── ...            everything in public/, copied as it is
//! ```

use std::path::{Path, PathBuf};

use crate::project::Project;

pub struct Options<'a> {
    pub entry: &'a Path,
    pub out_dir: &'a Path,
    /// Mount this component instead of the entry file's last one.
    pub component: Option<&'a str>,
    /// Skip Tailwind, e.g. for an app with its own CSS.
    pub css: bool,
    /// The folder the app is served from: `/`, or `/myapp/` for
    /// `example.com/myapp/`. Starts and ends with `/`.
    pub base: &'a str,
    /// Where an app with pages is hosted, which decides how the host is told
    /// to show the app at every path.
    pub host: Host,
    /// Write `app.js.map` beside the bundle, so an error in the running app
    /// points at the Python line. Off by default: the map holds the Python
    /// source, which a public site would then publish.
    pub source_map: bool,
    /// Put each page a `Router` shows in a file of its own, loaded the
    /// first time it shows (see `Project::release_split`).
    pub split: bool,
    /// Whether to write each page's HTML, made in a browser, so it shows
    /// before the JavaScript loads (see `prerender`).
    pub prerender: Prerender,
    /// Write a gzipped copy beside each text file (`app.js.gz`), for servers
    /// that send such copies as they are (nginx's `gzip_static`). Off by
    /// default: the hosts `--host` names compress by themselves, and the
    /// copies would only add files to upload.
    pub precompress: bool,
    /// Write `styles.css` and the bundle into each page that stays small
    /// with them (see `inline`). On by default; `--no-inline` or
    /// `inline = false` keeps them apart, as for a strict Content Security
    /// Policy that refuses inline styles.
    pub inline: bool,
}

/// Whether a build writes each page's HTML.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Prerender {
    /// `--no-prerender`, or `prerender = false`.
    Off,
    /// Neither said: pages are made when a browser is found. Without one, or
    /// if making them fails, the build says so in one line and goes on
    /// without them, as before.
    Default,
    /// `--prerender`, or `prerender = true`: a build that cannot make them
    /// fails.
    On,
}

/// Static hosts, by how each is told to serve the app at a path it has no
/// file for. A file in `public/` with the same name replaces the one written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Host {
    /// `404.html`, which GitHub Pages shows for a missing path.
    GitHub,
    /// `_redirects`, with a rule that shows `index.html` for every path.
    Netlify,
    /// `vercel.json`, with the same rule, read when this folder is what is
    /// deployed (`vercel deploy dist`).
    Vercel,
    /// Nothing: Cloudflare Pages shows `index.html` for a missing path by
    /// itself, as long as there is no `404.html`.
    Cloudflare,
    /// `200.html`, which Surge shows for a missing path.
    Surge,
}

impl Host {
    pub fn named(name: &str) -> Result<Host, String> {
        match name.to_ascii_lowercase().as_str() {
            "github" | "github-pages" => Ok(Host::GitHub),
            "netlify" => Ok(Host::Netlify),
            "vercel" => Ok(Host::Vercel),
            "cloudflare" | "cloudflare-pages" => Ok(Host::Cloudflare),
            "surge" => Ok(Host::Surge),
            other => Err(format!(
                "unknown host `{other}`: use github, netlify, vercel, cloudflare or surge"
            )),
        }
    }
}

/// `myapp`, `/myapp` or `/myapp/` as `/myapp/`; `/` stays `/`.
pub fn folder(given: &str) -> Result<String, String> {
    let inner = given.trim().trim_matches('/');
    if inner.split('/').any(|part| part == "." || part == "..")
        || inner.contains(['?', '#', '"', '<', '>', '\\', ' '])
        || inner.contains("//")
    {
        return Err(format!("--base must be a folder of the site, e.g. /myapp/, not `{given}`"));
    }
    Ok(if inner.is_empty() { "/".to_string() } else { format!("/{inner}/") })
}

/// Build, printing warnings as they are found. Returns what was written.
pub fn build(options: &Options) -> Result<Vec<String>, String> {
    let project = Project::load_with(options.entry, super::library())?;
    print_warnings(&project, options.component);

    let entry = project.entry();
    let stem = entry.out.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let component = super::mounted_component(&entry.analysis.ir, options.component, options.entry)?;
    let out = options.out_dir;
    std::fs::create_dir_all(out).map_err(|err| format!("cannot create {}: {err}", out.display()))?;
    // The app compiled, so the last build's files go: a page or file it no
    // longer has must not stay on the site. Only what a build wrote goes.
    let last = remove_last_build(out)?;
    let before = files_under(out);
    let write = |name: &str, contents: &str| {
        let path = out.join(name);
        std::fs::write(&path, contents).map_err(|err| format!("cannot write {}: {err}", path.display()))
    };

    let mut written = Vec::new();
    let main_file = format!("{stem}.js");
    let sized = |name: &str, code: &str| format!("{name} ({} KB, {} KB gzipped)", kb(code.len()), kb(gzipped_size(code)));
    // With --split, the bundle and each page's file, with their maps.
    let split = if options.split {
        if options.source_map {
            project.release_split_with_map(&main_file).map(|((code, map), pages)| {
                let pages = pages.into_iter().map(|(file, code, map)| (file, code, Some(map))).collect::<Vec<_>>();
                (code, Some(map), pages)
            })
        } else {
            project.release_split(&main_file).map(|(code, pages)| {
                (code, None, pages.into_iter().map(|(file, code)| (file, code, None)).collect())
            })
        }
    } else {
        None
    };
    let mut page_files = Vec::new();
    let bundle = match split {
        Some((code, map, pages)) => {
            std::fs::create_dir_all(out.join("_pages")).map_err(|err| format!("cannot create {}/_pages: {err}", out.display()))?;
            for (file, code, map) in pages {
                let name = file.rsplit('/').next().unwrap_or(&file).to_string();
                let code = match map {
                    Some(map) => {
                        write(&format!("{file}.map"), &map)?;
                        format!("{code}//# sourceMappingURL={name}.map\n")
                    }
                    None => code,
                };
                write(&file, &code)?;
                written.push(sized(&file, &code));
                page_files.push(out.join(&file));
            }
            match map {
                Some(map) => {
                    write(&format!("{main_file}.map"), &map)?;
                    format!("{code}//# sourceMappingURL={main_file}.map\n")
                }
                None => code,
            }
        }
        None if options.source_map => {
            let (bundle, map) = project.release_with_map(&main_file);
            write(&format!("{main_file}.map"), &map)?;
            format!("{bundle}//# sourceMappingURL={main_file}.map\n")
        }
        None => project.release(),
    };
    if options.split && page_files.is_empty() {
        written.push("--split: no page a Router shows can have a file of its own, so there is one bundle".to_string());
    }
    write(&main_file, &bundle)?;
    written.insert(0, sized(&main_file, &bundle));
    if options.source_map {
        let maps = if page_files.is_empty() { format!("{stem}.js.map") } else { format!("{stem}.js.map and _pages/*.js.map") };
        written.push(format!("{maps} (holds your Python: keep it off a public site unless you mean to share it)"));
    }

    if options.css {
        let mut bundles = vec![out.join(&main_file)];
        bundles.extend(page_files.iter().cloned());
        super::tailwind::build_css(&bundles, &out.join("styles.css"))?;
        let size = std::fs::metadata(out.join("styles.css")).map(|m| m.len() as usize).unwrap_or(0);
        written.push(format!("styles.css ({} KB)", kb(size)));
    }

    // An app with pages is opened at any of its paths, `/users/42` say, so
    // it loads its files from its folder rather than beside the path. So
    // does an app given a folder. Other apps keep `./`, which works
    // wherever they are put.
    let router = project.has_router();
    let base = options.base;
    let from = if router || base != "/" { base } else { "./" };
    let head = super::head::read(&component)?;
    let app = if project.saves_state() { head.app_tag() } else { String::new() };
    let page = index_html(&stem, &component, &head, &app, options.css, from, base);
    write("index.html", &page)?;
    written.push("index.html".to_string());
    // The host must show the app for a path it has no file for, so that its
    // `Router` can show the page.
    if router {
        match options.host {
            Host::GitHub => {
                write("404.html", &page)?;
                written.push("404.html (the app again, for its other paths, as GitHub Pages wants)".to_string());
            }
            Host::Netlify => {
                write("_redirects", &format!("{base}* {base}index.html 200\n"))?;
                written.push("_redirects (every path shows the app, for Netlify)".to_string());
            }
            Host::Vercel => {
                let rule = format!(
                    "{{\n  \"rewrites\": [{{ \"source\": \"{base}(.*)\", \"destination\": \"{base}index.html\" }}]\n}}\n"
                );
                write("vercel.json", &rule)?;
                written.push("vercel.json (every path shows the app, for Vercel)".to_string());
            }
            Host::Cloudflare => {
                written.push("no 404.html, so Cloudflare Pages shows the app at every path".to_string());
            }
            Host::Surge => {
                write("200.html", &page)?;
                written.push("200.html (the app again, for its other paths, as Surge wants)".to_string());
            }
        }
    }

    // The app's JavaScript files that `@js` functions name, where the bundle
    // imports them from.
    for script in &project.scripts {
        let path = out.join(&script.out);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|err| format!("cannot create {}: {err}", parent.display()))?;
        }
        std::fs::write(&path, &script.contents).map_err(|err| format!("cannot write {}: {err}", path.display()))?;
    }
    if !project.scripts.is_empty() {
        written.push(format!("{} JavaScript file(s) that @js functions name", project.scripts.len()));
    }

    let public = options.entry.parent().unwrap_or(Path::new("")).join("public");
    if public.is_dir() {
        let copied = copy_dir(&public, out)?;
        if copied > 0 {
            written.push(format!("{copied} file(s) from public/"));
        }
    }

    // Last, so the pages load everything they would on the host.
    if options.prerender != Prerender::Off {
        let required = options.prerender == Prerender::On;
        written.extend(super::prerender::prerender(out, base, &project.static_routes(), &page, &head.title, router, required)?);
    }

    // After pre-rendering, which loads the pages with their files beside
    // them. Not with --split, whose bundle loads each page's file by a path
    // beside it, which a page in a folder of its own would not find. For the
    // same reason the bundle stays apart when it names @js scripts or its
    // source map; the stylesheet can still go in.
    if options.inline && !options.split {
        let code = (project.scripts.is_empty() && !options.source_map).then_some(bundle.as_str());
        let css = if options.css {
            Some(std::fs::read_to_string(out.join("styles.css")).map_err(|err| format!("cannot read styles.css: {err}"))?)
        } else {
            None
        };
        let (mut both, mut styles) = (0, 0);
        for file in files_under(out).difference(&before) {
            if file.extension().and_then(|ext| ext.to_str()) != Some("html") {
                continue;
            }
            let path = out.join(file);
            let page = std::fs::read_to_string(&path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;
            if let Some((page, what)) = super::inline::inline_page(&page, css.as_deref(), code, from, &stem, &component) {
                std::fs::write(&path, page).map_err(|err| format!("cannot write {}: {err}", path.display()))?;
                match what {
                    super::inline::Inlined::Both => both += 1,
                    super::inline::Inlined::Styles => styles += 1,
                }
            }
        }
        let pages = |n: usize| if n == 1 { "1 page".to_string() } else { format!("{n} pages") };
        let files = if options.css { format!("styles.css and {main_file}") } else { main_file.clone() };
        if both > 0 {
            written.push(format!(
                "{files} written into {}, which stay under 14 KB gzipped, so a phone gets each in one round trip (--no-inline keeps them apart)",
                pages(both)
            ));
        }
        if styles > 0 {
            written.push(format!(
                "styles.css written into {}, which stay under 14 KB gzipped with it but not with {main_file}",
                pages(styles)
            ));
        }
    }

    if options.precompress {
        let mut copies = 0;
        for file in files_under(out).difference(&before) {
            let path = out.join(file);
            if !super::compress::is_text(&path) {
                continue;
            }
            let bytes = std::fs::read(&path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;
            let packed = super::compress::gzip(&bytes);
            // A copy that saves nothing is not worth a file.
            if bytes.len() < super::compress::SMALLEST || packed.len() >= bytes.len() {
                continue;
            }
            let copy = PathBuf::from(format!("{}.gz", path.display()));
            std::fs::write(&copy, packed).map_err(|err| format!("cannot write {}: {err}", copy.display()))?;
            copies += 1;
        }
        written.push(format!(
            "{copies} .gz cop{} beside the files they compress (--precompress), for servers that send them as they are",
            if copies == 1 { "y" } else { "ies" }
        ));
    }

    let made: Vec<PathBuf> = files_under(out).difference(&before).cloned().collect();
    let gone = last.iter().filter(|file| !made.contains(file)).count();
    if gone > 0 {
        written.push(format!("removed {gone} file(s) the last build wrote that this one does not"));
    }
    let list: String = made.iter().map(|file| format!("{}\n", file.to_string_lossy().replace('\\', "/"))).collect();
    std::fs::write(out.join(MANIFEST), format!("{MANIFEST_HEADER}\n{list}"))
        .map_err(|err| format!("cannot write {}: {err}", out.join(MANIFEST).display()))?;
    Ok(written)
}

/// The files the last `spidder build` wrote, one per line, so the next one
/// removes them and leaves alone anything else in the folder.
pub const MANIFEST: &str = ".spidder-files";
const MANIFEST_HEADER: &str = "# The files `spidder build` wrote here. The next build removes them first.";

/// Remove the files the last build wrote, as `MANIFEST` lists them, and
/// the folders that leaves empty. Returns them, relative to `out`.
fn remove_last_build(out: &Path) -> Result<Vec<PathBuf>, String> {
    let Ok(text) = std::fs::read_to_string(out.join(MANIFEST)) else { return Ok(Vec::new()) };
    let mut removed = Vec::new();
    for line in text.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let file = PathBuf::from(line);
        // Only a plain path inside the folder: a list edited by hand cannot
        // reach outside it.
        if !file.components().all(|part| matches!(part, std::path::Component::Normal(_))) {
            continue;
        }
        let path = out.join(&file);
        if path.symlink_metadata().is_ok_and(|meta| meta.is_file()) {
            std::fs::remove_file(&path).map_err(|err| format!("cannot remove {}: {err}", path.display()))?;
        }
        removed.push(file);
    }
    // Deepest first, so a folder emptied of folders goes too. A folder
    // holding anything else stays.
    let mut folders: Vec<PathBuf> =
        removed.iter().flat_map(|file| file.ancestors().skip(1).filter(|f| !f.as_os_str().is_empty()).map(Path::to_path_buf)).collect();
    folders.sort_by_key(|folder| std::cmp::Reverse(folder.components().count()));
    folders.dedup();
    for folder in folders {
        let _ = std::fs::remove_dir(out.join(folder));
    }
    Ok(removed)
}

/// Every file under `out` but hidden ones, relative to it.
fn files_under(out: &Path) -> std::collections::BTreeSet<PathBuf> {
    fn walk(folder: &Path, out: &Path, found: &mut std::collections::BTreeSet<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(folder) else { return };
        for entry in entries.flatten() {
            // A build writes no hidden file, and `.git` can be large.
            if entry.file_name().to_string_lossy().starts_with('.') {
                continue;
            }
            let path = entry.path();
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => walk(&path, out, found),
                Ok(kind) if kind.is_file() => {
                    if let Ok(file) = path.strip_prefix(out) {
                        found.insert(file.to_path_buf());
                    }
                }
                _ => {}
            }
        }
    }
    let mut found = std::collections::BTreeSet::new();
    walk(out, out, &mut found);
    found
}

/// Print every warning in the project's own files (not the library's), for a
/// page that starts with `component`, or with the entry's last.
pub fn print_warnings(project: &Project, component: Option<&str>) {
    for (module, warning) in project.warnings(component) {
        eprintln!("{}", warning.report(&module.source, &module.path.display().to_string()));
    }
}

/// `from` is where the page loads its files: `./` beside the page, or the
/// app's folder. `base` is that folder, which the runtime reads from the
/// page when it is not the site's root. `head` names the page (see `head`),
/// and `app` is its line for `saved_state()`, empty in an app without one.
fn index_html(stem: &str, component: &str, head: &super::head::Head, app: &str, css: bool, from: &str, base: &str) -> String {
    let stylesheet = if css { format!("\n    <link rel=\"stylesheet\" href=\"{from}styles.css\" />") } else { String::new() };
    let meta = if base == "/" { String::new() } else { format!("\n    <meta name=\"spidder-base\" content=\"{base}\" />") };
    let tags = head.tags();
    // Before the stylesheet, so the page is drawn in its theme at once.
    let theme = head.theme_script();
    format!(
        r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />{theme}{tags}{app}{meta}{stylesheet}
  </head>
  <body>
    <div id="app"></div>
    <script type="module">
      import {{ mount, {component} }} from "{from}{stem}.js";
      mount({component}, document.getElementById("app"));
    </script>
  </body>
</html>
"#
    )
}

/// Copy everything in `from` into `to`, keeping sub-folders and skipping
/// hidden files. Returns the number of files.
fn copy_dir(from: &Path, to: &Path) -> Result<usize, String> {
    let mut copied = 0;
    let entries = std::fs::read_dir(from).map_err(|err| format!("cannot read {}: {err}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|err| err.to_string())?;
        // Hidden files (`.gitkeep`, `.DS_Store`) are not part of the site.
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let target = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|err| err.to_string())?;
        if kind.is_dir() {
            std::fs::create_dir_all(&target).map_err(|err| format!("cannot create {}: {err}", target.display()))?;
            copied += copy_dir(&entry.path(), &target)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), &target)
                .map_err(|err| format!("cannot copy {}: {err}", entry.path().display()))?;
            copied += 1;
        }
    }
    Ok(copied)
}

fn kb(bytes: usize) -> String {
    format!("{:.1}", bytes as f64 / 1024.0)
}

/// The size after gzip: what a server would send.
fn gzipped_size(text: &str) -> usize {
    super::compress::gzip(text.as_bytes()).len()
}
