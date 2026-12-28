// Lazy EPUB reader: parses container/OPF metadata once and reads only the
// currently open chapter from the ZIP archive to keep RAM usage minimal.

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use quick_xml::events::Event;
use quick_xml::reader::Reader;
use zip::ZipArchive;

use crate::text_extract::{extract_blocks_from_xhtml, local_tag_lower, TextBlock};

#[derive(Debug, Clone)]
pub struct ChapterEntry {
    pub title: String,
    pub zip_path: String,
}

#[derive(Debug, Clone)]
pub struct EpubMetadata {
    pub title: Option<String>,
    pub author: Option<String>,
    pub cover_zip_path: Option<String>,
    pub chapters: Vec<ChapterEntry>,
}

pub struct EpubBook {
    archive: ZipArchive<File>,
    pub metadata: EpubMetadata,
}

impl EpubBook {
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|e| format!("Failed to open EPUB: {e}"))?;
        let mut archive = ZipArchive::new(file).map_err(|e| format!("Invalid EPUB ZIP: {e}"))?;

        let container_xml = read_zip_string(&mut archive, "META-INF/container.xml")?;
        let opf_path = parse_opf_path(&container_xml)
            .ok_or_else(|| "Could not find OPF rootfile in container.xml".to_string())?;
        let opf_xml = read_zip_string(&mut archive, &opf_path)?;
        let opf_dir = parent_zip_dir(&opf_path);

        let metadata = parse_opf(&opf_xml, &opf_dir);
        if metadata.chapters.is_empty() {
            return Err("EPUB contains no readable spine chapters".to_string());
        }

        Ok(Self { archive, metadata })
    }

    pub fn read_metadata_only(path: &Path) -> Result<EpubMetadata, String> {
        Ok(Self::open(path)?.metadata)
    }

    pub fn read_chapter(&mut self, index: usize) -> Result<Vec<TextBlock>, String> {
        let chapter = self
            .metadata
            .chapters
            .get(index)
            .ok_or_else(|| format!("Chapter index {index} out of range"))?
            .clone();

        let html = read_zip_string(&mut self.archive, &chapter.zip_path)?;
        Ok(extract_blocks_from_xhtml(&html))
    }

    #[allow(dead_code)]
    pub fn read_cover_bytes(&mut self) -> Option<Vec<u8>> {
        let cover_path = self.metadata.cover_zip_path.clone()?;
        let mut entry = self.archive.by_name(&cover_path).ok()?;
        // Cap cover size at 4 MB to avoid spikes from malformed files.
        if entry.size() > 4 * 1024 * 1024 {
            return None;
        }
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes).ok()?;
        Some(bytes)
    }
}

fn read_zip_string(archive: &mut ZipArchive<File>, target: &str) -> Result<String, String> {
    let normalized = normalize_zip_path(target);
    if let Ok(mut f) = archive.by_name(&normalized) {
        let mut buf = String::new();
        f.read_to_string(&mut buf)
            .map_err(|e| format!("Failed reading {normalized}: {e}"))?;
        return Ok(buf);
    }

    // Fallback: case-insensitive match for quirky EPUBs.
    let lower = normalized.to_ascii_lowercase();
    let matched_name = (0..archive.len()).find_map(|i| {
        let name = archive.name_for_index(i)?.to_string();
        if normalize_zip_path(&name).to_ascii_lowercase() == lower {
            Some(name)
        } else {
            None
        }
    });

    if let Some(name) = matched_name {
        let mut f = archive
            .by_name(&name)
            .map_err(|e| format!("Failed opening {name}: {e}"))?;
        let mut buf = String::new();
        f.read_to_string(&mut buf)
            .map_err(|e| format!("Failed reading {name}: {e}"))?;
        return Ok(buf);
    }

    Err(format!("Entry not found in EPUB: {normalized}"))
}

