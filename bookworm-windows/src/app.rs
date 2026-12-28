// Copyright 2026 Abhijeet Yadav (mrdarksidetm)

use std::path::{Path, PathBuf};

use eframe::egui;

use crate::db::{BookRecord, BookmarkRecord, LibraryDb};
use crate::epub::{ChapterEntry, EpubBook};
use crate::fb2::Fb2Book;
use crate::text_extract::TextBlock;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderTheme {
    Light,
    Sepia,
    Dark,
}

impl ReaderTheme {
    fn key(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Sepia => "sepia",
            Self::Dark => "dark",
        }
    }

    fn from_key(key: &str) -> Self {
        match key {
            "light" => Self::Light,
            "sepia" => Self::Sepia,
            _ => Self::Dark,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Sepia => "Sepia",
            Self::Dark => "Dark",
        }
    }

    fn apply(self, ctx: &egui::Context) {
        let mut visuals = match self {
            Self::Light => egui::Visuals::light(),
            Self::Sepia => {
                let mut v = egui::Visuals::light();
                v.panel_fill = egui::Color32::from_rgb(244, 236, 216);
                v.window_fill = egui::Color32::from_rgb(244, 236, 216);
                v.extreme_bg_color = egui::Color32::from_rgb(235, 224, 198);
                v.faint_bg_color = egui::Color32::from_rgb(239, 230, 207);
                v
            }
            Self::Dark => egui::Visuals::dark(),
        };
        visuals.window_corner_radius = egui::CornerRadius::same(8);
        ctx.set_visuals(visuals);
    }

    fn text_color(self) -> egui::Color32 {
        match self {
            Self::Light => egui::Color32::from_rgb(28, 28, 30),
            Self::Sepia => egui::Color32::from_rgb(68, 52, 34),
            Self::Dark => egui::Color32::from_rgb(228, 228, 232),
        }
    }
}

enum ActiveSource {
    Epub(EpubBook),
    Fb2,
}

struct ActiveReader {
    book_id: i64,
    title: String,
    author: String,
    chapters: Vec<ChapterEntry>,
    chapter_index: usize,
    blocks: Vec<TextBlock>,
    bookmarks: Vec<BookmarkRecord>,
    source: ActiveSource,
    show_sidebar: bool,
    sidebar_tab: SidebarTab,
    scroll_to_top: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SidebarTab {
    Contents,
    Bookmarks,
}

pub struct BookwormApp {
    db: Option<LibraryDb>,
    books: Vec<BookRecord>,
    search: String,
    theme: ReaderTheme,
    font_size: f32,
    list_view: bool,
    status: String,
    active_reader: Option<ActiveReader>,
}

impl BookwormApp {
    pub fn new(cc: &eframe::CreationContext<'_>, initial_file: Option<PathBuf>) -> Self {
        let (db, books, theme, font_size, status) = match LibraryDb::open_default() {
            Ok(db) => {
                let theme = db
                    .get_pref("theme")
                    .map(|k| ReaderTheme::from_key(&k))
                    .unwrap_or(ReaderTheme::Dark);
                let font_size = db
                    .get_pref("font_size")
                    .and_then(|s| s.parse::<f32>().ok())
                    .map(|s| s.clamp(13.0, 30.0))
                    .unwrap_or(18.0);
                let books = db.list_books().unwrap_or_default();
                let count = books.len();
                (
                    Some(db),
                    books,
                    theme,
                    font_size,
                    format!("Library ready · {count} book(s)"),
                )
            }
            Err(err) => (
                None,
                Vec::new(),
                ReaderTheme::Dark,
                18.0,
                format!("Database error: {err}"),
            ),
        };

        theme.apply(&cc.egui_ctx);

        let mut app = Self {
            db,
            books,
            search: String::new(),
            theme,
            font_size,
            list_view: false,
            status,
            active_reader: None,
        };

        if let Some(path) = initial_file {
            app.import_and_open(path);
        }

        app
    }

