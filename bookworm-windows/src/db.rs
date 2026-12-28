// Copyright 2026 Abhijeet Yadav (mrdarksidetm)

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, Result as SqlResult};

use crate::epub::EpubBook;
use crate::fb2::Fb2Book;

const SUPPORTED_EXTENSIONS: &[&str] = &["epub", "pdf", "mobi", "prc", "fb2", "cbz"];

#[derive(Debug, Clone)]
pub struct BookRecord {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub author: String,
    pub format: String,
    pub progress_percent: i64,
    pub current_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Clone)]
pub struct BookmarkRecord {
    pub id: i64,
    pub chapter_index: i64,
    pub label: String,
}

pub struct LibraryDb {
    conn: Connection,
}

impl LibraryDb {
    pub fn open_default() -> SqlResult<Self> {
        let dir = default_data_dir();
        if let Err(err) = fs::create_dir_all(&dir) {
            return Err(rusqlite::Error::ToSqlConversionFailure(Box::new(err)));
        }
        Self::open(&dir.join("library.sqlite3"))
    }

    pub fn open(path: &Path) -> SqlResult<Self> {
        let conn = Connection::open(path)?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    #[cfg(test)]
    pub fn open_in_memory() -> SqlResult<Self> {
        let conn = Connection::open_in_memory()?;
        let db = Self { conn };
        db.init_schema()?;
        Ok(db)
    }

    fn init_schema(&self) -> SqlResult<()> {
        self.conn.execute_batch(
            "PRAGMA foreign_keys = ON;
            CREATE TABLE IF NOT EXISTS books (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                path TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                author TEXT NOT NULL DEFAULT 'Unknown Author',
                format TEXT NOT NULL,
                progress_percent INTEGER NOT NULL DEFAULT 0,
                current_page INTEGER NOT NULL DEFAULT 0,
                total_pages INTEGER NOT NULL DEFAULT 0,
                added_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
                last_opened_at INTEGER
            );
            CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                book_id INTEGER NOT NULL,
                location TEXT NOT NULL,
                label TEXT NOT NULL DEFAULT '',
                created_at INTEGER NOT NULL DEFAULT (strftime('%s', 'now')),
                FOREIGN KEY(book_id) REFERENCES books(id) ON DELETE CASCADE
            );
            CREATE TABLE IF NOT EXISTS preferences (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );",
        )
    }

    pub fn add_book_from_path(&self, path: &Path) -> Result<Option<i64>, String> {
        let ext = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase())
            .ok_or_else(|| "Missing file extension".to_string())?;

        if !SUPPORTED_EXTENSIONS.contains(&ext.as_str()) {
            return Err(format!("Unsupported format: .{ext}"));
        }

        if !path.is_file() {
            return Err("Path is not a regular file".to_string());
        }

        let fallback_title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(clean_title)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Untitled Book".to_string());

        let (title, author, total_pages) = match ext.as_str() {
            "epub" => match EpubBook::read_metadata_only(path) {
                Ok(meta) => (
                    meta.title.unwrap_or(fallback_title),
                    meta.author.unwrap_or_else(|| "Unknown Author".to_string()),
                    meta.chapters.len() as i64,
                ),
                Err(_) => (fallback_title, "Unknown Author".to_string(), 0),
            },
            "fb2" => match Fb2Book::open(path) {
                Ok(fb2) => (
                    fb2.title.unwrap_or(fallback_title),
                    fb2.author.unwrap_or_else(|| "Unknown Author".to_string()),
                    1,
                ),
                Err(_) => (fallback_title, "Unknown Author".to_string(), 0),
            },
            _ => (fallback_title, "Unknown Author".to_string(), 0),
        };

        let path_str = path.to_string_lossy().to_string();
        let inserted = self
            .conn
            .execute(
                "INSERT OR IGNORE INTO books (path, title, author, format, total_pages)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![path_str, title, author, ext, total_pages],
            )
            .map_err(|e| e.to_string())?;

        if inserted > 0 {
            return Ok(Some(self.conn.last_insert_rowid()));
        }

        let existing_id: i64 = self
            .conn
            .query_row(
                "SELECT id FROM books WHERE path = ?1",
                params![path_str],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        Ok(Some(existing_id))
    }

    pub fn list_books(&self) -> SqlResult<Vec<BookRecord>> {
        self.search_books("")
    }

    pub fn search_books(&self, query: &str) -> SqlResult<Vec<BookRecord>> {
        let trimmed = query.trim();
        let pattern = format!("%{trimmed}%");
        let mut stmt = self.conn.prepare(
            "SELECT id, path, title, author, format, progress_percent, current_page, total_pages
             FROM books
             WHERE (?1 = '' OR title LIKE ?2 OR author LIKE ?2)
             ORDER BY COALESCE(last_opened_at, added_at) DESC, id DESC",
        )?;

        let rows = stmt.query_map(params![trimmed, pattern], |row| {
            Ok(BookRecord {
                id: row.get(0)?,
                path: row.get(1)?,
                title: row.get(2)?,
                author: row.get(3)?,
                format: row.get(4)?,
                progress_percent: row.get(5)?,
                current_page: row.get(6)?,
                total_pages: row.get(7)?,
            })
        })?;

        rows.collect()
    }

