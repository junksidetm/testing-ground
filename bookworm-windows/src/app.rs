// Copyright 2026 Abhijeet Yadav (mrdarksidetm)
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0

use std::path::PathBuf;

use eframe::egui;

use crate::db::{BookRecord, LibraryDb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReaderTheme {
    Light,
    Sepia,
    Dark,
}

impl ReaderTheme {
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
}

pub struct BookwormApp {
    db: Option<LibraryDb>,
    books: Vec<BookRecord>,
    search: String,
    theme: ReaderTheme,
    list_view: bool,
    status: String,
}

impl BookwormApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = ReaderTheme::Dark;
        theme.apply(&cc.egui_ctx);

        let (db, books, status) = match LibraryDb::open_default() {
            Ok(db) => {
                let books = db.list_books().unwrap_or_default();
                let count = books.len();
                (
                    Some(db),
                    books,
                    format!("Library ready · {count} book(s)"),
                )
            }
            Err(err) => (None, Vec::new(), format!("Database error: {err}")),
        };

        Self {
            db,
            books,
            search: String::new(),
            theme,
            list_view: false,
            status,
        }
    }

    fn reload_books(&mut self) {
        if let Some(db) = &self.db {
            match db.search_books(&self.search) {
                Ok(list) => self.books = list,
                Err(err) => self.status = format!("Search failed: {err}"),
            }
        }
    }

    fn add_books_dialog(&mut self) {
        let files = rfd::FileDialog::new()
            .set_title("Add eBooks to Library")
            .add_filter("Supported eBooks", &["epub", "pdf", "mobi", "prc", "fb2", "cbz"])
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
                Ok(true) => added += 1,
                Ok(false) => {}
                Err(err) => errors.push(format!("{}: {err}", path.display())),
            }
        }

        self.reload_books();
        if errors.is_empty() {
            self.status = format!("Added {added} book(s)");
        } else {
            self.status = format!("Added {added}, {} failed", errors.len());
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

    fn render_top_bar(&mut self, ctx: &egui::Context) {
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
                    for candidate in [ReaderTheme::Dark, ReaderTheme::Sepia, ReaderTheme::Light] {
                        let selected = self.theme == candidate;
                        if ui.selectable_label(selected, candidate.label()).clicked() {
                            self.theme = candidate;
                            candidate.apply(ctx);
                        }
                    }
                });
            });
            ui.add_space(4.0);
        });
    }

    fn render_status_bar(&self, ctx: &egui::Context) {
        egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(&self.status).small());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new("v0.1.0 · Pure Rust · Zero WebView2")
                            .small()
                            .weak(),
                    );
                });
            });
        });
    }

    fn render_library(&mut self, ui: &mut egui::Ui) {
        if self.books.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(120.0);
                ui.heading("Your library is empty");
                ui.add_space(8.0);
                ui.label("Drop EPUB, PDF, MOBI, FB2, or CBZ files here, or click \"+ Add Book\".");
                ui.add_space(16.0);
                if ui.button("+ Add Your First Book").clicked() {
                    self.add_books_dialog();
                }
            });
            return;
        }

        let mut remove_id = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            if self.list_view {
                for book in &self.books {
                    ui.group(|ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.strong(&book.title).on_hover_text(&book.path);
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} · {} · {}%",
                                        book.author,
                                        book.format.to_uppercase(),
                                        book.progress_percent
                                    ))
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
                                },
                            );
                        });
                    });
                }
            } else {
                ui.horizontal_wrapped(|ui| {
                    for book in &self.books {
                        ui.allocate_ui(egui::vec2(190.0, 210.0), |ui| {
                            ui.group(|ui| {
                                ui.set_min_size(egui::vec2(174.0, 194.0));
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
                                    ui.add_space(12.0);
                                    let progress = (book.progress_percent as f32 / 100.0).clamp(0.0, 1.0);
                                    ui.add(egui::ProgressBar::new(progress).show_percentage());
                                    ui.add_space(6.0);
                                    if ui.small_button("Remove").clicked() {
                                        remove_id = Some(book.id);
                                    }
                                });
                            });
                        });
                    }
                });
            }
        });

        if let Some(id) = remove_id {
            self.remove_book(id);
        }
    }
}

impl eframe::App for BookwormApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Handle drag-and-drop import without polling loops (event-driven, 0% idle CPU).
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

        self.render_top_bar(ctx);
        self.render_status_bar(ctx);

        egui::CentralPanel::default().show(ctx, |ui| {
            self.render_library(ui);
        });
    }
}
