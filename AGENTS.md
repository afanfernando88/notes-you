# AGENTS.md — Notes You

## Project Overview
Offline-first Android personal productivity & life companion built with a **Rust core** (`notes-you-core` via UniFFI + `cargo-ndk`) and **native Kotlin + Jetpack Compose Material 3 Expressive** UI.

- **Package:** `com.notesyou.app`
- **Target ABI:** `arm64-v8a` (`aarch64-linux-android`) only
- **SDK:** `minSdk = 26`, `targetSdk = 36`
- **Default Language:** English (`en`), in-app switch to Bahasa Indonesia (`id`)
- **Theme:** Material 3 Expressive + Monet Dynamic Color + fallback `#1D6A5B` + `Plus Jakarta Sans` + Light / Dark / AMOLED Black

## Repository Layout
```text
notes-you/
├── .github/workflows/build-apk.yml
├── docs/
│   ├── GLOSSARY.md
│   ├── PRD.md
│   └── ADR.md
├── rust/
│   ├── Cargo.toml
│   └── notes-you-core/
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs          # UniFFI exports
│           ├── db.rs           # SQLite + FTS5 + migrations
│           ├── models.rs       # Domain models
│           ├── markdown.rs     # Markdown block/inline parser
│           ├── recurrence.rs   # Recurrence & habit streak engine
│           ├── backup.rs       # JSON snapshot & Markdown export + codec stub
│           └── service.rs      # Core repository & use-case service
├── android/
│   ├── settings.gradle.kts
│   ├── build.gradle.kts
│   ├── gradle/
│   └── app/
│       ├── build.gradle.kts
│       └── src/main/
│           ├── AndroidManifest.xml
│           ├── java/com/notesyou/app/
│           │   ├── ui/         # Theme, navigation, screens, components
│           │   ├── core/       # CoreProvider wrapping UniFFI
│           │   ├── reminder/   # AlarmManager / WorkManager / BootReceiver
│           │   └── data/       # DataStore preferences (theme, locale, etc.)
│           ├── jniLibs/arm64-v8a/libnotes_you_core.so
│           └── res/
│               ├── values/strings.xml      # English (default)
│               └── values-in/strings.xml   # Bahasa Indonesia
├── scripts/
│   └── build-rust-android.sh   # Builds arm64 .so & regenerates UniFFI Kotlin bindings
├── AGENTS.md
└── README.md
```

## Mandatory Quality Gates (Run Before Every Milestone Commit)
1. Rust formatting: `cargo fmt --check`
2. Rust linting: `cargo clippy --all-targets -- -D warnings`
3. Rust tests: `cargo test`
4. Android checks: Kotlin lint/compile/tests (`ktlintCheck` or Gradle `lintDebug` / `testDebugUnitTest`)
5. UniFFI sync: Ensure `scripts/build-rust-android.sh` keeps generated Kotlin bindings and `jniLibs/arm64-v8a/libnotes_you_core.so` in sync whenever `rust/notes-you-core/src/lib.rs` changes.

## Coding Conventions
- **Zero hardcoded UI strings:** Every visible string in Compose, notifications, and content descriptions must come from `res/values/strings.xml` and `res/values-in/strings.xml`.
- **Locale-safe dates:** Always format dates/days using the active app locale.
- **No network/cloud code:** Keep the app 100% offline-first. Do not add `INTERNET` permission.
- **Clean Rust core:** Keep business logic, FTS5 search, streak calculation, and recurrence evaluation inside `notes-you-core`, covered by unit tests.
- **CI/CD safety:**
  - `.github/workflows/build-apk.yml` must include `permissions: contents: write`.
  - Compile Rust core with `--release` for Android ARM64; package APK via `./gradlew assembleDebug`.
  - Rename APK to `notes-you-arm64-debug.apk` and publish to both Actions Artifact and rolling Pre-Release tag `latest-debug`.
- **Commit hygiene:** Commit and push only after all relevant checks pass. Never commit secrets or keystores.
