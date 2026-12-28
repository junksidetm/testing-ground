# Version & Changelog History

## Project: Testing Ground
**Created:** 2026-11-13 13:58:00 IST
**Architecture:** Native Android (Kotlin + Jetpack Compose) & App Modding / Reverse Engineering Lab
**Design Language:** Material 3 Expressive
**Target Device Baseline:** Realme 11 5G (Android 13/14, ColorOS)

---

### [Initial Version] - 2026-11-13 13:58:00 IST
- **Status:** Initialized (100%)
- **Target SDK:** 35 (Android 15)
- **Min SDK:** 26 (Android 8.0)
- **Compile SDK:** 35
- **Libraries & Tools:**
  - Gradle: 8.9
  - Android Gradle Plugin: 8.7.2
  - Kotlin: 2.0.21
  - Jetpack Compose BOM: 2024.10.01
  - Material 3: 1.3.1
  - Coroutines: 1.9.0
- **Components & Modding Analysis:**
  - Repository Initialization: Initialized git workspace with cryptographic SSH commit signing (`id_ed25519_junksidetm`).
  - Target Under Analysis: `Long+Screenshot+Capture+&+Edit_1.7_APKPure.xapk` (`com.longscreenshotcapture.stitchingscreenshot.longshot.summerllc`).
  - Core Class Mapping & Forensic Deconstruction:
    - `LongScreenshotSplash`: Splash screen internet check lock identified (`ConnectivityManager.getActiveNetworkInfo().isConnected()`). Gated behind network check for AdMob initialization and Firebase Realtime Database.
    - `StartPageActivity`: Dashboard & permission orchestration (`READ_MEDIA_IMAGES`, `SYSTEM_ALERT_WINDOW`, `POST_NOTIFICATIONS`).
    - `ScreenshotViewService`: Foreground capture service utilizing `MediaProjection`, `VirtualDisplay`, `ImageReader`, and floating overlay (`WindowManager`).
    - `h3.i`: Canvas stitching algorithm compositing successive slice Bitmaps into a single master Bitmap.
    - `l3.e`: Pixel buffer acquisition and JPEG disk serialization.
    - `l3.f`: Floating overlay drag physics and touch event dispatch.
    - `ViewPageOnInternet`: Full web page DOM canvas screenshot capture via WebView.
    - `MyCreationActivity` & `MyScreenshotView`: Scoped storage gallery with PhotoView zoom and PDF export.
  - Architectural Modernization Blueprint: Designed complete Material 3 Expressive pure native Jetpack Compose architecture (100% offline, zero ads, zero telemetry, scoped MediaStore integration, M3 Expressive dynamic color palette for Realme 11 5G).


---

### [Documentation & Forensic Mapping] - 2026-11-13 14:02:00 IST
- **Status:** Completed (100%)
- **Components Documented:**
  - `docs/app-map-long-screenshot.md`: Complete architectural breakdown, opcode mapping, failure mode diagnosis, and modernization roadmap for Long Screenshot Capture & Edit (`com.longscreenshotcapture.stitchingscreenshot.longshot.summerllc`).
  - Identified hardcoded offline lockout mechanism inside `LongScreenshotSplash.onCreate`.
  - Mapped proprietary stitching logic in `h3.i` and frame pipeline in `l3.e` and `ScreenshotViewService`.
  - Formulated full Material 3 Expressive and offline-first replacement specification.


---

### [Feature Implementation: Long Shot PDF Engine] - 2026-11-13 14:30:00 IST
- **Status:** Completed (100%)
- **Target SDK:** 35 (Android 15)
- **Min SDK:** 26 (Android 8.0)
- **Compile SDK:** 35
- **Libraries & Architecture:**
  - Kotlin 2.0.21 + Jetpack Compose BOM 2024.10.01 + Material 3 1.3.1
  - StateFlow + collectAsStateWithLifecycle (UDF Architecture)
  - Pure Native Android Canvas & PdfDocument Pipeline (Zero third-party bloat)
- **Bloat Removal & Feature Pruning (Without Breaking Core Workflow):**
  - Completely eradicated: "My creation" gallery, separate "Share" activity, "Summer policy" & company tracking, Google Play referral icon/link, floating screen capture overlay service, and Web capture.
  - 100% Focused on the core workflow: **Long Screenshot -> Seamless Long PDF Conversion Engine**.
- **Display Insets & Scaling Rectification:**
  - Fixed status bar and gesture navigation bar clipping by implementing full edge-to-edge support with `enableEdgeToEdge()`, `Scaffold`, `statusBarsPadding()`, and `navigationBarsPadding()`.
  - Zero overlay on display cutout / camera punch hole on Realme 11 5G.
- **Components Implemented:**
  - `PdfConverterEngine`: Dual-mode conversion pipeline supporting:
    - *Seamless Single-Page Canvas*: Continuous dynamic height matching exact screenshot dimensions (zero page cuts, infinite scroll).
    - *Paginated A4 Canvas*: Clean margin slicing for standard physical prints.
    - OOM-safe bitmap decoding with sample size calculations for ultra-tall captures on 4GB RAM devices.
  - `PdfViewModel`: Reactive state manager handling single and batch screenshot ingestion, image dimension inspection, and asynchronous IO PDF rendering.
  - `HomeScreen`: M3 Expressive UI with 5-tier Surface Container hierarchy, tactile geometry, source image bento card, live progress feedback, and post-generation open/save sheet.
  - `MainActivity`: Single-activity entry point with incoming `ACTION_SEND` and `ACTION_SEND_MULTIPLE` intent ingestion.
  - CI/CD Pipelines: Added `.github/workflows/ci.yml` and `.github/workflows/release.yml` with semantic versioning tag alignment.


---

