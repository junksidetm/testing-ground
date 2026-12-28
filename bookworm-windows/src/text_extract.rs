// Clean-room HTML/XHTML to structured book blocks extractor.
// Designed for minimal RAM usage: extracts only active chapter text.

use quick_xml::events::Event;
use quick_xml::reader::Reader;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextBlock {
    Heading { level: u8, text: String },
    Paragraph(String),
    Quote(String),
    ListItem(String),
}

pub fn extract_blocks_from_xhtml(html: &str) -> Vec<TextBlock> {
    let mut reader = Reader::from_str(html);
    reader.config_mut().trim_text(false);
    reader.config_mut().check_end_names = false;

    let mut buf = Vec::new();
    let mut blocks = Vec::new();
    let mut current = String::new();
    let mut skip_depth: usize = 0;
    let mut heading_level: Option<u8> = None;
    let mut in_quote = false;
    let mut in_list_item = false;

    let flush = |blocks: &mut Vec<TextBlock>,
                 current: &mut String,
                 heading_level: Option<u8>,
                 in_quote: bool,
                 in_list_item: bool| {
        let normalized = normalize_whitespace(current);
        current.clear();
        if normalized.is_empty() {
            return;
        }
        if let Some(level) = heading_level {
            blocks.push(TextBlock::Heading {
                level,
                text: normalized,
            });
        } else if in_list_item {
            blocks.push(TextBlock::ListItem(normalized));
        } else if in_quote {
            blocks.push(TextBlock::Quote(normalized));
        } else {
            blocks.push(TextBlock::Paragraph(normalized));
        }
    };

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let tag = local_tag_lower(e.name().as_ref());
                match tag.as_str() {
                    "script" | "style" | "head" | "title" => skip_depth += 1,
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" if skip_depth == 0 => {
                        flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
                        heading_level = tag.as_bytes().get(1).copied().map(|b| b - b'0');
                    }
                    "p" | "div" | "section" | "article" if skip_depth == 0 => {
                        flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
                    }
                    "blockquote" if skip_depth == 0 => {
                        flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
                        in_quote = true;
                    }
                    "li" if skip_depth == 0 => {
                        flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
                        in_list_item = true;
                    }
                    "br" if skip_depth == 0 => {
                        current.push('\n');
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(e)) => {
                let tag = local_tag_lower(e.name().as_ref());
                if skip_depth == 0 && matches!(tag.as_str(), "br" | "hr") {
                    flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
                }
            }
            Ok(Event::End(e)) => {
                let tag = local_tag_lower(e.name().as_ref());
                match tag.as_str() {
                    "script" | "style" | "head" | "title" => {
                        skip_depth = skip_depth.saturating_sub(1);
                    }
                    "h1" | "h2" | "h3" | "h4" | "h5" | "h6" if skip_depth == 0 => {
                        flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
                        heading_level = None;
                    }
                    "p" | "div" | "section" | "article" if skip_depth == 0 => {
                        flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
                    }
                    "blockquote" if skip_depth == 0 => {
                        flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
                        in_quote = false;
                    }
                    "li" if skip_depth == 0 => {
                        flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
                        in_list_item = false;
                    }
                    _ => {}
                }
            }
            Ok(Event::Text(e)) if skip_depth == 0 => {
                if let Ok(raw) = e.unescape() {
                    current.push_str(&decode_common_html_entities(&raw));
                } else {
                    let lossy = String::from_utf8_lossy(e.as_ref());
                    current.push_str(&decode_common_html_entities(&lossy));
                }
            }
            Ok(Event::CData(e)) if skip_depth == 0 => {
                let lossy = String::from_utf8_lossy(e.as_ref());
                current.push_str(&lossy);
            }
            Ok(Event::Eof) => break,
            Err(_) => {
                // Tolerate mildly malformed real-world EPUB HTML instead of aborting the chapter.
                continue;
            }
            _ => {}
        }
        buf.clear();
    }

    flush(&mut blocks, &mut current, heading_level, in_quote, in_list_item);
    blocks
}

pub fn local_tag_lower(raw: &[u8]) -> String {
    let slice = raw
        .rsplit(|b| *b == b':')
        .next()
        .unwrap_or(raw);
    String::from_utf8_lossy(slice).to_ascii_lowercase()
}

fn normalize_whitespace(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = false;
    for ch in input.chars() {
        if ch == '\u{00A0}' || ch.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
            }
            prev_space = true;
        } else {
            out.push(ch);
            prev_space = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

fn decode_common_html_entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    s.replace("&nbsp;", " ")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
        .replace("&hellip;", "…")
        .replace("&ldquo;", "“")
        .replace("&rdquo;", "”")
        .replace("&lsquo;", "‘")
        .replace("&rsquo;", "’")
        .replace("&copy;", "©")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_headings_paragraphs_quotes_and_ignores_style() {
        let html = r#"
            <html><head><title>Skip</title><style>p { color: red; }</style></head>
            <body>
                <h1>Chapter One</h1>
                <p>Hello &amp; welcome &mdash; enjoy reading.</p>
                <blockquote>A quiet thought.</blockquote>
                <ul><li>First item</li><li>Second item</li></ul>
            </body></html>
        "#;
        let blocks = extract_blocks_from_xhtml(html);
        assert_eq!(blocks.len(), 5);
        assert_eq!(
            blocks[0],
            TextBlock::Heading {
                level: 1,
                text: "Chapter One".to_string()
            }
        );
        assert_eq!(
            blocks[1],
            TextBlock::Paragraph("Hello & welcome — enjoy reading.".to_string())
        );
        assert_eq!(blocks[2], TextBlock::Quote("A quiet thought.".to_string()));
        assert_eq!(blocks[3], TextBlock::ListItem("First item".to_string()));
        assert_eq!(blocks[4], TextBlock::ListItem("Second item".to_string()));
    }
}
