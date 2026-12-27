# Architecture Decision Records (ADR) — Notes You

## ADR-001: Hybrid Architecture (Rust Core + Native Kotlin/Compose UI)
- **Status:** Accepted
- **Decision:** Implement all domain logic, persistence, FTS5 search, Markdown parsing, recurrence/streak engine, and backup/export serialization in a Rust crate (`notes-you-core`). Build the Android UI natively in Kotlin with Jetpack Compose Material 3 Expressive.
- **Rationale:** Combines deterministic, testable, fast native core logic in Rust with first-class Android 16 support (Material 3 Expressive, Monet dynamic color, edge-to-edge, predictive back, and future Jetpack Glance widgets).

## ADR-002: SQLite + FTS5 via `rusqlite` (Bundled)
- **Status:** Accepted
- **Decision:** Use `rusqlite` with the `bundled` feature and SQLite FTS5 enabled, with versioned schema migrations (`PRAGMA user_version`).
- **Rationale:** Eliminates Android OS SQLite version inconsistencies across devices, guarantees FTS5 availability on `minSdk 26`, and keeps `cargo test` runnable identically on Linux x86_64 CI and `arm64-v8a` Android.

## ADR-003: UniFFI Library-Mode Bindings + `cargo-ndk` (`arm64-v8a` Only)
- **Status:** Accepted
- **Decision:** Expose `notes-you-core` via UniFFI (`cdylib` + proc-macro/scaffolding) and cross-compile only `aarch64-linux-android` (`arm64-v8a`) using `cargo-ndk`. Generate Kotlin bindings via `uniffi-bindgen generate <lib>.so --language kotlin`.
- **Rationale:** Fast CI builds, compact APK size tailored to modern arm64 devices (e.g., Xiaomi Redmi Note 14 4G / Android 16), and type-safe Kotlin bindings guaranteed to stay in sync with Rust exports.

## ADR-004: Material 3 Expressive Design System
- **Status:** Accepted
- **Decision:** Use `MaterialExpressiveTheme` with `MotionScheme.expressive()`, Monet dynamic color when enabled on Android 12+, fallback primary accent `#1D6A5B` (Sage/Teal Expressive), `Plus Jakarta Sans` typography, and three theme modes: `Light`, `Dark`, and `AMOLED Black` (`#000000` background/surface).
- **Rationale:** Matches product aesthetics while embracing modern Compose Material 3 Expressive APIs and OLED battery efficiency.

## ADR-005: Local Backup (JSON/SAF + Markdown) & Encryption-Ready Traits
- **Status:** Accepted
- **Decision:** v1 exports/imports full database snapshots as versioned JSON through Android Storage Access Framework (SAF) and exports notes/journal entries to `.md`. Rust core defines a `PayloadCodec` / `Cipher` boundary stub so AES-256-GCM/Argon2 or SQLCipher can be plugged in during v2 without changing the Android UI contract.
- **Rationale:** Delivers reliable offline portability without inflating v1 CI complexity with OpenSSL/SQLCipher cross-compilation.

## ADR-006: Hybrid Local Reminders (`AlarmManager` + `WorkManager` Fallback)
- **Status:** Accepted
- **Decision:** Schedule exact task reminders via `AlarmManager` when permitted, gracefully falling back to `WorkManager` when exact alarms are restricted or denied. Register a `BOOT_COMPLETED` receiver to reschedule active reminders from the Rust core.
- **Rationale:** Balances punctual reminders with Android 16 / HyperOS battery policies and avoids requiring exact-alarm permission unless the user actively sets reminders.

## ADR-007: Cloud-Only CI/CD & Rolling Debug Pre-Release APK
- **Status:** Accepted
- **Decision:** All verification, Rust `--release` ARM64 compilation, Android `./gradlew assembleDebug`, and distribution run on GitHub Actions (`.github/workflows/build-apk.yml`). Publish `notes-you-arm64-debug.apk` as both a workflow artifact and a rolling GitHub Pre-Release (`latest-debug`) with `permissions: contents: write`.
- **Rationale:** Enables 1-tap APK installation directly on mobile without a PC, local `adb`, or keystore setup during MVP development.