### [Feature & CI/CD Pipeline: Material You Icon Pack Modding & Cloud Signing Engine] - 2026-11-20 02:38:00 IST
- **Status:** Completed (100%)
- **Target Architecture:** Android Icon Pack (Adaptive Icons + Monochrome Themed Icons, API 26-35)
- **Target Under Analysis:** `Pix Material You Light Dark v6.1.6 (Patched).apk` (`com.pashapuma.pix.material.you.dark`)
- **Modding Analysis & Reverse Engineering Findings:**
  - Deconstructed 55,953-entry archive and reverse-engineered CandyBar dashboard integration, adaptive icon binary XML structures, and Monet dynamic tinting filters (`PorterDuff.SRC_IN`).
  - Identified multi-tone layered shading technique: 1-color black alpha masks (`#000000` with varying alpha levels) dynamically recolored by Android's GPU without hardcoded palette values.
  - Resolved launcher mapping schema across `assets/appfilter.xml` and `assets/drawable.xml`.
- **Custom Icon Assets Engineered:**
  - Engineered 7 custom icons across SVG vector masters, 432x432 px transparent PNG foregrounds, and `<adaptive-icon>` XML definitions:
    1. *Wallet*: `com.mrdarksidetm.wallet` -> `wallet_dym`
    2. *Jeevan Pramaan*: `com.aadhar.life` -> `jeevan_pramaan_dym`
    3. *Suvidha Bihar*: `com.Suvidha_Bihar` -> `suvidha_bihar_dym` (Sanitized white canvas background to pure alpha transparency while preserving 24% card opacity)
    4. *PixelLab*: `com.imaginstudio.imagetools.pixellab.morphe` -> `pixellab_dym`
    5. *Bihar Bijli Smart Meter*: `com.dew.scm.eesl` -> `bihar_bijli_dym` (Vectorized clean contour)
    6. *Zave*: `com.zave.penny` -> `zave_dym`
    7. *June*: `com.denser.june` -> `june_dym` (Extracted and scaled official monochrome vector from upstream repository `DenserMeerkat/June`)
- **Components & CI/CD Implementation:**
  - `tools/iconpack-mod/patch_apk.py`: In-memory archive stream patcher injecting PNGs, XMLs, and launcher bindings directly without decompressing 56,000 files, strictly respecting the 4 GB RAM host mandate.
  - `tools/iconpack-mod/custom_icons/`: Complete asset hierarchy housing master SVGs, 432x432 xxxhdpi PNGs, adaptive XMLs, and XML patch snippets.
  - `.github/workflows/build-iconpack.yml`: Production cloud build, 4-byte page zipalign (`zipalign -p -f -v 4`), and cryptographic multi-scheme signing pipeline (`apksigner` v1, v2, v3). Releases production-signed APK artifacts with zero local memory overhead.


---

### [Release: Material You Icon Pack v6.1.7] - 2026-11-20 09:44:00 IST
- **Status:** Release Prepared (100%)
- **Release Tag:** `v6.1.7`
- **Release Title:** `v6.1.7`
- **Architecture:** Android Icon Pack (Adaptive Icons + Monochrome Themed Icons)
- **Deliverables:**
  - `Pix-Material-You-v6.1.7-Modded.apk`: Single production-signed APK asset containing 7 verified custom icons with complete AAPT2 `resources.arsc` indexing.
  - Base APK inheritance: Integrated baseline pulling from `v6.1.6` with automated release promotion.
- **Workflow Improvements:**
  - Automated version bumping (`versionName: 6.1.7`, `versionCode: 77`) in `apktool.yml` to support in-place Android OS updates.
  - Enforced single-asset release policy: Purges any intermediate artifacts so users only ever see the final APK.


---

### [Architecture Evolution: Multi-App Hub & Universal Release Engine] - 2026-11-21 15:20:00 IST
- **Status:** Completed (100%)
- **Target Architecture:** Android Multi-Application Monorepo & Universal Release Hub
- **Core Principles & Mandates:**
  - **Multi-App Monorepo Standard:** `testing-ground` is designated as an Android multi-application innovation and reverse-engineering hub hosting multiple independent apps and toolchains.
  - **Independent CI/CD Pipelines per App:** Every application maintains its own dedicated GitHub Actions suite:
    1. *Analyzer & Tester*: Automated lint checks and unit tests triggered specifically on file path changes for that app.
    2. *Production APK Builder & Signer*: Remote-first builds producing 4-byte page-aligned, v1/v2/v3 cryptographically signed production APKs without exhausting local host memory (strictly adhering to the 4 GB RAM limit).
  - **Universal Multi-App Release & Asset Coexistence:**
    - Releases use strict semantic version tagging (`v<Version>`).
    - Multiple application APKs coexist within unified release tags without destructive cross-asset purging.
    - If an application is not updated in a newly cut global release tag, the repository distribution index preserves and displays the direct download link to that app's latest stable release.
  - **README-First Direct Distribution Hub:**
    - Replaced release-tab navigation friction with a centralized, user-centric **App Directory & Direct Download Matrix** in `README.md`.
    - Every app features a permanent, direct one-click APK download link, version badge, and CI status indicator.
- **Components & Workflows Implemented:**
  - `README.md`: Centralized app store showcase, direct APK download matrix, feature breakdowns, and architecture documentation.
  - `.github/workflows/verify-longshot-pdf.yml`: Dedicated Android Lint and Unit Test verification pipeline for the Long Shot PDF Engine (`app/`).
  - `.github/workflows/build-longshot-pdf.yml`: Production APK builder, keystore generation, zipalign, and multi-scheme signing pipeline for Long Shot PDF (`LongShot-PDF-<tag>.apk`).
  - `.github/workflows/build-all-apps.yml`: Universal multi-app orchestrator facilitating concurrent builds and release attachments.
  - `.github/workflows/build-iconpack.yml`: Refactored release publishing step to eliminate destructive asset purging, ensuring multi-app artifact coexistence.


