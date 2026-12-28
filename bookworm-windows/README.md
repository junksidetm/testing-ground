# Bookworm Windows

A **pure Rust**, zero-WebView2 eBook reader for Windows 11 built for low-RAM and older PCs.

- **Publisher:** Abhijeet Yadav
- **Installer:** Windows Installer (`.msi`, per-user, Start Menu shortcut, clean upgrade & uninstall)
- **Rendering:** `eframe` / `egui` with **OpenGL (`glow`)** — no WebView2, no Chromium, no Vulkan requirement (friendly to older GPUs like Intel Haswell HD Graphics 4400)
- **Storage:** Embedded SQLite (`rusqlite`, bundled) in `%APPDATA%\Bookworm\library.sqlite3`
- **Build model:** 100% remote via GitHub Actions (`windows-latest`), mirrored to both `mrdarksidetm` and `junksidetm`

## Format Support
- **v0.2.0 (Current):**
  - Lazy **EPUB** reader (reads only the open chapter from the ZIP archive to keep RAM tiny)
  - **FB2** reader (title, author, sections, epigraphs, paragraphs)
  - SQLite library, real metadata extraction, bookmarks (`Ctrl+B`), automatic reading progress, font size (`A-`/`A+`), Light/Sepia/Dark themes, TOC sidebar, keyboard navigation (`←`/`→`, `Esc`)
  - Drag-and-drop import + native Win32 file picker + Explorer CLI open support
  - Windows `.msi` installer (`Manufacturer = Abhijeet Yadav`) + PE binary version metadata
- **Next Milestones:** PDF reader (`pdfium-render` + `memmap2` + strict `±1` page cache), CBZ comic reader, MOBI/PRC reader
