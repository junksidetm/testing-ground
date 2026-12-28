<div align="Center">
<img src="assets\Testing Ground.svg" height="120"><br><br>
<h1>🧪 Testing Ground</h1>
</div>

A multi-application incubation, testing, and reverse-engineering hub for Android.

`testing-ground` serves as an active testing lab where emerging applications undergo rigorous development, linting, UI refinement, and CI/CD verification before graduating into their own dedicated standalone repositories.

## 📁 Hosted Applications & Folder Architecture

Each application in this repository is maintained inside its own self-contained folder:

### 1. LongShotPDF *(Graduated → Standalone Repo)*
* **Repository:** [mrdarksidetm/LongShotPDF](https://github.com/junksidetm/LongShotPDF)
* **Latest Release:** [`v2.0.0`](https://github.com/mrdarksidetm/LongShotPDF/releases/tag/v2.0.0)
* **Description:** Graduated out of `testing-ground` into its own dedicated repository with strip-tiled PDF rendering, smart layout auto-selection, and non-destructive crop/rotate/flip editing.

### 2. [Pix Material You Icon Pack Mod/](Pix%20Material%20You%20Icon%20Pack%20Mod/)
* **Type:** Android Themed Icon Mod & Builder
* **Framework:** Android Adaptive / Monochrome Icons + AAPT2 / Apktool
* **Current Version:** `v6.1.7`
* **Artifact:** `Pix-Material-You-v6.1.7-Modded.apk`
* **Description:** Dynamic theming modding suite injecting custom vector and monochrome icons for unsupported regional apps.

<p align="center">
<a href=""><img src="https://raw.githubusercontent.com/mrdarksidetm/assests/d8774837b8c8658389ea37193a77a9a100414bc5/Images/badges/SVG%20-%20Version/Android%20Direct%20Link%20Frame.svg
" width=250>
</p>


### 3. [paisa-mod/](paisa-mod/)
* **Type:** Personal Finance & Expense Manager (Clean-Room Mod & Incubation Lab)
* **Framework:** Flutter + Isar Community DB + Material 3 Expressive
* **Package ID:** `dev.hemanths.paisa.unrestricted`
* **Current Version:** `v6.0.0`
* **Artifact:** `Paisa-Unrestricted-v6.0.0.apk`
* **Description:** Clean-room privacy-first expense tracker with zero PairIP tamper locks, zero paywalls, local Wi-Fi Desktop Web Companion (`port 8080`), authentic Google Sans Flex variable typography, and unrestricted accounts, budgets, and goals.

### 4. Bookworm Windows *(Graduated → Standalone Repo)*
* **Repository (Main):** [mrdarksidetm/bookworm-windows](https://github.com/junksidetm/bookworm-windows)
* **Repository (Backup):** [junksidetm/bookworm-windows](https://github.com/junksidetm/bookworm-windows)
* **Latest Incubated Release:** [`v0.2.0`](https://github.com/mrdarksidetm/testing-ground/releases/tag/v0.2.0) (`Bookworm-Windows-v0.2.0.msi`)
* **Description:** Graduated out of `testing-ground` into its own dedicated repository with pure Rust (`eframe`/`egui` OpenGL `glow`), PDFium PDF reader, CBZ comic reader, in-app auto-updater, and per-user Windows `.msi` installer (`Publisher: Abhijeet Yadav`).

## 🚀 Universal Multi-App Release Model

This repository employs a unified multi-application delivery model:

1. **All-Inclusive Release Bundles:** Whenever a release is published, release assets include APKs for all hosted applications (`LongShot-PDF-vX.X.X.apk` and `Pix-Material-You-vX.X.X-Modded.apk`).
2. **Semantic Versioning per Application:** When changes are made to an application, its version bumps semantically. The application that was not modified retains its current stable version.
3. **Explicit Release Changelog:** Release announcements highlight which application received updates (e.g. `LongShotPDF updated to v1.0.6`) while maintaining the current stable build of other applications in the release assets.
4. **Standardized APK Naming:** APK outputs follow the strict naming convention:
   - `LongShot-PDF-v<Version>.apk`
   - `Pix-Material-You-v<Version>-Modded.apk`

## ➕ Adding New Applications to Testing Ground

Whenever a new app or experiment is introduced:
* It is placed inside its own dedicated folder (e.g., `AppName/`).
* It maintains folder-specific isolation (code, assets, and build definitions).
* It integrates into the multi-app release pipeline so every global release packages the newest version alongside all existing lab apps.

## 📄 License
This project is licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE) for details.
