//! `file:` URIs, as editors name files, and paths.

use std::path::{Path, PathBuf};

/// The path a `file:` URI names, or None for any other URI, such as a new
/// file that has no path yet.
pub(super) fn to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let (authority, path) = rest.split_at(rest.find('/')?);
    // A file on another machine, `file://server/share`, is not supported.
    if !(authority.is_empty() || authority.eq_ignore_ascii_case("localhost")) {
        return None;
    }
    let path = decode(path.split(['?', '#']).next()?)?;
    if cfg!(windows) {
        // `/c:/Users/me` is `c:\Users\me`.
        let drive = path.len() >= 3 && path.as_bytes()[2] == b':' && path.as_bytes()[1].is_ascii_alphabetic();
        let path = if drive { &path[1..] } else { &path[..] };
        return Some(PathBuf::from(path.replace('/', "\\")));
    }
    Some(PathBuf::from(path))
}

/// The `file:` URI for an absolute `path`.
pub(super) fn from_path(path: &Path) -> String {
    let mut text = path.to_string_lossy().to_string();
    if cfg!(windows) {
        text = text.replace('\\', "/");
        if !text.starts_with('/') {
            text.insert(0, '/');
        }
    }
    let mut uri = String::from("file://");
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/') {
            uri.push(byte as char);
        } else {
            uri.push_str(&format!("%{byte:02X}"));
        }
    }
    uri
}

fn decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = std::str::from_utf8(bytes.get(index + 1..index + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn paths_and_uris_go_both_ways() {
        for path in ["/home/me/app.py", "/home/me/my app/ü 🕷.py", "/tmp/50%#?.py"] {
            let uri = from_path(Path::new(path));
            assert!(uri.starts_with("file:///"), "{uri}");
            assert!(!uri.contains(['#', '?', ' ']), "{uri}");
            assert_eq!(to_path(&uri), Some(PathBuf::from(path)));
        }
        assert_eq!(from_path(Path::new("/a b/c.py")), "file:///a%20b/c.py");
    }

    #[test]
    fn other_uris_are_not_files() {
        assert_eq!(to_path("untitled:Untitled-1"), None);
        assert_eq!(to_path("file://server/share/app.py"), None);
        assert_eq!(to_path("file://localhost/app.py"), Some(PathBuf::from("/app.py")));
        assert_eq!(to_path("file:///bad%2"), None);
        assert_eq!(to_path("file:///bad%FF"), None);
    }
}
