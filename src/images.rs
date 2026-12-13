use anyhow::{Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use std::fs;
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImageMode {
    /// Inline the image as a `data:` URI so the output is a single file.
    Embed,
    /// Leave the (local) path alone.
    Link,
}

/// Remote or already-inlined sources are never touched.
fn is_external(src: &str) -> bool {
    ["http://", "https://", "data:", "//"]
        .iter()
        .any(|p| src.starts_with(p))
}

/// Minimal %XX decoding so `my%20image.png` finds `my image.png`.
pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            if let Some(v) = s
                .get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
            {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn embed(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    Ok(format!("data:{};base64,{}", mime, STANDARD.encode(bytes)))
}

/// Turn an image `src` from Markdown into the URL to put in the HTML.
/// Never fails: on error it warns and returns the original `src`.
pub fn resolve(src: &str, base: &Path, mode: ImageMode) -> String {
    if mode == ImageMode::Link || is_external(src) {
        return src.to_string();
    }
    let path = base.join(percent_decode(src));
    match embed(&path) {
        Ok(uri) => uri,
        Err(e) => {
            eprintln!("warning: image '{src}': {e:#}");
            src.to_string()
        }
    }
}
