use crate::images::{self, ImageMode};
use pulldown_cmark::{html, CowStr, Event, Options, Parser, Tag};
use std::path::Path;

const CSS: &str = "body{max-width:48rem;margin:2rem auto;padding:0 1rem;\
font:16px/1.6 system-ui,sans-serif}img{max-width:100%;height:auto}\
pre{overflow-x:auto;background:#f4f4f4;padding:1rem;border-radius:6px}\
table{border-collapse:collapse}td,th{border:1px solid #ccc;padding:.3rem .6rem}";

/// Markdown -> HTML fragment, rewriting image URLs on the way through.
pub fn to_fragment(md: &str, base: &Path, mode: ImageMode) -> String {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS;

    // The parser is an iterator of events; we map over it lazily and only
    // touch image-start events. Everything else passes through unchanged.
    let events = Parser::new_ext(md, opts).map(|ev| match ev {
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            let url = images::resolve(&dest_url, base, mode);
            Event::Start(Tag::Image {
                link_type,
                dest_url: CowStr::from(url),
                title,
                id,
            })
        }
        other => other,
    });

    let mut out = String::new();
    html::push_html(&mut out, events);
    out
}

/// Full standalone HTML document.
pub fn to_document(md: &str, title: &str, base: &Path, mode: ImageMode) -> String {
    let body = to_fragment(md, base, mode);
    format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
<title>{}</title><style>{CSS}</style></head>\n<body>\n{body}</body></html>\n",
        escape(title)
    )
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remote_images_untouched() {
        let h = to_fragment("![a](https://x.io/a.png)", Path::new("."), ImageMode::Embed);
        assert!(h.contains("src=\"https://x.io/a.png\""));
    }

    #[test]
    fn local_image_embedded() {
        let dir = std::env::temp_dir().join("mdtool_test");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("p.png"), [0x89, b'P', b'N', b'G']).unwrap();
        let h = to_fragment("![p](p.png)", &dir, ImageMode::Embed);
        assert!(h.contains("src=\"data:image/png;base64,"));
    }
}
