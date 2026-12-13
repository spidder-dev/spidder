//! File uploads: a file input's `on_change` gives the files picked,
//! `preview(file)` shows one in an `img`, and `post` sends a dict holding
//! files as multipart form data, with an optional fifth name for progress.
//! What they do in a browser is checked by tests/browser/uploads.html.

use std::path::PathBuf;

use spidder_compiler::compile;
use spidder_compiler::project::Project;

fn compiles(source: &str) -> String {
    compile(source).unwrap_or_else(|err| panic!("{}", err.report(source, "app.py")))
}

fn error(source: &str) -> String {
    let err = compile(source).expect_err("should reject");
    err.report(source, "app.py")
}

/// The release bundle of one file.
fn release(name: &str, source: &str) -> String {
    let dir: PathBuf = std::env::temp_dir().join(format!("spidder-uploads-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("app.py"), source).unwrap();
    Project::load(&dir.join("app.py")).expect("loads").release()
}

const UPLOAD: &str = r#"from spidder import component, state, post, preview, div, form, input, img, button

@component
def App():
    files, set_files = state([])
    upload, uploading, error, answer, progress = post("/api/upload")
    picked = files[0] if files else None
    return form(
        on_submit=lambda: upload({"photo": picked}),
        children=[
            input(type="file", accept="image/*", multiple=True, on_change=lambda chosen: set_files(chosen)),
            img(src=preview(picked)) if picked else None,
            button(f"{progress}%", type="submit", disabled=uploading),
        ],
    )
"#;

const PLAIN: &str = r#"from spidder import component, state, post, div, button

@component
def App():
    create, creating, error = post("/api/todos")
    return button("Add", disabled=creating, on_click=lambda: create({"text": "milk"}))
"#;

#[test]
fn a_fifth_name_is_progress_and_sends_by_xml_http_request() {
    let js = compiles(UPLOAD);
    // It starts at 0, like a count.
    assert!(js.contains("const progress = __rt.signal(0);"), "{js}");
    assert!(
        js.contains(r#"__rt.send("POST", () => "/api/upload", uploading, error, answer, null, null, progress, __rt.xhrFetch)"#),
        "{js}"
    );
    // Four names, as before 0.8.0: fetch(), and no transport.
    let plain = compiles(PLAIN);
    assert!(plain.contains(r#"__rt.send("POST", () => "/api/todos", creating, error, null, null, null);"#), "{plain}");
}

#[test]
fn file_inputs_take_accept_and_multiple_and_preview_is_the_runtimes() {
    let js = compiles(UPLOAD);
    // Constants, so written once: `multiple=True` as an empty attribute.
    assert!(js.contains(r#"setAttribute("accept", "image/*")"#), "{js}");
    assert!(js.contains(r#"setAttribute("multiple", "")"#), "{js}");
    assert!(js.contains("__rt.preview(picked.get())"), "{js}");
}

#[test]
fn a_file_input_takes_no_value() {
    let report = error(
        r#"from spidder import component, state, input

@component
def App():
    files, set_files = state([])
    return input(type="file", value=files, on_change=lambda chosen: set_files(chosen))
"#,
    );
    assert!(report.contains("a file input takes no `value=`"), "{report}");
    assert!(report.contains("on_change=lambda files: set_files(files)"), "{report}");
    assert!(report.contains("app.py:6:31"), "{report}");
    // Any other input still takes one.
    compiles(
        r#"from spidder import component, state, input

@component
def App():
    text, set_text = state("")
    return input(type="text", value=text, on_input=lambda t: set_text(t))
"#,
    );
}

#[test]
fn six_names_are_too_many() {
    let report = error(
        r#"from spidder import component, post, button

@component
def App():
    a, b, c, d, e, f = post("/api/x")
    return button("x", on_click=lambda: a())
"#,
    );
    assert!(report.contains("three to five values"), "{report}");
}

#[test]
fn preview_takes_one_argument() {
    let report = error(
        r#"from spidder import component, state, preview, img

@component
def App():
    files, set_files = state([])
    return img(src=preview(files[0], files[1]))
"#,
    );
    assert!(report.contains("preview"), "{report}");
}

#[test]
fn progress_and_preview_ship_only_when_used() {
    let upload = release("upload", UPLOAD);
    assert!(upload.contains("function xhrFetch"), "{upload}");
    assert!(upload.contains("function preview"), "{upload}");
    let plain = release("plain", PLAIN);
    assert!(upload.contains("function fileBody") && upload.contains("function formData"), "{upload}");
    // An app that sends, but has no file input, can't send a file.
    for helper in ["xhrFetch", "XMLHttpRequest", "function preview", "createObjectURL", "function fileBody", "function formData", "function files"] {
        assert!(!plain.contains(helper), "{helper} is not shipped:\n{plain}");
    }
}
