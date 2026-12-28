# Bookworm Windows

A clean-room, **pure Rust**, zero-WebView2 eBook reader for Windows 11 designed for low-RAM and older PCs.

- **License:** Apache-2.0 (zero GPL/AGPL code or assets)
- **Rendering:** `eframe` / `egui` with **OpenGL (`glow`)** — no WebView2, no Chromium, no Vulkan requirement (friendly to older GPUs like Intel Haswell HD Graphics 4400)
- **Storage:** Embedded SQLite (`rusqlite`, bundled) in `%APPDATA%\Bookworm\library.sqlite3`
- **Build model:** 100% remote via GitHub Actions (`windows-latest`)

## Planned Format Support
- **Phase 1 (Current — v0.1.0):** Library shell, SQLite persistence, Light/Sepia/Dark themes, Grid/List view, search, drag-and-drop import, native Win32 file picker
- **Phase 2:** Lazy EPUB reader (`zip` + `quick-xml`) + clean reflow typography
- **Phase 3:** PDF reader (`pdfium-render` + `memmap2` + strict `±1` page cache, Apache/BSD `pdfium.dll`)
- **Phase 4:** CBZ, FB2, MOBI/PRC readers, TOC/Bookmarks/Annotations, Two-Page spread, keyboard shortcuts