fn parse_opf_path(container_xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(container_xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) | Ok(Event::Empty(e))
                if local_tag_lower(e.name().as_ref()) == "rootfile" =>
            {
                for attr in e.attributes().flatten() {
                    if attr.key.as_ref() == b"full-path" {
                        return Some(String::from_utf8_lossy(&attr.value).to_string());
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    None
}

fn parse_opf(opf_xml: &str, opf_dir: &str) -> EpubMetadata {
    let mut reader = Reader::from_str(opf_xml);
    let mut buf = Vec::new();

    let mut title: Option<String> = None;
    let mut author: Option<String> = None;
    let mut cover_id: Option<String> = None;
    let mut in_title = false;
    let mut in_creator = false;
    let mut manifest: HashMap<String, String> = HashMap::new();
    let mut spine_ids: Vec<String> = Vec::new();
    let mut cover_zip_path: Option<String> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => match local_tag_lower(e.name().as_ref()).as_str() {
                "title" => in_title = true,
                "creator" => in_creator = true,
                _ => {}
            },
            Ok(Event::End(e)) => match local_tag_lower(e.name().as_ref()).as_str() {
                "title" => in_title = false,
                "creator" => in_creator = false,
                _ => {}
            },
            Ok(Event::Text(e)) => {
                let text = e
                    .unescape()
                    .map(|c| c.trim().to_string())
                    .unwrap_or_default();
                if !text.is_empty() {
                    if in_title && title.is_none() {
                        title = Some(text);
                    } else if in_creator && author.is_none() {
                        author = Some(text);
                    }
                }
            }
            Ok(Event::Empty(e)) => match local_tag_lower(e.name().as_ref()).as_str() {
                "meta" => {
                    let mut name = String::new();
                    let mut content = String::new();
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"name" => name = String::from_utf8_lossy(&attr.value).to_string(),
                            b"content" => content = String::from_utf8_lossy(&attr.value).to_string(),
                            _ => {}
                        }
                    }
                    if name == "cover" && !content.is_empty() {
                        cover_id = Some(content);
                    }
                }
                "item" => {
                    let mut id = String::new();
                    let mut href = String::new();
                    let mut props = String::new();
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"id" => id = String::from_utf8_lossy(&attr.value).to_string(),
                            b"href" => href = String::from_utf8_lossy(&attr.value).to_string(),
                            b"properties" => props = String::from_utf8_lossy(&attr.value).to_string(),
                            _ => {}
                        }
                    }
                    if !id.is_empty() && !href.is_empty() {
                        let resolved = join_zip_path(opf_dir, &href);
                        if props.split_whitespace().any(|p| p == "cover-image") {
                            cover_zip_path = Some(resolved.clone());
                        }
                        manifest.insert(id, resolved);
                    }
                }
                "itemref" => {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"idref" {
                            spine_ids.push(String::from_utf8_lossy(&attr.value).to_string());
                        }
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    if cover_zip_path.is_none() {
        if let Some(cid) = cover_id {
            cover_zip_path = manifest.get(&cid).cloned();
        }
    }

    let chapters = spine_ids
        .into_iter()
        .enumerate()
        .filter_map(|(i, idref)| {
            let zip_path = manifest.get(&idref)?.clone();
            let fallback_name = PathBuf::from(&zip_path)
                .file_stem()
                .and_then(|s| s.to_str())
                .map(|s| s.replace(['_', '-'], " "))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("Section {}", i + 1));
            Some(ChapterEntry {
                title: fallback_name,
                zip_path,
            })
        })
        .collect();

    EpubMetadata {
        title,
        author,
        cover_zip_path,
        chapters,
    }
}

fn parent_zip_dir(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((dir, _)) => dir.to_string(),
        None => String::new(),
    }
}

fn join_zip_path(dir: &str, href: &str) -> String {
    let clean_href = href.split('#').next().unwrap_or(href);
    let combined = if dir.is_empty() {
        clean_href.to_string()
    } else {
        format!("{dir}/{clean_href}")
    };
    normalize_zip_path(&combined)
}

fn normalize_zip_path(raw: &str) -> String {
    let slashes = raw.replace('\\', "/");
    let mut parts: Vec<&str> = Vec::new();
    for seg in slashes.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            other => parts.push(other),
        }
    }
    parts.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_opf_metadata_and_spine() {
        let opf = r#"
            <package>
              <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
                <dc:title>Sample Novel</dc:title>
                <dc:creator>Ada Lovelace</dc:creator>
                <meta name="cover" content="cov" />
              </metadata>
              <manifest>
                <item id="cov" href="images/cover.jpg" media-type="image/jpeg" />
                <item id="ch1" href="text/ch1.xhtml" media-type="application/xhtml+xml" />
                <item id="ch2" href="text/ch2.xhtml" media-type="application/xhtml+xml" />
              </manifest>
              <spine>
                <itemref idref="ch1" />
                <itemref idref="ch2" />
              </spine>
            </package>
        "#;
        let meta = parse_opf(opf, "OEBPS");
        assert_eq!(meta.title.as_deref(), Some("Sample Novel"));
        assert_eq!(meta.author.as_deref(), Some("Ada Lovelace"));
        assert_eq!(meta.cover_zip_path.as_deref(), Some("OEBPS/images/cover.jpg"));
        assert_eq!(meta.chapters.len(), 2);
        assert_eq!(meta.chapters[0].zip_path, "OEBPS/text/ch1.xhtml");
    }

    #[test]
    fn normalizes_relative_zip_paths() {
        assert_eq!(
            join_zip_path("OEBPS/text", "../images/cover.png#frag"),
            "OEBPS/images/cover.png"
        );
    }
}
