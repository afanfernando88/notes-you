# Notes You

Offline-first, local-first **100% Pure Rust Native** Android personal productivity & life companion combining **Notes**, **Checklists**, **Journaling**, **Task Management**, and **Habit Tracking**.

## Architecture
- **100% Pure Rust (`rust/`):**
  - `notes-you-core` — SQLite + FTS5 full-text search (`rusqlite` bundled), Markdown block parser, recurrence & habit streak engine, JSON backup snapshot & Markdown export (`PayloadCodec` boundary).
  - `notes-you-app` — Full native Android UI built with `egui` + `eframe` (`glow` OpenGL ES renderer) running directly on `android.app.NativeActivity` (`libnotes_you_app.so`).
  - Zero Kotlin, zero Jetpack Compose, zero UniFFI, zero JNA.
- **Android Shell (`android/`):**
  - Thin `NativeActivity` packaging shell (`hasCode="false"`, `minSdk 26`, `targetSdk 36`, `arm64-v8a`).
  - Strictly offline-first: no `INTERNET` permission.
  - Adaptive & monochrome launcher icons preserved.
- **Features:**
  - Today Dashboard (stats, due tasks, habits, daily reflection, pinned notes)
  - Notes (Active / Archived / Trash, full-screen Markdown editor & preview, tags, pin/archive/trash/restore/delete forever, Markdown export)
  - Tasks & Checklists (Today / Upcoming / All / Completed filters, priority, recurrence, subtasks, task editor, checklists with reset)
  - Journal & Habits (mood 1–5, reflection prompt, timeline, daily habits & streak tracking)
  - Global FTS5 Search modal
  - Quick Capture modal (Note / Task / Checklist / Habit)
  - Appearance: Light, Dark, and **AMOLED Black** (`#000000`) with Sage/Teal `#1D6A5B` accent
  - Language: **English (`en`)** and **Bahasa Indonesia (`id`)** live in-app switch
  - Local JSON Backup Export / Import with overwrite confirmation

## Build & Verify
```bash
# Run Rust core checks
cd rust
cargo fmt --check
cargo clippy -p notes-you-core --all-targets -- -D warnings
cargo test -p notes-you-core

# Build ARM64 native library & package APK
./scripts/build-rust-android.sh release
./scripts/build-apk.sh notes-you-arm64-debug.apk
```