    fn reload_books(&mut self) {
        if let Some(db) = &self.db {
            match db.search_books(&self.search) {
                Ok(list) => self.books = list,
                Err(err) => self.status = format!("Search failed: {err}"),
            }
        }
    }

    fn set_theme(&mut self, ctx: &egui::Context, theme: ReaderTheme) {
        self.theme = theme;
        theme.apply(ctx);
        if let Some(db) = &self.db {
            let _ = db.set_pref("theme", theme.key());
        }
    }

    fn set_font_size(&mut self, size: f32) {
        let clamped = size.clamp(13.0, 30.0);
        self.font_size = clamped;
        if let Some(db) = &self.db {
            let _ = db.set_pref("font_size", &format!("{clamped:.0}"));
        }
    }

    fn add_books_dialog(&mut self) {
        let files = rfd::FileDialog::new()
            .set_title("Add eBooks to Library")
            .add_filter(
                "Supported eBooks",
                &["epub", "pdf", "mobi", "prc", "fb2", "cbz"],
            )
            .pick_files();

        if let Some(paths) = files {
            self.import_paths(paths);
        }
    }

    fn import_paths(&mut self, paths: Vec<PathBuf>) {
        let Some(db) = &self.db else {
            self.status = "Library database is unavailable".to_string();
            return;
        };

        let mut added = 0usize;
        let mut errors = Vec::new();
        for path in paths {
            match db.add_book_from_path(&path) {
                Ok(Some(_)) => added += 1,
                Ok(None) => {}
                Err(err) => errors.push(format!("{}: {err}", path.display())),
            }
        }

        self.reload_books();
        if errors.is_empty() {
            self.status = format!("Imported {added} book(s)");
        } else {
            self.status = format!("Imported {added}, {} failed", errors.len());
        }
    }

    fn import_and_open(&mut self, path: PathBuf) {
        let Some(db) = &self.db else {
            return;
        };
        if let Ok(Some(id)) = db.add_book_from_path(&path) {
            self.reload_books();
            if let Some(book) = self.books.iter().find(|b| b.id == id).cloned() {
                self.open_book(&book);
            }
        }
    }

    fn open_book(&mut self, book: &BookRecord) {
        let path = Path::new(&book.path);
        if !path.is_file() {
            self.status = format!("File not found: {}", book.path);
            return;
        }

        let bookmarks = self
            .db
            .as_ref()
            .and_then(|db| db.list_bookmarks(book.id).ok())
            .unwrap_or_default();

        match book.format.as_str() {
            "epub" => match EpubBook::open(path) {
                Ok(mut epub) => {
                    let total = epub.metadata.chapters.len();
                    let start_idx = (book.current_page.max(0) as usize).min(total.saturating_sub(1));
                    let blocks = match epub.read_chapter(start_idx) {
                        Ok(b) => b,
                        Err(err) => {
                            self.status = format!("Chapter load failed: {err}");
                            return;
                        }
                    };
                    let title = epub
                        .metadata
                        .title
                        .clone()
                        .unwrap_or_else(|| book.title.clone());
                    let author = epub
                        .metadata
                        .author
                        .clone()
                        .unwrap_or_else(|| book.author.clone());
                    let chapters = epub.metadata.chapters.clone();
                    if let Some(db) = &self.db {
                        let _ = db.update_progress(book.id, start_idx, total);
                    }
                    self.active_reader = Some(ActiveReader {
                        book_id: book.id,
                        title: title.clone(),
                        author,
                        chapters,
                        chapter_index: start_idx,
                        blocks,
                        bookmarks,
                        source: ActiveSource::Epub(epub),
                        show_sidebar: false,
                        sidebar_tab: SidebarTab::Contents,
                        scroll_to_top: true,
                    });
                    self.status = format!("Reading: {title} ({}/{total})", start_idx + 1);
                }
                Err(err) => self.status = format!("Cannot open EPUB: {err}"),
            },
            "fb2" => match Fb2Book::open(path) {
                Ok(fb2) => {
                    let title = fb2.title.unwrap_or_else(|| book.title.clone());
                    let author = fb2.author.unwrap_or_else(|| book.author.clone());
                    if let Some(db) = &self.db {
                        let _ = db.update_progress(book.id, 0, 1);
                    }
                    self.active_reader = Some(ActiveReader {
                        book_id: book.id,
                        title: title.clone(),
                        author,
                        chapters: vec![ChapterEntry {
                            title: title.clone(),
                            zip_path: String::new(),
                        }],
                        chapter_index: 0,
                        blocks: fb2.blocks,
                        bookmarks,
                        source: ActiveSource::Fb2,
                        show_sidebar: false,
                        sidebar_tab: SidebarTab::Contents,
                        scroll_to_top: true,
                    });
                    self.status = format!("Reading: {title}");
                }
                Err(err) => self.status = format!("Cannot open FB2: {err}"),
            },
            other => {
                self.status = format!(
                    "{} reader is scheduled for the next milestone (EPUB & FB2 ready now).",
                    other.to_uppercase()
                );
            }
        }
    }