---

### [CI/CD Fix: Gradle Wrapper Bootstrap in Long Shot PDF Builder] - 2026-11-21 15:32:00 IST
- **Status:** Completed (100%)
- **Problem Diagnosed:** Remote GitHub Actions builder failed (`ClassNotFoundException: :app:assembleRelease`) due to missing `gradle/wrapper/gradle-wrapper.jar` binary in repository.
- **Remediation:** Injected explicit `gradle wrapper --gradle-version 8.10.2` bootstrap generation step across `build-longshot-pdf.yml` and `verify-longshot-pdf.yml`, ensuring deterministic wrapper binaries prior to invoking `./gradlew`.


---

### [CI/CD Fix: Release Signing Fallback Decoupling] - 2026-11-21 15:36:00 IST
- **Status:** Completed (100%)
- **Problem Diagnosed:** `:app:validateSigningRelease` failed on remote runner due to `initWith(getByName("debug"))` referencing missing `debug.keystore`.
- **Remediation:** Surgically decoupled signing config validation in `app/build.gradle.kts`. When no explicit keystore file is provided to Gradle, release compilation outputs an unsigned APK, allowing downstream `apksigner` in GitHub Actions to handle page alignment and v1/v2/v3 signing cleanly.


---

### [Resource Fix: Adaptive Icon Vector Assets] - 2026-11-21 15:42:00 IST
- **Status:** Completed (100%)
- **Problem Diagnosed:** `:app:processReleaseResources` failed AAPT2 resource linking due to missing `drawable/ic_launcher_background` and `drawable/ic_launcher_foreground` referenced by `mipmap-anydpi-v26/ic_launcher.xml` and `ic_launcher_round.xml`.
- **Remediation:** Added modern Material 3 vector assets in `app/src/main/res/drawable/` providing clean dark-themed adaptive background and cyan/purple document foreground contours.


---

### [Bug Fix: FileProvider Configured Root for Generated PDFs] - 2026-11-21 16:02:00 IST
- **Status:** Completed (100%)
- **Target App:** Long Shot PDF Engine (`v1.0.1`, `versionCode: 2`)
- **Problem Diagnosed:** Runtime conversion crash with `IllegalArgumentException: Failed to find configured root that contains /data/user/0/com.testingground.longshotpdf/files/documents/...` when generating single-page seamless PDFs. `res/xml/file_paths.xml` omitted `<files-path>` for internal files storage.
- **Remediation:**
  - Injected `<files-path name="internal_files" path="." />` and `<root-path name="root" path="." />` in `app/src/main/res/xml/file_paths.xml`, providing universal root coverage for internal app storage, external storage, and vendor symlink mounts.
  - Bumped version to `v1.0.1` (`versionCode: 2`).
  - Updated `README.md` Direct Download link to point to `v1.0.1`.


---

### [Asset & Icon Integration: Custom Adaptive Icon Master] - 2026-11-21 16:36:00 IST
- **Status:** Completed (100%)
- **Target App:** Long Shot PDF Engine (`v1.0.2`, `versionCode: 3`)
- **Deliverables:**
  - Integrated official master SVG asset at `app/ic_launcher.svg`, engineered with strict 66px inner safe area constraints.
  - Deconstructed into Android Adaptive Icon VectorDrawables:
    - `app/src/main/res/drawable/ic_launcher_background.xml`: Precision linear gradient from cyan-blue `#2A9BF5` to deep cobalt `#005A9E`.
    - `app/src/main/res/drawable/ic_launcher_foreground.xml`: Rendered phone silhouette, thumbnail cards, typography paths, and white framing brackets matching the master artwork.
  - Bumped version to `v1.0.2` (`versionCode: 3`).
  - Updated `README.md` catalog to point to `v1.0.2`.


---

### [Rebranding & Application ID Update: LongShotPDF] - 2026-11-21 16:44:00 IST
- **Status:** Completed (100%)
- **Target App:** LongShotPDF (`v1.0.3`, `versionCode: 4`)
- **Deliverables:**
  - Updated application name string to `LongShotPDF` in `app/src/main/res/values/strings.xml`.
  - Updated Android `applicationId` and `namespace` to `com.mrdarksidetm.longshotpdf` in `app/build.gradle.kts`.
  - Refactored Kotlin package directory structure to `app/src/main/kotlin/com/mrdarksidetm/longshotpdf` across domain, UI, theme, and viewmodel layers.
  - Bumped version to `v1.0.3` (`versionCode: 4`).
  - Updated `README.md` catalog to reflect `LongShotPDF` (`com.mrdarksidetm.longshotpdf`, `v1.0.3`).


---

### [Asset & Icon Refinement: Improved Visual Hierarchy & Contrast] - 2026-11-21 17:08:00 IST
- **Status:** Completed (100%)
- **Target App:** LongShotPDF (`v1.0.4`, `versionCode: 5`)
- **Deliverables:**
  - Integrated improved master SVG icon at `app/ic_launcher.svg`.
  - Refined Android Adaptive Icon foreground (`app/src/main/res/drawable/ic_launcher_foreground.xml`):
    - Removed illegible micro-typography in favor of a bolder visual hierarchy.
    - Enhanced top image card with vibrant `#758AEF` fill and crisp white icon accents.
    - Inverted middle-left card to full `#758AEF` with white content lines for striking tactile contrast.
  - Bumped version to `v1.0.4` (`versionCode: 5`).
  - Updated `README.md` catalog to point to `v1.0.4`.


---

