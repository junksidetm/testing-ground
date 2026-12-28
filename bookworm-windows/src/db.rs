// Copyright 2026 Abhijeet Yadav (mrdarksidetm)
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{params, Connection, Result as SqlResult};

const SUPPORTED_EXTENSIONS: &[&str] = &["epub", "pdf", "mobi", "prc", "fb2", "cbz"];

#[derive(Debug, Clone)]
pub struct BookRecord {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub author: String,
    pub format: String,
    pub progress_percent: i64,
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
            "CREATE TABLE IF NOT EXISTS books (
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

    pub fn add_book_from_path(&self, path: &Path) -> Result<bool, String> {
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

        let path_str = path.to_string_lossy().to_string();
        let title = path
            .file_stem()
            .and_then(|s| s.to_str())
            .map(clean_title)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Untitled Book".to_string());

        let inserted = self
            .conn
            .execute(
                "INSERT OR IGNORE INTO books (path, title, author, format)
                 VALUES (?1, ?2, 'Unknown Author', ?3)",
                params![path_str, title, ext],
            )
            .map_err(|e| e.to_string())?;

        Ok(inserted > 0)
    }

    pub fn list_books(&self) -> SqlResult<Vec<BookRecord>> {
        self.search_books("")
    }

    pub fn search_books(&self, query: &str) -> SqlResult<Vec<BookRecord>> {
        let trimmed = query.trim();
        let pattern = format!("%{trimmed}%");
        let mut stmt = self.conn.prepare(
            "SELECT id, path, title, author, format, progress_percent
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
            })
        })?;

        rows.collect()
    }

    pub fn remove_book(&self, id: i64) -> SqlResult<()> {
        self.conn
            .execute("DELETE FROM books WHERE id = ?1", params![id])?;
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
    fn add_search_and_remove_book() {
        let db = LibraryDb::open_in_memory().expect("in-memory db");
        let tmp = std::env::temp_dir().join("bookworm_unit_test_sample.epub");
        let mut f = fs::File::create(&tmp).expect("create temp epub");
        f.write_all(b"stub").expect("write stub");

        assert!(db.add_book_from_path(&tmp).expect("first insert"));
        assert!(!db.add_book_from_path(&tmp).expect("duplicate ignored"));

        let results = db.search_books("sample").expect("search");
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].format, "epub");

        db.remove_book(results[0].id).expect("remove");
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
