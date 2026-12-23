//! gzip, as a server sends files: the sizes `spidder build` reports, the
//! `.gz` copies `--precompress` writes, and what `spidder preview` serves.

use std::io::Write;
use std::path::Path;

use flate2::Compression;
use flate2::write::GzEncoder;

/// Smaller than this, a file is sent as it is: gzip's own header and the
/// response's would be most of what it saves.
pub const SMALLEST: usize = 256;

/// `bytes` gzipped, as hard as `gzip -9` does.
pub fn gzip(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = GzEncoder::new(Vec::with_capacity(bytes.len() / 3 + 64), Compression::best());
    encoder.write_all(bytes).expect("gzip writes to memory");
    encoder.finish().expect("gzip writes to memory")
}

/// Whether a file is text a server compresses, by its extension. Images,
/// fonts, audio and video are compressed already, and gain nothing.
pub fn is_text(path: &Path) -> bool {
    let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    matches!(
        extension.as_str(),
        "html" | "htm" | "js" | "mjs" | "css" | "json" | "map" | "svg" | "txt" | "xml" | "csv" | "md" | "vtt" | "wasm"
            | "webmanifest"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn gzip_makes_what_gunzip_reads_back() {
        let text = "spidder ".repeat(500);
        let packed = gzip(text.as_bytes());
        assert!(packed.len() < text.len() / 10);
        let mut back = String::new();
        flate2::read::GzDecoder::new(&packed[..]).read_to_string(&mut back).unwrap();
        assert_eq!(back, text);
    }

    #[test]
    fn only_text_is_worth_compressing() {
        assert!(is_text(Path::new("app.js")) && is_text(Path::new("about/index.html")) && is_text(Path::new("x.SVG")));
        assert!(!is_text(Path::new("logo.png")) && !is_text(Path::new("font.woff2")) && !is_text(Path::new("app.js.gz")));
    }
}