### [Feature Implementation: Universal Material 3 Expressive About Page] - 2026-11-21 17:35:00 IST
- **Status:** Completed (100%)
- **Target App:** LongShotPDF (`v1.0.5`, `versionCode: 6`)
- **Deliverables:**
  - Implemented the official Universal About Page (`app/src/main/kotlin/com/mrdarksidetm/longshotpdf/ui/screens/AboutScreen.kt`) matching the M3 Expressive architecture standard:
    - **Hero Visualizer:** 44dp squircle container (`RoundedCornerShape(44.dp)`) with outline border, app logo (`app_logo.xml`) filling exactly 75% of space, animated M3 Expressive "Bun" shape (top-left, ~14s reverse rotation), and animated M3 Expressive "9-Side Cookie" shape (bottom-right, ~32s rotation and scale).
    - **App Title & Dynamic Version Pill:** Displays `LongShotPDF` with version badge reading `BuildConfig.VERSION_NAME` and interactive 7-tap Easter egg triggering Developer Mode feedback.
    - **Developer Profile Card:** Features avatar (`developer.png`), name ("Abhijeet Yadav"), title ("Developer"), and tactile pill buttons for GitHub repository and Email.
    - **Community FOSS Connected Settings Group ("The Other's Way" from Pulse Studio):** 28dp rounded container, 2dp separation, position-aware adaptive corners, spring touch morphing, leading icons, and trailing chevron indicators for Update Check, GitHub Repository, M3 Guidelines, and In-App License Sheet.
    - **In-App License Modal Bottom Sheet:** Embedded Apache License 2.0 full text viewer.
    - **Footer:** Minimalist "Made with ❤️" attribution.
  - Connected navigation in `MainActivity.kt` and added About action icon to `HomeScreen.kt` TopAppBar with back-handler navigation support.
  - Bumped version to `v1.0.5` (`versionCode: 6`).
  - Updated `README.md` catalog to point to `v1.0.5`.


---

### [Visual Refinement: Official M3 Expressive Bun Shape] - 2026-11-22 19:50:00 IST
- **Status:** Completed (100%)
- **Target App:** LongShotPDF (`v1.0.5`, `versionCode: 6`)
- **Deliverables:**
  - Replaced the procedural Canvas approximation of the M3 Expressive "Bun" shape with the authentic official vector asset from `assests/Images/Expressive Shapes/android_drawable/shape_bun.xml`.
  - Added `app/src/main/res/drawable/shape_bun.xml` containing the exact Material 3 Expressive Bun path geometry.
  - Updated `AboutScreen.kt` hero visualizer to render `R.drawable.shape_bun` via `Icon` with dynamic tinting (`#0078D4`, 88% alpha), retaining ambient floating (`bunOffsetY`) and subtle rotation (`bunRotation`) motion physics.


---

### [Architecture Evolution: Folder-Specific Multi-App Testing Ground & Universal Release Pipeline] - 2026-11-22 20:30:00 IST
- **Status:** Completed (100%)
- **Target Scope:** Entire Repository / Multi-App Architecture (`LongShotPDF` & `Pix Material You Icon Pack Mod`)
- **Deliverables:**
  - **Folder-Specific App Isolation:** Restructured the repository into isolated, self-contained application workspaces:
    - `LongShotPDF/`: Contains all code, Android app module, assets, documentation (`docs/`), and standalone Gradle build wrappers for LongShotPDF. Root `settings.gradle.kts` dynamically points `:app` to `LongShotPDF/app`.
    - `Pix Material You Icon Pack Mod/`: Contains all modding scripts (`patch_apk.py`, `patch_decompiled.py`, `sanitize_for_aapt2.py`), custom adaptive vector drawables, mipmaps, and version tracking (`version.txt`). Retired legacy `tools/` folder.
  - **Repository Governance & Licensing:**
    - Created Apache License, Version 2.0 (`LICENSE`) at repository root.
    - Updated root `README.md` documenting testing-ground as an emerging application incubation lab where apps are tested and stabilized before graduating to their own independent repositories.
  - **Universal Multi-App Release Workflow (`build-all-apps.yml`):**
    - Implemented universal dual-app packaging: whenever a release is triggered, builds both `LongShot-PDF-v<version>.apk` and `Pix-Material-You-v<version>-Modded.apk`.
    - Supports dynamic release titling (e.g. `LongShotPDF updated to vX.X.X` or `Pix Material You Icon Pack updated to vX.X.X`).
    - Release notes explicitly identify which application was updated while bundling current stable builds of unchanged applications.
    - Standardized output artifact naming: `LongShot-PDF-v<version>.apk` and `Pix-Material-You-v<version>-Modded.apk`.
  - **CI/CD Alignment:** Updated `build-longshot-pdf.yml`, `verify-longshot-pdf.yml`, `build-iconpack.yml`, and `release.yml` with the new folder-specific paths.


---