    fn close_reader(&mut self) {
        // Dropping active_reader frees all chapter blocks & ZIP handles immediately.
        self.active_reader = None;
        self.reload_books();
        self.status = format!("Library ready · {} book(s)", self.books.len());
    }

    fn go_to_chapter(&mut self, index: usize) {
        let Some(reader) = self.active_reader.as_mut() else {
            return;
        };
        let total = reader.chapters.len();
        if index >= total {
            return;
        }
        if let ActiveSource::Epub(epub) = &mut reader.source {
            match epub.read_chapter(index) {
                Ok(blocks) => {
                    reader.blocks = blocks;
                    reader.chapter_index = index;
                    reader.scroll_to_top = true;
                    let book_id = reader.book_id;
                    let title = reader.title.clone();
                    if let Some(db) = &self.db {
                        let _ = db.update_progress(book_id, index, total);
                    }
                    self.status = format!("Reading: {title} ({}/{total})", index + 1);
                }
                Err(err) => self.status = format!("Failed loading section: {err}"),
            }
        }
    }

    fn toggle_bookmark_current(&mut self) {
        let Some(reader) = self.active_reader.as_mut() else {
            return;
        };
        let label = reader
            .chapters
            .get(reader.chapter_index)
            .map(|c| c.title.clone())
            .unwrap_or_else(|| format!("Section {}", reader.chapter_index + 1));
        if let Some(db) = &self.db {
            if db
                .add_bookmark(reader.book_id, reader.chapter_index, &label)
                .is_ok()
            {
                if let Ok(list) = db.list_bookmarks(reader.book_id) {
                    reader.bookmarks = list;
                }
                self.status = format!("Bookmarked: {label}");
            }
        }
    }

    fn remove_book(&mut self, id: i64) {
        if let Some(db) = &self.db {
            match db.remove_book(id) {
                Ok(()) => {
                    self.status = "Removed book from library".to_string();
                    self.reload_books();
                }
                Err(err) => self.status = format!("Remove failed: {err}"),
            }
        }
    }

    fn render_theme_controls(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        for candidate in [ReaderTheme::Dark, ReaderTheme::Sepia, ReaderTheme::Light] {
            if ui
                .selectable_label(self.theme == candidate, candidate.label())
                .clicked()
            {
                self.set_theme(ctx, candidate);
            }
        }
    }

