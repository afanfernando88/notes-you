# Glossary — Notes You

| Term | Definition |
| --- | --- |
| **Note** | A Markdown document (short or long) stored locally with optional title, folder, color/label, pin state, archive state, and soft-delete trash state. |
| **Quick Capture (Inbox)** | Fast 1-tap entry point via the Expressive FAB to record an uncategorized note, task, or checklist item without leaving the current screen. |
| **To-Do List (Checklist)** | A standalone daily or custom ordered checklist of items supporting recurrence and drag-to-reorder. |
| **Task** | A structured actionable item with title, optional description, priority (`LOW`, `MEDIUM`, `HIGH`, `URGENT`), due date/time, optional reminder, subtasks, and status (`OPEN`, `COMPLETED`). |
| **Subtask** | A lightweight child checklist item belonging to a single parent Task. |
| **Journal Entry** | A dated reflection entry containing optional reflection prompt, mood rating (`1..5`), freeform Markdown body, and timestamp. |
| **Habit** | A recurring daily/weekly personal practice tracked with completion logs and computed streak metrics (`currentStreak`, `longestStreak`). |
| **Recurrence Rule** | Lightweight rule (`NONE`, `DAILY`, `WEEKDAYS`, `WEEKLY`, `MONTHLY`) evaluated by the Rust core to generate next occurrences for checklists, tasks, and habits. |
| **Today Dashboard** | The home tab summarizing today's focus: pending tasks due today, active habits with streak chips, quick journal mood/entry card, and recent pinned notes. |
| **Trash (Soft Delete)** | Deleted notes/items remain recoverable until permanently purged or emptied. |
| **FTS5 Index** | SQLite Full-Text Search 5 virtual table maintained by the Rust core for instant offline search across notes, tasks, and journal entries. |
| **Backup Snapshot** | A portable versioned JSON export containing all local entities (notes, folders, checklists, tasks, subtasks, journal entries, habits, logs, settings) via Android Storage Access Framework (SAF). |
| **Markdown Export** | Individual or bulk `.md` export with frontmatter metadata for interoperability. |
| **Material 3 Expressive** | Google's expressive design system featuring `MaterialExpressiveTheme`, `MotionScheme.expressive()` spring physics, dynamic color (Monet), shape morphing, edge-to-edge, and predictive back. |
| **AMOLED Black** | Optional dark surface theme using true `#000000` background for OLED displays while preserving accessible contrast. |
| **UniFFI Bridge** | Mozilla's Rust-to-Kotlin bindings generator exposing the `notes_you_core` cdylib (`arm64-v8a`) to Jetpack Compose ViewModels cleanly. |
