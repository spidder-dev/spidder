//! `spidder build`: a folder ready to upload to any static host.
//!
//! ```text
//! dist/
//! ├── index.html     the page, mounting the app
//! ├── app.js         the release bundle: app, imports and runtime, minified
//! ├── styles.css     Tailwind's CSS for exactly the classes the app uses
//! └── ...            everything in public/, copied as it is
//! ```

use std::path::Path;

use crate::project::Project;

pub struct Options<'a> {
    pub entry: &'a Path,
    pub out_dir: &'a Path,
    /// Mount this component instead of the entry file's last one.
    pub component: Option<&'a str>,
    /// Skip Tailwind, e.g. for an app with its own CSS.
    pub css: bool,
}

/// Build, printing warnings as they are found. Returns what was written.
pub fn build(options: &Options) -> Result<Vec<String>, String> {
    let project = Project::load_with(options.entry, super::library())?;
    print_warnings(&project);

    let entry = project.entry();
    let stem = entry.out.file_stem().unwrap_or_default().to_string_lossy().to_string();
    let component = super::mounted_component(&entry.analysis.ir, options.component, options.entry)?;
    let out = options.out_dir;
    std::fs::create_dir_all(out).map_err(|err| format!("cannot create {}: {err}", out.display()))?;
    let write = |name: &str, contents: &str| {
        let path = out.join(name);
        std::fs::write(&path, contents).map_err(|err| format!("cannot write {}: {err}", path.display()))
    };

    let mut written = Vec::new();
    let bundle = project.release();
    write(&format!("{stem}.js"), &bundle)?;
    written.push(match gzipped_size(&bundle) {
        Some(gzipped) => format!("{stem}.js ({} KB, {} KB gzipped)", kb(bundle.len()), kb(gzipped)),
        None => format!("{stem}.js ({} KB)", kb(bundle.len())),
    });

    if options.css {
        super::tailwind::build_css(&out.join(format!("{stem}.js")), &out.join("styles.css"))?;
        let size = std::fs::metadata(out.join("styles.css")).map(|m| m.len() as usize).unwrap_or(0);
        written.push(format!("styles.css ({} KB)", kb(size)));
    }

    // An app with pages is opened at any of its paths, `/users/42` say, so
    // it loads its files from the site's root rather than beside the path.
    // A host shows `404.html` for a path it has no file for, as GitHub
    // Pages does: there, the same page, which then shows the right one.
    let router = project.has_router();
    let page = index_html(&stem, &component, options.css, if router { "/" } else { "./" });
    write("index.html", &page)?;
    written.push("index.html".to_string());
    if router {
        write("404.html", &page)?;
        written.push("404.html (the app again, for its other paths)".to_string());
    }

    let public = options.entry.parent().unwrap_or(Path::new("")).join("public");
    if public.is_dir() {
        let copied = copy_dir(&public, out)?;
        if copied > 0 {
            written.push(format!("{copied} file(s) from public/"));
        }
    }
    Ok(written)
}

/// Print every warning in the project's own files (not the library's).
pub fn print_warnings(project: &Project) {
    for module in project.modules.iter().filter(|module| !module.library) {
        for warning in crate::lint::warnings(&module.analysis.ir) {
            eprintln!("{}", warning.report(&module.source, &module.path.display().to_string()));
        }
    }
}

/// `base` is where the page loads its files from: `./` beside the page, or
/// `/` from the site's root.
fn index_html(stem: &str, component: &str, css: bool, base: &str) -> String {
    let stylesheet = if css { format!("\n    <link rel=\"stylesheet\" href=\"{base}styles.css\" />") } else { String::new() };
    format!(
        r#"<!doctype html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>{component}</title>{stylesheet}
  </head>
  <body>
    <div id="app"></div>
    <script type="module">
      import {{ mount, {component} }} from "{base}{stem}.js";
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

/// The size after gzip: what a server would send. `None` when the system has
/// no `gzip` to measure with.
fn gzipped_size(text: &str) -> Option<usize> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child =
        Command::new("gzip").arg("-9c").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
    child.stdin.take()?.write_all(text.as_bytes()).ok()?;
    let output = child.wait_with_output().ok()?;
    output.status.success().then_some(output.stdout.len())
}