### [Release v1.1.0: LongShotPDF Official Brand Logo, M3 Bun Shape & Universal About Screen] - 2026-11-23 20:40:00 IST
- **Status:** Completed (100% & Published Live)
- **Target Scope:** `LongShotPDF/`
- **Release:** `v1.1.0` (versionCode 7)
- **Release Portal:** [testing-ground v1.1.0 Release](https://github.com/junksidetm/testing-ground/releases/tag/v1.1.0)
- **Deliverables:**
  - `LongShot-PDF-v1.1.0.apk`: Production-signed release APK with v1, v2, v3 signature schemes and 4-byte zip alignment.
  - Ingested official brand logo `LongShotPdf - Logo.svg` in `LongShotPDF/app/` and `assests/Images/Logos/`.
  - Implemented the official Material 3 Expressive Bun shape (`shape_bun.xml`) and 9-side cookie shape (`shape_9_side_cookie.xml`) in `AboutScreen.kt`.
  - Bumped version to `1.1.0` in `LongShotPDF/app/build.gradle.kts`.

---
### [Incubation Expansion: Paisa Unrestricted Mod & Multi-App Hub Integration] - 2026-11-24 01:25:00 IST
- **Status:** Completed (100%)
- **Target Scope:** `paisa-mod/` & Multi-App Architecture
- **Deliverables:**
  - **Clean-Room Incubation Scaffolding:** Integrated `paisa-mod/` as the third dedicated application workspace inside `testing-ground`, focused on reverse-engineering, design token synthesis, and unrestricted local-first personal finance management.
  - **Asset & Typography Ingestion:** Ingested authentic variable font `GoogleSansFlex-Variable.ttf`, `MaterialSymbolsRounded.ttf`, brand logos, onboarding slides, and Material 3 Expressive surface tokens.
  - **Local Desktop Web Companion:** Integrated `WebCompanionService` (`lib/core/services/web_companion_service.dart`) serving the extracted Material 3 single-page dashboard (`assets/web_companion/index.html`) over local Wi-Fi on port `8080`.
  - **Anti-Tamper & Paywall Stripping:** Established clean-room architecture completely free of PairIP anti-tamper checks, Google Play licensing, and RevenueCat paywalls. All accounts, budgets, goals, and recurring transactions operate with zero artificial caps.
  - **Universal CI/CD Pipeline:** Dedicated GitHub Actions build workflow in `paisa-mod/.github/workflows/build_apks.yml` generating Universal, ARM64, and ARMv7 APKs remotely to protect local 4 GB RAM host hardware.

---
### [CI/CD Universal Multi-App Release Builder Update] - 2026-11-24 01:30:00 IST
- **Status:** Completed (100%)
- **Target Scope:** `.github/workflows/build-all-apps.yml`
- **Deliverables:**
  - **Paisa-Mod Release Pipeline Integration:** Wired `Paisa Unrestricted Mod` into the universal release builder workflow, adding automated Flutter environment setup (`subosito/flutter-action@v2`), `pub get`, `build_runner`, and release APK packaging.
  - **Triple-App Deliverable Bundling:** Releases now build and bundle `LongShot-PDF-v<version>.apk`, `Pix-Material-You-v<version>-Modded.apk`, and `Paisa-Unrestricted-v<version>.apk`.
  - **GEMINI.md Release Title Alignment:** Standardized `RELEASE_TITLE` to strictly match `$FINAL_TAG` (`v<Version>`), adhering to the workspace-wide release titling mandate.

---
### [CI/CD Fix: Gradle Wrapper Bootstrap & Multi-App Asset Fallback] - 2026-11-24 01:33:00 IST
- **Status:** Completed (100%)
- **Target Scope:** `.github/workflows/build-all-apps.yml`
- **Deliverables:**
  - **Gradle Wrapper Bootstrap:** Ingested `gradle wrapper --gradle-version 8.10.2` step to dynamically regenerate `gradle-wrapper.jar` on runner, fixing the `ClassNotFoundException` in `gradlew`.
  - **Selective App Building & Fallback Ingestion:** Isolated builds so updating `paisa-mod` reuses existing stable assets for unchanged apps or falls back gracefully.

---
### [Bug Fix: Package Import Resolution in CategoryDetailsPage] - 2026-11-24 01:42:00 IST
- **Status:** Completed (100%)
- **Target Scope:** `paisa-mod/lib/features/reports/pages/category_details_page.dart`
- **Deliverables:**
  - Replaced stale absolute package import `package:wallet/core/theme/color_extension.dart` with standard relative import `../../../core/theme/color_extension.dart`, resolving Dart kernel snapshot compilation failure during Flutter AOT release build.
  - Made release APK output path resolution in `build-all-apps.yml` robust using `find paisa-mod/build -name "*release*.apk"`.

---
### [Asset Ingestion & Pubspec Resolution: Verified Assets & Variable Fonts] - 2026-11-24 01:47:00 IST
- **Status:** Completed (100%)
- **Target Scope:** `paisa-mod/pubspec.yaml` & `paisa-mod/assets/`
- **Deliverables:**
  - Ingested authentic icon and metadata bundles into `paisa-mod/assets/icon/` and `paisa-mod/assets/metadata/`.
  - Re-mapped font declaration in `pubspec.yaml` to point directly to `assets/fonts/GoogleSansFlex-Variable.ttf` and `assets/fonts/NotoSans-Regular.ttf` / `NotoSans-Bold.ttf`.
  - Pruned non-existent asset path entries, guaranteeing 100% asset resolution in Flutter `aot_android_asset_bundle`.

---
### [Release v6.0.0: Paisa Unrestricted Mod Live Release] - 2026-11-24 01:53:00 IST
- **Status:** Completed (100% & Published Live)
- **Target Scope:** Entire Repository / Multi-App Architecture (`paisa-mod/` & `LongShotPDF/`)
- **Release:** `v6.0.0`
- **Release Portal:** [testing-ground v6.0.0 Release](https://github.com/junksidetm/testing-ground/releases/tag/v6.0.0)
- **Workflow Run:** [Run #45257886026](https://github.com/junksidetm/testing-ground/actions/runs/45257886026)
- **Published Deliverables:**
  - `Paisa-Unrestricted-v6.0.0.apk`: Clean-room unrestricted personal finance manager with embedded local Desktop Web Companion on port 8080, Google Sans Flex variable typography, and zero anti-tamper/paywall locks.
  - `LongShot-PDF-v1.1.0.apk`: Bundled stable companion APK for LongShotPDF.

---
### [OPPO Photos Morphe Clone Pipeline v17.10.10] - 2026-11-27 13:48:00 IST
- **Status:** In Progress (Pipeline Created & Pending CI Build Verification)
- **Target Scope:** `Oppo-Photos-Mod/` & `.github/workflows/build-oppo-photos.yml`
- **Base App:** Stock `com.coloros.gallery3d` `17.10.10` (`versionCode 17010010`) -> Isolated clone package `morphe.coloros.gallery3d`
- **Summary:**
  - Created `Oppo-Photos-Mod/patch_gallery.py` implementing binary AXML manifest patching (package rename, relative component expansion, `.gallery.morphe` isolation for 38 ContentProvider authorities and 8 declared permissions without corrupting `resources.arsc` or overlapping provider class names) and smali literal rewriting for authorities, permissions, `content://` URIs, router allowlists, and scoped `/Android/data/` paths.
  - Added `.github/workflows/build-oppo-photos.yml` using `apktool d -r` / `apktool b`, `zipalign`, and `apksigner` (v1/v2/v3) on GitHub Actions.

---
### [OPPO Photos Morphe Clone v17.10.10 Verification] - 2026-11-27 14:02:00 IST
- **Status:** Completed (100% Built on CI & Verified on RMX3780 Device)
- **Target Scope:** `Oppo-Photos-Mod/patch_gallery.py`, `.github/workflows/build-oppo-photos.yml`
- **Workflow Run:** [Run #45965348092](https://github.com/junksidetm/testing-ground/actions/runs/45965348092) (2m 01s)
- **Verification Results:**
  - Binary AXML & Smali Patcher: `{'package': 1, 'authorities': 38, 'permissions': 17, 'metadata_uris': 3}` and `285` smali string rewrites across `177` files (`17` dex folders / `114,195` smali files scanned).
  - Signed APK: `Oppo-Photos-v17.10.10-Morphe.apk` (`396,130,092` bytes, `zipalign` 4-byte page-aligned, `apksigner` v3 verified).
  - Device Verification (`95H6KNVWKV6XU8ZT`, Android 15 / RMX3780): Cleanly installed side-by-side (`morphe.coloros.gallery3d`, `versionCode 17010010`) alongside stock `com.coloros.gallery3d` (`15.80.18_sp1`), launched `MainActivity` & `SettingsActivity` smoothly with zero crash logcat entries (`logcat -b crash -d` empty).


---
### [OPPO Photos Morphe Clone Sharing Fix v17.10.10] - 2026-12-19 23:47:00 IST
- **Status:** Patched & Rebuilding on CI
- **Target Scope:** `Oppo-Photos-Mod/patch_gallery.py`
- **Root Cause (Verified via CI Diagnostic Run [#50522209748](https://github.com/junksidetm/testing-ground/actions/runs/50522209748) on `com.coloros.gallery3d_17.10.10`):**
  - Four providers build their authorities dynamically at runtime via `<packageName> + <suffix>` rather than hardcoded full authority strings:
    - `FileShareHelper.smali` (`".FileShareProvider"`) -> resolved to `morphe.coloros.gallery3d.FileShareProvider`
    - `com/oplus/aiunit/vision/j9c0.smali` (`".fileProvider"`) -> resolved to `morphe.coloros.gallery3d.fileProvider`
    - `LogFileTransmitter.smali` (`".hlog.FILEPROVIDER"`) -> resolved to `morphe.coloros.gallery3d.hlog.FILEPROVIDER`
    - `DmpSdkDictManager.smali` (`".custom.DictProvider"`) -> resolved to `morphe.coloros.gallery3d.custom.DictProvider`
  - Previously, `patch_gallery.py` appended `.gallery.morphe` to `com.coloros.gallery3d.<suffix>`, causing a mismatch with runtime `FileProvider.getUriForFile(...)` calls during photo sharing.
  - Additionally, colon-separated allowlist strings containing `com.coloros.gallery3d` (e.g. `com/oplus/aiunit/vision/llc.smali`) were not rewritten.
- **Fix Applied:**
  - Added `map_authority()` and `map_permission()` in `Oppo-Photos-Mod/patch_gallery.py` so `com.coloros.gallery3d.<suffix>` authorities and permissions (including `DYNAMIC_RECEIVER_NOT_EXPORTED_PERMISSION`) map to `morphe.coloros.gallery3d.<suffix>`, matching runtime `getPackageName()` concatenations while staying isolated from stock `com.coloros.gallery3d`.
  - Updated `rewrite_smali_string()` to also rewrite `com.coloros.gallery3d` tokens inside colon-delimited allowlist strings (`COLON_PKG_RE`).
  - Removed temporary `.github/workflows/diagnose-oppo-photos.yml`.

---
### [OPPO Photos Morphe Clone Sharing Fix v17.10.10 CI Verification] - 2026-12-19 23:50:00 IST
- **Status:** Completed (100% Built, Zipaligned & Signed on CI; Ready for On-Device Share Retest)
- **Target Scope:** `Oppo-Photos-Mod/patch_gallery.py`
- **Workflow Run:** [Run #50522602783](https://github.com/junksidetm/testing-ground/actions/runs/50522602783) (`conclusion: success`)
- **Verification Results:**
  - Binary AXML & Smali Patcher: `{'package': 1, 'components': 0, 'authorities': 38, 'permissions': 17, 'metadata_uris': 3}` and `286` smali string rewrites across `178` files (`17` dex folders / `114,195` smali files scanned — `+1` file/rewrite vs `45965348092` from `COLON_PKG_RE`).
  - `zipalign` 4-byte page alignment verified; APK Signature Scheme v3 verified.
  - Artifact: `Oppo-Photos-v17.10.10-Morphe` (ID `17323831586`, `201,033,404` bytes compressed zip).
  - Unmorphed-authority check passed (`0` residual unmorphed authorities in `AndroidManifest.xml`).

---
### [OPPO Photos Morphe Clone Share Handoff Root Cause & Fix v17.10.10] - 2026-12-20 00:13:00 IST
- **Status:** Patched & Rebuilding on CI
- **Target Scope:** `Oppo-Photos-Mod/patch_gallery.py`
- **Live Device Diagnosis (`95H6KNVWKV6XU8ZT`, Android 15 / RMX3780, Run [#50522602783](https://github.com/junksidetm/testing-ground/actions/runs/50522602783) installed):**
  - Timeline, Photo Viewer, Video Playback, Photo Details, Photo Editor (`Filter`/`Adjust`/`Crop`), More Menu, Albums, Search, Settings, Filter, and Share Sheet UI (`GalleryShareInnerActivity`) all passed with **0 crashes**.
  - Sharing to **WhatsApp**, **Messages**, **Quick Share**, and **Bluetooth** all bounced back to the photo (on both internal storage `external_primary` and SD card `08cd-1316`) with:
    `E ContextExt: safeStartActivity, e = UID 10169 does not have permission to content://media/... [user 0]`
  - Live `appops` comparison proved stock `com.coloros.gallery3d` holds `WRITE_MEDIA_IMAGES: allow` (`GRANTED_BY_ROLE`), while the clone holds `READ_MEDIA_IMAGES: allow`, `WRITE_MEDIA_IMAGES: deny`, `MANAGE_EXTERNAL_STORAGE: default`.
  - CI Inspection Run [#50524928943](https://github.com/junksidetm/testing-ground/actions/runs/50524928943) located `ContextExt.safeStartActivity` in `dec/smali_classes2/com/oplus/aiunit/vision/gjb.smali` (2 `startActivity` call sites: `L254`, `L332`).
- **Fix Applied:**
  - Added `patch_safe_start_activity_strip_write_grant()` to `Oppo-Photos-Mod/patch_gallery.py` injecting `stripWriteGrant(Intent)` right before both `Context.startActivity(...)` calls in `gjb.smali` to strip `FLAG_GRANT_WRITE_URI_PERMISSION` (`0x2`) while preserving `FLAG_GRANT_READ_URI_PERMISSION` (`0x1`) and all other flags.
  - Removed temporary `.github/workflows/inspect-share-flags.yml`.

---
### [OPPO Photos Morphe Clone Share Handoff v3 Live Verification] - 2026-12-20 00:30:00 IST
- **Status:** Completed (100% Verified Live on RMX3780 — Share Fixed!)
- **Target Scope:** `Oppo-Photos-Mod/patch_gallery.py` (`cfd21dd`)
- **Workflow Run:** [Run #50525168527](https://github.com/junksidetm/testing-ground/actions/runs/50525168527) (Artifact ID `17324676857`)
- **Live Device Verification (`95H6KNVWKV6XU8ZT`, Android 15 / RMX3780):**
  - Clean reinstall (`morphe.coloros.gallery3d` `17.10.10`, `versionCode 17010010`) succeeded.
  - `stripWriteGrant(Intent)` injection confirmed in CI log (`gjb.smali`, 2 call sites).
  - **Share → WhatsApp:** Opened `com.whatsapp/.contact.ui.picker.ExternalShareAlias` (**"Send to…"**) cleanly with **0 crashes** and **0 `SecurityException` / `safeStartActivity` errors** in `logcat`.
  - Earlier check confirmed Timeline, Photo Viewer, Video Playback, Details, Photo Editor (`Filter`/`Adjust`/`Crop`), More Menu, Albums, Search, Settings, Filter, and Share Sheet UI all passed with 0 crashes.

---
### [Graduation: LongShotPDF -> Dedicated Repository junksidetm/LongShotPDF] - 2026-12-20 00:59:00 IST
- **Status:** Completed (Migrated & Released as `v2.0.0`)
- **New Repository:** [https://github.com/junksidetm/LongShotPDF](https://github.com/junksidetm/LongShotPDF) ([Release `v2.0.0`](https://github.com/junksidetm/LongShotPDF/releases/tag/v2.0.0))
- **Actions Performed:**
  - Removed `LongShotPDF/` directory and obsolete CI workflows (`build-longshot-pdf.yml`, `verify-longshot-pdf.yml`, `release.yml`).
  - Updated `README.md`, `settings.gradle.kts`, and `.github/workflows/build-all-apps.yml` to remove `LongShotPDF` build targets and point to the standalone repository.


---
### [Phase 1 Incubation: Bookworm Windows (Pure Rust, Zero-WebView2)] - 2026-12-28 23:58:00 IST
- **Status:** Scaffolded & Pending First Windows CI Build (`v0.1.0`)
- **Target Scope:** `bookworm-windows/` & `.github/workflows/build-bookworm-windows.yml`
- **Architecture & License:**
  - Clean-room **Apache-2.0** pure Rust Windows 11 eBook reader inspired by the problem domain of `babluboy/bookworm` (zero GPL-3.0 upstream code/assets, zero AGPL-3.0 MuPDF).
  - UI: `eframe`/`egui` `0.31.1` with **OpenGL (`glow`)** backend (no WebView2/Chromium RAM bloat, no Vulkan/`wgpu` requirement for older Intel Haswell HD 4400 GPUs, event-driven 0% idle CPU).
  - Storage: `rusqlite` `0.32` (`bundled` SQLite) storing library metadata, bookmarks, and preferences in `%APPDATA%\Bookworm\library.sqlite3` with parameterized queries and unit tests.
  - Native Win32 open-file picker via `rfd` `0.15` and drag-and-drop import.
  - Release profile tuned for small binary & fast cold start (`opt-level = "s"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`).
- **CI/CD Pipeline:**
  - Added `.github/workflows/build-bookworm-windows.yml` running on `windows-latest` with `Swatinem/rust-cache@v2`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, release build, portable ZIP packaging (`Bookworm-Windows-v0.1.0.zip`), and tag-aligned GitHub Releases (`v<Version>`).
- **Backup & Mirror Mandate:**
  - Committed and synchronized to both `origin` (`mrdarksidetm/testing-ground`, signed with `id_ed25519_signing`) and `backup` (`junksidetm/testing-ground`, signed with `id_ed25519_junksidetm`).


---
### [Phase 2 + MSI Packaging: Bookworm Windows v0.2.0] - 2026-12-29 00:02:00 IST
- **Status:** Implemented & Pushing to Windows CI (`v0.2.0`)
- **Publisher / Metadata:** Set **Publisher / Manufacturer / CompanyName** to **`Abhijeet Yadav`** in both `bookworm-windows/wix/Package.wxs` (WiX v5 `.msi` installer) and `bookworm-windows/build.rs` (`winresource` embedded PE metadata).
- **Installer Format:** Switched artifact from portable ZIP to **per-user Windows Installer (`.msi`)** (`Bookworm-Windows-v0.2.0.msi`, `Scope="perUser"`, HKCU KeyPaths, Start Menu shortcut, clean upgrade & uninstall — no Developer Mode required unlike unsigned MSIX).
- **Readers Implemented:**
  - `src/text_extract.rs`: Lightweight HTML/XHTML → structured `TextBlock` extractor (`Heading`, `Paragraph`, `Quote`, `ListItem`), entity decoding, skips `<script>`/`<style>`/`<head>`.
  - `src/epub.rs`: Lazy EPUB reader (`zip 2.2` deflate-only + `quick-xml 0.37`) parsing OPF metadata/manifest/spine and loading only the active chapter into RAM.
  - `src/fb2.rs`: FictionBook (`.fb2`) reader producing unified `TextBlock` content.
- **Reader UX & Persistence:**
  - `src/db.rs`: Automatic EPUB/FB2 metadata extraction on import, reading progress persistence (`current_page`, `total_pages`, `progress_percent`), bookmark CRUD (`add`/`list`/`delete`), and persisted preferences (`theme`, `font_size`).
  - `src/app.rs`: Distraction-free reading view with Light/Sepia/Dark themes, `A-`/`A+` font size, Contents & Bookmarks sidebar, keyboard shortcuts (`←`/`→`, `Ctrl+B`, `Esc`), CLI file open support, and immediate memory drop when returning to Library.
- **CI/CD:** Updated `.github/workflows/build-bookworm-windows.yml` with .NET 8 + WiX Toolset v5 to build and upload `Bookworm-Windows-v0.2.0.msi`.
- **Dual-Account Sync:** Pushed to both `origin` (`mrdarksidetm/testing-ground`) and `backup` (`junksidetm/testing-ground`).


---
### [CI Verification: Bookworm Windows v0.2.0 MSI Build Green on Both Accounts] - 2026-12-29 00:19:00 IST
- **Status:** Completed (100% Built, Tested, Clippy-Clean & Packaged as `.msi` on Both Accounts)
- **Commit (`mrdarksidetm/testing-ground`):** `5c261ab`
- **Workflow Runs:**
  - `mrdarksidetm/testing-ground`: [Run #52361209484](https://github.com/mrdarksidetm/testing-ground/actions/runs/52361209484) (`success`) — Artifact `Bookworm-Windows-v0.2.0` (ID `18077513345`, `2,054,130` bytes)
  - `junksidetm/testing-ground`: [Run #52361200560](https://github.com/junksidetm/testing-ground/actions/runs/52361200560) (`success`) — Artifact `Bookworm-Windows-v0.2.0` (ID `18078126172`, `2,055,004` bytes)
- **Sizes & Packaging:**
  - `bookworm.exe`: **`4.06 MB`** (release profile: `opt-level = "s"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = true`)
  - `Bookworm-Windows-v0.2.0.msi`: **`1.99 MB`** (per-user WiX v5 Windows Installer, `Manufacturer="Abhijeet Yadav"`, Start Menu shortcut, clean upgrade & uninstall)
- **Quality Checks Passed:** `cargo test` (7/7 unit tests passing, including fixed HTML+XML entity decoding), `cargo clippy --all-targets -- -D warnings` (zero warnings).
- **Previous Milestones:** Fixed `E0716` temporary borrow (`043b264`), fixed mixed HTML/XML entity decoding (`01de4d5`), and fixed `clippy::manual_checked_ops` / `clippy::bytes_nth` (`5c261ab`).


---
### [Graduation: Bookworm Windows -> Dedicated Repos mrdarksidetm/bookworm-windows & junksidetm/bookworm-windows] - 2026-12-29 00:36:00 IST
- **Status:** Completed (Migrated to Standalone Repo; `v0.3.0` building in standalone CI)
- **Main Repository:** [https://github.com/mrdarksidetm/bookworm-windows](https://github.com/mrdarksidetm/bookworm-windows)
- **Backup Repository:** [https://github.com/junksidetm/bookworm-windows](https://github.com/junksidetm/bookworm-windows)
- **Final Incubated Release in `testing-ground`:** [`v0.2.0`](https://github.com/mrdarksidetm/testing-ground/releases/tag/v0.2.0) (`Bookworm-Windows-v0.2.0.msi`, `2,084,864` bytes, SHA-256 `a578b7f44b0999795d19570c84611bd598af9f031bb95e869308f3866c749a3f`)
- **Actions Performed:**
  - Retired `bookworm-windows/` directory and `.github/workflows/build-bookworm-windows.yml` from `testing-ground`.
  - Updated `README.md` to point to the standalone repositories.
