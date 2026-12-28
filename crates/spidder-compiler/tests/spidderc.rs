//! `spidderc`, the original name of `spidder`: a small program that starts the
//! `spidder` beside it. Whoever runs, reads or stops it must not notice. CI
//! runs this on Windows and macOS too, where that takes different code.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

const SPIDDER: &str = env!("CARGO_BIN_EXE_spidder");
const SPIDDERC: &str = env!("CARGO_BIN_EXE_spidderc");

const APP: &str = "from spidder import component, p\n\n\n@component\ndef App():\n    return p(\"Hello\")\n";

/// A folder for one test, emptied first.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("spidderc-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(program: impl AsRef<std::ffi::OsStr>, dir: &Path, args: &[&str]) -> Output {
    Command::new(program).args(args).current_dir(dir).output().expect("run it")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).to_string()
}

/// The same words, on the same stream, and the same exit code: 0, 1 and 2.
#[test]
fn answers_as_spidder_does() {
    let dir = folder("same");
    std::fs::write(dir.join("app.py"), APP).unwrap();
    std::fs::write(dir.join("wrong.py"), APP.replace("p(\"Hello\")", "p(nothing)")).unwrap();
    let mut codes = Vec::new();
    for args in [&["--version"][..], &["check", "app.py"], &["check", "wrong.py"], &["--no-such-option"], &[]] {
        let (old, new) = (run(SPIDDERC, &dir, args), run(SPIDDER, &dir, args));
        assert_eq!(text(&old.stdout), text(&new.stdout), "{args:?}");
        assert_eq!(text(&old.stderr), text(&new.stderr), "{args:?}");
        assert_eq!(old.status.code(), new.status.code(), "{args:?}");
        codes.push(new.status.code().unwrap());
    }
    assert!(codes.contains(&0) && codes.contains(&1) && codes.contains(&2), "{codes:?}");
}

/// Spaces, `&`, `%`, `^`, an empty one, and other alphabets reach it whole.
#[test]
fn passes_every_argument_as_it_is() {
    let dir = folder("arguments");
    let name = "my app & 100% ^é日本.py";
    std::fs::write(dir.join(name), APP).unwrap();
    let out = run(SPIDDERC, &dir, &[name, "--out-dir", "out put"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert!(dir.join("out put/my app & 100% ^é日本.js").is_file());
    for odd in ["", "say \"hi\"", "ends in \\"] {
        let (old, new) = (run(SPIDDERC, &dir, &[odd]), run(SPIDDER, &dir, &[odd]));
        assert_eq!((text(&old.stderr), old.status.code()), (text(&new.stderr), new.status.code()), "{odd:?}");
    }
}

/// An editor's language server talks over standard input.
#[test]
fn passes_standard_input() {
    let ask = |program: &str| {
        let mut child = Command::new(program)
            .arg("lsp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let body = r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"capabilities":{}}}"#;
        let mut stdin = child.stdin.take().unwrap();
        write!(stdin, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        // The answer first: a server whose input ends may stop before it.
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        let mut head = String::new();
        while !head.ends_with("\r\n\r\n") {
            assert_ne!(stdout.read_line(&mut head).unwrap(), 0, "it ended after {head:?}");
        }
        let length = head.split("Content-Length: ").nth(1).unwrap().split("\r\n").next().unwrap().parse().unwrap();
        let mut answer = vec![0; length];
        stdout.read_exact(&mut answer).unwrap();
        drop(stdin);
        child.wait().unwrap();
        text(&answer)
    };
    let old = ask(SPIDDERC);
    assert!(old.contains("\"capabilities\""), "{old}");
    assert_eq!(old, ask(SPIDDER));
}

/// A script or an editor that stops `spidderc dev` stops the server.
#[test]
fn stopping_it_stops_spidder() {
    let dir = folder("stop");
    std::fs::write(dir.join("app.py"), APP).unwrap();
    let mut child = Command::new(SPIDDERC)
        .args(["dev", "app.py", "--port", "0"])
        .current_dir(&dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let address = loop {
        let line = lines.next().expect("the server printed its address").unwrap();
        if let Some(rest) = line.split("http://").nth(1) {
            break rest.trim_end_matches('/').to_string();
        }
    };
    let mut page = TcpStream::connect(&address).unwrap();
    write!(page, "GET / HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
    let mut answer = String::new();
    page.read_to_string(&mut answer).unwrap();
    assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");

    child.kill().unwrap();
    child.wait().unwrap();
    let started = Instant::now();
    while TcpStream::connect(&address).is_ok() {
        assert!(started.elapsed() < Duration::from_secs(10), "the server is still there");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Without its `spidder`, it says so, and does not run one from the path.
#[test]
fn alone_it_says_what_is_missing() {
    // A second name for the same file, so in the same place as the programs: a
    // copy could still count as being written when it is started.
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("spidderc-alone-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let alone = dir.join(Path::new(SPIDDERC).file_name().unwrap());
    std::fs::hard_link(SPIDDERC, &alone).unwrap();
    let path = Path::new(SPIDDER).parent().unwrap();
    let out = Command::new(&alone).arg("--version").env("PATH", path).output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(text(&out.stdout), "");
    let said = text(&out.stderr);
    assert!(said.contains(&dir.join("spidder").display().to_string()), "{said}");
    assert!(said.contains("pip install --force-reinstall spidder"), "{said}");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// uv and pipx put links to a tool's programs in a folder on the path.
#[test]
#[cfg(unix)]
fn a_link_finds_the_spidder_beside_the_real_one() {
    let dir = folder("link");
    std::os::unix::fs::symlink(SPIDDERC, dir.join("spidderc")).unwrap();
    let out = run(dir.join("spidderc"), &dir, &["--version"]);
    assert!(out.status.success(), "{}", text(&out.stderr));
    assert_eq!(text(&out.stdout), text(&run(SPIDDER, &dir, &["--version"]).stdout));
}