    pub fn update_progress(
        &self,
        book_id: i64,
        current_page: usize,
        total_pages: usize,
    ) -> SqlResult<()> {
        let pct = if total_pages == 0 {
            0
        } else {
            (((current_page + 1).min(total_pages) * 100) / total_pages) as i64
        };
        self.conn.execute(
            "UPDATE books
             SET current_page = ?1,
                 total_pages = ?2,
                 progress_percent = ?3,
                 last_opened_at = strftime('%s', 'now')
             WHERE id = ?4",
            params![current_page as i64, total_pages as i64, pct, book_id],
        )?;
        Ok(())
    }

    pub fn add_bookmark(&self, book_id: i64, chapter_index: usize, label: &str) -> SqlResult<()> {
        let location = chapter_index.to_string();
        self.conn.execute(
            "INSERT INTO bookmarks (book_id, location, label) VALUES (?1, ?2, ?3)",
            params![book_id, location, label],
        )?;
        Ok(())
    }

    pub fn list_bookmarks(&self, book_id: i64) -> SqlResult<Vec<BookmarkRecord>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, location, label FROM bookmarks
             WHERE book_id = ?1
             ORDER BY created_at DESC, id DESC",
        )?;
        let rows = stmt.query_map(params![book_id], |row| {
            let loc: String = row.get(1)?;
            Ok(BookmarkRecord {
                id: row.get(0)?,
                chapter_index: loc.parse::<i64>().unwrap_or(0),
                label: row.get(2)?,
            })
        })?;
        rows.collect()
    }

    pub fn delete_bookmark(&self, bookmark_id: i64) -> SqlResult<()> {
        self.conn
            .execute("DELETE FROM bookmarks WHERE id = ?1", params![bookmark_id])?;
        Ok(())
    }

    pub fn remove_book(&self, id: i64) -> SqlResult<()> {
        self.conn
            .execute("DELETE FROM books WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn get_pref(&self, key: &str) -> Option<String> {
        self.conn
            .query_row(
                "SELECT value FROM preferences WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .ok()
    }

    pub fn set_pref(&self, key: &str, value: &str) -> SqlResult<()> {
        self.conn.execute(
            "INSERT INTO preferences (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }
}

fn default_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return PathBuf::from(appdata).join("Bookworm");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/share/bookworm");
    }
    PathBuf::from(".")
}

fn clean_title(raw: &str) -> String {
    raw.replace(['_', '.'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn clean_title_normalizes_separators() {
        assert_eq!(clean_title("the_hobbit.2024"), "the hobbit 2024");
    }

    #[test]
    fn add_progress_bookmark_and_remove_book() {
        let db = LibraryDb::open_in_memory().expect("in-memory db");
        let tmp = std::env::temp_dir().join("bookworm_unit_test_sample_v2.epub");
        let mut f = fs::File::create(&tmp).expect("create temp epub");
        f.write_all(b"stub").expect("write stub");

        let id = db
            .add_book_from_path(&tmp)
            .expect("insert")
            .expect("id present");
        let same_id = db
            .add_book_from_path(&tmp)
            .expect("duplicate lookup")
            .expect("existing id");
        assert_eq!(id, same_id);

        db.update_progress(id, 2, 10).expect("update progress");
        let results = db.search_books("sample").expect("search");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].progress_percent, 30);
        assert_eq!(results[0].current_page, 2);
        assert_eq!(results[0].total_pages, 10);

        db.add_bookmark(id, 2, "Chapter 3").expect("bookmark");
        let bms = db.list_bookmarks(id).expect("list bookmarks");
        assert_eq!(bms.len(), 1);
        assert_eq!(bms[0].chapter_index, 2);

        db.delete_bookmark(bms[0].id).expect("delete bookmark");
        assert!(db.list_bookmarks(id).expect("empty bookmarks").is_empty());

        db.set_pref("theme", "sepia").expect("set pref");
        assert_eq!(db.get_pref("theme").as_deref(), Some("sepia"));

        db.remove_book(id).expect("remove");
        assert!(db.list_books().expect("list after remove").is_empty());

        let _ = fs::remove_file(&tmp);
    }

    #[test]
    fn rejects_unsupported_extension() {
        let db = LibraryDb::open_in_memory().expect("in-memory db");
        let err = db
            .add_book_from_path(Path::new("notes.exe"))
            .expect_err("must reject exe");
        assert!(err.contains("Unsupported format"));
    }
}
