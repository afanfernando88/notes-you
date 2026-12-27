# Product Requirements Document (PRD) — Notes You

## 1. Product Vision
**Notes You** is an offline-first, local-first Android personal productivity and life companion combining **Notes**, **To-Do Lists**, **Journaling**, **Task Management**, and lightweight **Habit Tracking** in a single fast, expressive Material 3 app.

- **Platform:** Android (`arm64-v8a` / `aarch64-linux-android` only for MVP), `minSdk 26`, `targetSdk 36` (Android 16)
- **Package ID:** `com.notesyou.app`
- **Privacy:** 100% offline & local-first. Zero login, zero cloud sync, zero backend, zero telemetry, zero external API calls.

## 2. Core MVP Scope (v1)

### 2.1 Today Dashboard (`Today` Tab)
- Greeting & localized date header (respects EN/ID locale).
- Summary cards: Today's Tasks (due today / overdue), Active Habits quick check-in with streak counter, Today's Journal mood/prompt status, and Pinned Notes strip.
- Global instant search trigger powered by Rust SQLite FTS5.

### 2.2 Notes (`Notes` Tab)
- Create, edit, delete (soft delete to Trash), restore, permanently delete, archive/unarchive, pin/unpin.
- Folders/categories and color/label tags.
- Markdown editor with **separate Write & Preview toggle** + formatting toolbar (Bold, Italic, Heading, Checklist, Bullet List, Code).
- Instant full-text search (title + body + tags) via FTS5.
- Export single note or all notes to `.md`.

### 2.3 Tasks & To-Do Lists (`Tasks` Tab)
- **Task Management:** structured tasks with priority (`Low`, `Medium`, `High`, `Urgent`), due date/time, optional local reminder, subtasks, and views: `Today`, `Upcoming`, `All`, `Completed`.
- **To-Do Lists (Checklists):** daily & custom checklists with recurring rules (`Daily`, `Weekdays`, `Weekly`, `Monthly`) and drag-to-reorder.
- Clean segmented toggle between `Tasks` and `Lists`.

### 2.4 Journaling & Habits (`Journal` Tab)
- **Journaling:** daily entries with optional reflection prompts (localized EN/ID), mood tracker (5-state mood selector), Markdown write/preview, and chronological timeline/calendar view.
- **Habit Tracker:** create daily/weekday/weekly habits, 1-tap check-in, automatic current & longest streak calculation in Rust core.

### 2.5 Quick Capture (Expressive FAB)
- Persistent Expressive Floating Action Button on main tabs.
- Opens a quick modal bottom sheet to capture a Note, Task, Checklist item, or Journal note into the Inbox in seconds.

### 2.6 Local Backup & Export/Import
- **Full JSON Backup:** export and restore complete local state using Android Storage Access Framework (`ACTION_CREATE_DOCUMENT` / `ACTION_OPEN_DOCUMENT`).
- **Markdown Export:** export notes and journal entries as `.md` files.
- **Encryption-Ready Core:** Rust core exposes clean repository/codec traits so password-protected backup or SQLCipher can be added in v2 without rewriting UI.

### 2.7 Notifications & Local Reminders
- `AlarmManager` (optional exact alarm when permitted) with `WorkManager` fallback for task reminders and daily journal/habit nudges.
- Notification actions: *Mark Done* and *Snooze*.
- `RECEIVE_BOOT_COMPLETED` receiver to reschedule pending reminders after device reboot.
- Runtime `POST_NOTIFICATIONS` permission requested only when the user enables a reminder.

### 2.8 Localization, Theme & UX
- **Language:** Default **English (`en`)**, with in-app language switcher to **Bahasa Indonesia (`id`)** via official Android string resources & `AppCompatDelegate.setApplicationLocales` / per-app language config. No hardcoded UI strings. Localized date/day formatting.
- **Theme:** Light Mode, Dark Mode, and **AMOLED Black** (`#000000`).
- **Design System:** Material 3 Expressive (`MaterialExpressiveTheme`, `MotionScheme.expressive()` spring physics, dynamic color / Monet enabled by default).
- **Fallback Palette:** Sage/Teal Expressive (`#1D6A5B`).
- **Typography:** `Plus Jakarta Sans`.
- **Android 16 UX:** Edge-to-edge layout (`enableEdgeToEdge()`) and predictive back gesture support.

## 3. Navigation Structure
4 Bottom Navigation Tabs + Expressive FAB:
1. `Today`
2. `Notes`
3. `Tasks` (Tasks + To-Do Checklists)
4. `Journal` (Journal + Habit Tracker)
- `Settings` reachable from top app bar icon (Theme, AMOLED Black, Dynamic Color toggle, Language switcher EN/ID, Backup/Restore, Trash/Archive access).

## 4. Non-Goals (Out of Scope for v1)
- Cloud sync, user accounts, authentication, or backend APIs.
- x86 / armeabi-v7a ABI builds.
- Live inline WYSIWYG Markdown editor.
- Full encrypted database (SQLCipher) in v1.

## 5. Planned v2 Roadmap (Architecture-Ready)
- Home Screen Widgets (Jetpack Glance).
- Biometric App Lock (`BiometricPrompt`).
- Focus / Pomodoro Timer integrated with Tasks.
- Note-to-note backlinks (`[[wikilinks]]`).
- Password-encrypted backup archives (AES-256-GCM + Argon2) or SQLCipher.
