// Clean-room FictionBook (.fb2) parser producing the same lightweight TextBlock
// representation as the EPUB reader.

use std::fs;
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::reader::Reader;

use crate::text_extract::{local_tag_lower, TextBlock};

#[derive(Debug, Clone)]
pub struct Fb2Book {
    pub title: Option<String>,
    pub author: Option<String>,
    pub blocks: Vec<TextBlock>,
}

impl Fb2Book {
    pub fn open(path: &Path) -> Result<Self, String> {
        let xml = fs::read_to_string(path).map_err(|e| format!("Failed to read FB2: {e}"))?;
        Ok(parse_fb2(&xml))
    }
}

pub fn parse_fb2(xml: &str) -> Fb2Book {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut buf = Vec::new();

    let mut title: Option<String> = None;
    let mut author_parts: Vec<String> = Vec::new();
    let mut blocks = Vec::new();

    let mut in_title_info = false;
    let mut in_book_title = false;
    let mut in_author = false;
    let mut in_body = false;
    let mut in_section_title = false;
    let mut in_paragraph = false;
    let mut in_epigraph = false;
    let mut current = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match local_tag_lower(e.name().as_ref()).as_str() {
                "title-info" => in_title_info = true,
                "book-title" if in_title_info => in_book_title = true,
                "author" if in_title_info => in_author = true,
                "body" => in_body = true,
                "title" if in_body => in_section_title = true,
                "epigraph" if in_body => in_epigraph = true,
                "p" | "v" if in_body => {
                    in_paragraph = true;
                    current.clear();
                }
                _ => {}
            },
            Ok(Event::End(e)) => match local_tag_lower(e.name().as_ref()).as_str() {
                "title-info" => in_title_info = false,
                "book-title" => in_book_title = false,
                "author" => in_author = false,
                "body" => in_body = false,
                "title" => in_section_title = false,
                "epigraph" => in_epigraph = false,
                "p" | "v" if in_body && in_paragraph => {
                    in_paragraph = false;
                    let text = current.trim().to_string();
                    current.clear();
                    if !text.is_empty() {
                        if in_section_title {
                            blocks.push(TextBlock::Heading { level: 2, text });
                        } else if in_epigraph {
                            blocks.push(TextBlock::Quote(text));
                        } else {
                            blocks.push(TextBlock::Paragraph(text));
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::Text(e)) => {
                let text = e
                    .unescape()
                    .map(|c| c.into_owned())
                    .unwrap_or_default();
                if text.is_empty() {
                    continue;
                }
                if in_book_title && title.is_none() {
                    title = Some(text);
                } else if in_author {
                    author_parts.push(text);
                } else if in_paragraph {
                    if !current.is_empty() {
                        current.push(' ');
                    }
                    current.push_str(&text);
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    let author = if author_parts.is_empty() {
        None
    } else {
        Some(author_parts.join(" "))
    };

    Fb2Book {
        title,
        author,
        blocks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fb2_metadata_and_body() {
        let fb2 = r#"
            <FictionBook>
              <description>
                <title-info>
                  <author><first-name>Jane</first-name><last-name>Austen</last-name></author>
                  <book-title>Pride</book-title>
                </title-info>
              </description>
              <body>
                <section>
                  <title><p>Chapter 1</p></title>
                  <epigraph><p>A truth acknowledged.</p></epigraph>
                  <p>It is a truth universally acknowledged.</p>
                </section>
              </body>
            </FictionBook>
        "#;
        let book = parse_fb2(fb2);
        assert_eq!(book.title.as_deref(), Some("Pride"));
        assert_eq!(book.author.as_deref(), Some("Jane Austen"));
        assert_eq!(book.blocks.len(), 3);
    }
}
