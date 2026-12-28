# Notes You

Offline-first, local-first Android personal productivity & life companion combining **Notes**, **To-Do Lists**, **Journaling**, **Task Management**, and **Habit Tracking** in a single fast Material 3 Expressive app.

## Tech Stack
- **Core Engine (Rust):** `notes-you-core` via UniFFI (`0.33`) + `cargo-ndk` (`arm64-v8a`)
  - SQLite + FTS5 full-text search (`rusqlite` bundled)
  - Markdown block parser
  - Recurrence & habit streak engine
  - JSON backup snapshot & Markdown export (with encryption-ready `PayloadCodec` trait)
- **Android UI (Kotlin + Jetpack Compose):**
  - Material 3 Expressive (`MaterialExpressiveTheme`, `MotionScheme.expressive()`)
  - Monet Dynamic Color + Sage/Teal fallback (`#1D6A5B`)
  - Light, Dark, and **AMOLED Black** themes
  - Default **English (`en`)** with in-app switch to **Bahasa Indonesia (`id`)**
  - Local reminders via `AlarmManager` (exact optional) + `WorkManager` fallback + boot reschedule
  - Edge-to-edge & predictive back ready for Android 16 (`targetSdk 36`, `minSdk 26`)

## Documentation
- [Glossary](docs/GLOSSARY.md)
- [PRD](docs/PRD.md)
- [ADR](docs/ADR.md)
- [AGENTS.md](AGENTS.md)

## Download APK
Every push to `main` (or manual `workflow_dispatch`) builds `notes-you-arm64-debug.apk` (Rust core compiled in `--release` mode, APK debug-signed for easy install) and publishes it to the rolling Pre-Release tag **`latest-debug`**.

## Release Signing (Optional Future Setup)
To build a production `assembleRelease` APK later, add these repository secrets in **GitHub → Settings → Secrets and variables → Actions**:
- `KEYSTORE_BASE64` — Base64-encoded `.jks` keystore file
- `KEYSTORE_PASSWORD` — Keystore password
- `KEY_ALIAS` — Signing key alias
- `KEY_PASSWORD` — Signing key password

## Local Verification Commands
```bash
# Rust core
cd rust
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

# Build ARM64 .so & regenerate UniFFI Kotlin bindings (requires Android NDK & cargo-ndk)
./scripts/build-rust-android.sh release

# Android build
gradle -p android testDebugUnitTest assembleDebug
```