    fn render_library_top_bar(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.heading("Bookworm");
                ui.separator();

                if ui.button("+ Add Book").clicked() {
                    self.add_books_dialog();
                }

                ui.add_space(8.0);
                let search_resp = ui.add(
                    egui::TextEdit::singleline(&mut self.search)
                        .hint_text("Search title or author...")
                        .desired_width(240.0),
                );
                if search_resp.changed() {
                    self.reload_books();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let next_view = if self.list_view { "Grid" } else { "List" };
                    if ui.button(next_view).clicked() {
                        self.list_view = !self.list_view;
                    }
                    ui.separator();
                    self.render_theme_controls(ctx, ui);
                });
            });
            ui.add_space(4.0);
        });
    }

    fn render_reader_top_bar(&mut self, ctx: &egui::Context) {
        let mut go_back = false;
        let mut toggle_sidebar = false;
        let mut add_bm = false;
        let mut new_font_size = None;

        let (title, chapter_pos, total_chapters) = match &self.active_reader {
            Some(r) => (r.title.clone(), r.chapter_index + 1, r.chapters.len()),
            None => return,
        };

        egui::TopBottomPanel::top("reader_top_bar").show(ctx, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.button("← Library").clicked() {
                    go_back = true;
                }
                if ui.button("Contents").clicked() {
                    toggle_sidebar = true;
                }
                if ui.button("★ Bookmark").clicked() {
                    add_bm = true;
                }
                ui.separator();
                ui.label(egui::RichText::new(title).strong());
                ui.label(
                    egui::RichText::new(format!("({chapter_pos}/{total_chapters})"))
                        .small()
                        .weak(),
                );

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("A+").clicked() {
                        new_font_size = Some(self.font_size + 2.0);
                    }
                    if ui.button("A-").clicked() {
                        new_font_size = Some(self.font_size - 2.0);
                    }
                    ui.separator();
                    self.render_theme_controls(ctx, ui);
                });
            });
            ui.add_space(4.0);
        });

        if let Some(sz) = new_font_size {
            self.set_font_size(sz);
        }
        if add_bm {
            self.toggle_bookmark_current();
        }
        if toggle_sidebar {
            if let Some(r) = self.active_reader.as_mut() {
                r.show_sidebar = !r.show_sidebar;
            }
        }
        if go_back {
            self.close_reader();
        }
    }

    fn render_status_bar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&self.status).small());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("v0.2.0 · Pure Rust · Zero WebView2 · Abhijeet Yadav")
                            .small()
                            .weak(),
                    );
                });
            });
        });
    }

    fn render_reader_view(&mut self, ctx: &egui::Context) {
        // Keyboard navigation (event-driven, zero polling).
        let (prev_key, next_key, esc_key, bm_key) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Escape),
                i.modifiers.ctrl && i.key_pressed(egui::Key::B),
            )
        });

        if esc_key {
            self.close_reader();
            return;
        }
        if bm_key {
            self.toggle_bookmark_current();
        }

        let mut target_chapter: Option<usize> = None;
        let mut delete_bm_id: Option<i64> = None;

        if let Some(r) = &self.active_reader {
            if prev_key && r.chapter_index > 0 {
                target_chapter = Some(r.chapter_index - 1);
            } else if next_key && r.chapter_index + 1 < r.chapters.len() {
                target_chapter = Some(r.chapter_index + 1);
            }
        }

        if let Some(reader) = self.active_reader.as_mut() {
            if reader.show_sidebar {
                egui::SidePanel::left("reader_sidebar")
                    .default_width(250.0)
                    .show(ctx, |ui| {
                        ui.horizontal(|ui| {
                            ui.selectable_value(
                                &mut reader.sidebar_tab,
                                SidebarTab::Contents,
                                "Contents",
                            );
                            ui.selectable_value(
                                &mut reader.sidebar_tab,
                                SidebarTab::Bookmarks,
                                format!("Bookmarks ({})", reader.bookmarks.len()),
                            );
                        });
                        ui.separator();

                        egui::ScrollArea::vertical().show(ui, |ui| match reader.sidebar_tab {
                            SidebarTab::Contents => {
                                for (idx, ch) in reader.chapters.iter().enumerate() {
                                    let active = idx == reader.chapter_index;
                                    if ui.selectable_label(active, &ch.title).clicked() {
                                        target_chapter = Some(idx);
                                    }
                                }
                            }
                            SidebarTab::Bookmarks => {
                                if reader.bookmarks.is_empty() {
                                    ui.weak("No bookmarks yet. Press Ctrl+B to add one.");
                                }
                                for bm in &reader.bookmarks {
                                    ui.horizontal(|ui| {
                                        if ui.button(&bm.label).clicked() {
                                            target_chapter =
                                                Some(bm.chapter_index.max(0) as usize);
                                        }
                                        if ui.small_button("×").clicked() {
                                            delete_bm_id = Some(bm.id);
                                        }
                                    });
                                }
                            }
                        });
                    });
            }

            let cur_idx = reader.chapter_index;
            let total = reader.chapters.len();
            egui::TopBottomPanel::bottom("reader_nav_bar").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(cur_idx > 0, egui::Button::new("← Previous"))
                        .clicked()
                    {
                        target_chapter = Some(cur_idx - 1);
                    }
                    let progress = if total == 0 {
                        0.0
                    } else {
                        ((cur_idx + 1) as f32 / total as f32).clamp(0.0, 1.0)
                    };
                    ui.add(
                        egui::ProgressBar::new(progress)
                            .desired_width(ui.available_width() - 105.0)
                            .text(format!("Section {} of {}", cur_idx + 1, total)),
                    );
                    if ui
                        .add_enabled(cur_idx + 1 < total, egui::Button::new("Next →"))
                        .clicked()
                    {
                        target_chapter = Some(cur_idx + 1);
                    }
                });
            });

            let text_color = self.theme.text_color();
            let font_size = self.font_size;
            let scroll_top = std::mem::take(&mut reader.scroll_to_top);

            egui::CentralPanel::default().show(ctx, |ui| {
                let mut scroll = egui::ScrollArea::vertical().auto_shrink([false, false]);
                if scroll_top {
                    scroll = scroll.vertical_scroll_offset(0.0);
                }
                scroll.show(ui, |ui| {
                    // Comfortable centered book column (~720px max width).
                    let avail = ui.available_width();
                    let col_width = avail.min(720.0);
                    let side_pad = ((avail - col_width) * 0.5).max(16.0);
                    ui.add_space(24.0);
                    ui.horizontal(|ui| {
                        ui.add_space(side_pad);
                        ui.allocate_ui(egui::vec2(col_width, ui.available_height()), |ui| {
                            if reader.chapter_index == 0 {
                                ui.label(
                                    egui::RichText::new(&reader.title)
                                        .size(font_size + 10.0)
                                        .strong()
                                        .color(text_color),
                                );
                                ui.label(
                                    egui::RichText::new(&reader.author)
                                        .size(font_size - 2.0)
                                        .weak(),
                                );
                                ui.add_space(16.0);
                                ui.separator();
                                ui.add_space(16.0);
                            }

                            for block in &reader.blocks {
                                match block {
                                    TextBlock::Heading { level, text } => {
                                        let boost = match level {
                                            1 => 9.0,
                                            2 => 6.0,
                                            3 => 3.5,
                                            _ => 2.0,
                                        };
                                        ui.add_space(12.0);
                                        ui.label(
                                            egui::RichText::new(text)
                                                .size(font_size + boost)
                                                .strong()
                                                .color(text_color),
                                        );
                                        ui.add_space(8.0);
                                    }
                                    TextBlock::Paragraph(text) => {
                                        ui.label(
                                            egui::RichText::new(text)
                                                .size(font_size)
                                                .color(text_color),
                                        );
                                        ui.add_space(10.0);
                                    }
                                    TextBlock::Quote(text) => {
                                        ui.indent("quote", |ui| {
                                            ui.label(
                                                egui::RichText::new(text)
                                                    .size(font_size - 1.0)
                                                    .italics()
                                                    .color(text_color),
                                            );
                                        });
                                        ui.add_space(8.0);
                                    }
                                    TextBlock::ListItem(text) => {
                                        ui.indent("list_item", |ui| {
                                            ui.label(
                                                egui::RichText::new(format!("• {text}"))
                                                    .size(font_size)
                                                    .color(text_color),
                                            );
                                        });
                                        ui.add_space(4.0);
                                    }
                                }
                            }
                            ui.add_space(48.0);
                        });
                    });
                });
            });
        }

        if let Some(bm_id) = delete_bm_id {
            if let (Some(db), Some(reader)) = (&self.db, self.active_reader.as_mut()) {
                let _ = db.delete_bookmark(bm_id);
                if let Ok(list) = db.list_bookmarks(reader.book_id) {
                    reader.bookmarks = list;
                }
            }
        }
        if let Some(idx) = target_chapter {
            self.go_to_chapter(idx);
        }
    }

    fn render_library(&mut self, ui: &mut egui::Ui) {
        if self.books.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(120.0);
                ui.heading("Your library is empty");
                ui.add_space(8.0);
                ui.label("Drop EPUB, FB2, PDF, MOBI, or CBZ files here, or click \"+ Add Book\".");
                ui.add_space(16.0);
                if ui.button("+ Add Your First Book").clicked() {
                    self.add_books_dialog();
                }
            });
            return;
        }

        let mut open_book: Option<BookRecord> = None;
        let mut remove_id: Option<i64> = None;

        egui::ScrollArea::vertical().show(ui, |ui| {
            if self.list_view {
                for book in &self.books {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.strong(&book.title).on_hover_text(&book.path);
                                ui.label(
                                    egui::RichText::new(if book.total_pages > 0 {
                                        format!(
                                            "{} · {} · {}/{} ({}%)",
                                            book.author,
                                            book.format.to_uppercase(),
                                            (book.current_page + 1).min(book.total_pages),
                                            book.total_pages,
                                            book.progress_percent
                                        )
                                    } else {
                                        format!(
                                            "{} · {} · {}%",
                                            book.author,
                                            book.format.to_uppercase(),
                                            book.progress_percent
                                        )
                                    })
                                    .small()
                                    .weak(),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui.small_button("Remove").clicked() {
                                        remove_id = Some(book.id);
                                    }
                                    if ui.small_button("Read").clicked() {
                                        open_book = Some(book.clone());
                                    }
                                },
                            );
                        });
                    });
                }
            } else {
                ui.horizontal_wrapped(|ui| {
                    for book in &self.books {
                        ui.allocate_ui(egui::vec2(200.0, 220.0), |ui| {
                            ui.group(|ui| {
                                ui.set_min_size(egui::vec2(184.0, 204.0));
                                ui.vertical(|ui| {
                                    ui.label(
                                        egui::RichText::new(book.format.to_uppercase())
                                            .small()
                                            .strong(),
                                    );
                                    ui.add_space(8.0);
                                    ui.label(egui::RichText::new(&book.title).strong())
                                        .on_hover_text(&book.path);
                                    ui.label(egui::RichText::new(&book.author).small().weak());
                                    ui.add_space(10.0);
                                    let progress =
                                        (book.progress_percent as f32 / 100.0).clamp(0.0, 1.0);
                                    ui.add(egui::ProgressBar::new(progress).show_percentage());
                                    ui.add_space(8.0);
                                    ui.horizontal(|ui| {
                                        if ui.small_button("Read").clicked() {
                                            open_book = Some(book.clone());
                                        }
                                        if ui.small_button("Remove").clicked() {
                                            remove_id = Some(book.id);
                                        }
                                    });
                                });
                            });
                        });
                    }
                });
            }
        });

        if let Some(book) = open_book {
            self.open_book(&book);
        } else if let Some(id) = remove_id {
            self.remove_book(id);
        }
    }
}

impl eframe::App for BookwormApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        if !dropped.is_empty() {
            self.import_paths(dropped);
        }

        if self.active_reader.is_some() {
            self.render_reader_top_bar(ctx);
            self.render_reader_view(ctx);
        } else {
            self.render_library_top_bar(ctx);
            self.render_status_bar(ctx);
            egui::CentralPanel::default().show(ctx, |ui| {
                self.render_library(ui);
            });
        }
    }
}
