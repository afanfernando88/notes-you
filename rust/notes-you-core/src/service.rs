use crate::backup::{
    BACKUP_SCHEMA_VERSION, PlainJsonCodec, deserialize_backup, journal_to_markdown,
    note_to_markdown, serialize_backup,
};
use crate::db::{build_fts_query, initialize_database, remove_search_entry, upsert_search_entry};
use crate::error::{CoreError, CoreResult};
use crate::models::{
    BackupSnapshot, Checklist, ChecklistItem, Folder, Habit, HabitLog, JournalEntry, Note,
    RecurrenceRule, SearchEntityType, SearchHit, Subtask, Task, TaskPriority, TodaySummary,
};
use crate::recurrence::{calculate_streaks, format_iso_date, next_occurrence, parse_iso_date};
use chrono::Utc;
use rusqlite::{Connection, OptionalExtension, params};
use std::sync::Mutex;
use uuid::Uuid;

fn now_millis() -> i64 {
    Utc::now().timestamp_millis()
}

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

fn today_iso() -> String {
    Utc::now().date_naive().format("%Y-%m-%d").to_string()
}

#[derive(uniffi::Object)]
pub struct NotesYouCore {
    conn: Mutex<Connection>,
}

#[uniffi::export]
impl NotesYouCore {
    #[uniffi::constructor]
    pub fn open(db_path: String) -> CoreResult<Self> {
        let conn = if db_path == ":memory:" {
            Connection::open_in_memory()?
        } else {
            Connection::open(db_path)?
        };
        initialize_database(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    // ==================== TODAY DASHBOARD ====================

    pub fn get_today_summary(&self, date: String) -> CoreResult<TodaySummary> {
        let conn = self.lock_conn()?;
        let effective_date = if parse_iso_date(&date).is_some() {
            date
        } else {
            today_iso()
        };

        let all_open_tasks = Self::query_tasks(&conn, false)?;
        let due_tasks: Vec<Task> = all_open_tasks
            .iter()
            .filter(|t| {
                t.due_date
                    .as_deref()
                    .map(|d| d <= effective_date.as_str())
                    .unwrap_or(false)
            })
            .cloned()
            .collect();

        let habits = Self::query_habits(&conn, &effective_date)?;
        let completed_today_habits = habits.iter().filter(|h| h.completed_today).count() as i32;
        let today_journal = Self::query_journal_by_date(&conn, &effective_date)?;
        let all_notes = Self::query_notes(&conn, false, false, None)?;
        let pinned_notes: Vec<Note> = all_notes
            .iter()
            .filter(|n| n.is_pinned)
            .take(5)
            .cloned()
            .collect();

        Ok(TodaySummary {
            date: effective_date,
            due_tasks,
            habits,
            today_journal,
            pinned_notes,
            active_note_count: all_notes.len() as i32,
            open_task_count: all_open_tasks.len() as i32,
            completed_today_habits,
        })
    }

    // ==================== FOLDERS ====================

    pub fn create_folder(&self, name: String, color_hex: String) -> CoreResult<Folder> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidInput(
                "Folder name cannot be empty".into(),
            ));
        }
        let conn = self.lock_conn()?;
        let folder = Folder {
            id: new_id(),
            name: trimmed.to_string(),
            color_hex,
            created_at: now_millis(),
        };
        conn.execute(
            "INSERT INTO folders (id, name, color_hex, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![folder.id, folder.name, folder.color_hex, folder.created_at],
        )?;
        Ok(folder)
    }

    pub fn list_folders(&self) -> CoreResult<Vec<Folder>> {
        let conn = self.lock_conn()?;
        Self::query_folders(&conn)
    }

    pub fn delete_folder(&self, folder_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM folders WHERE id = ?1", params![folder_id])?;
        Ok(())
    }

    // ==================== NOTES ====================

    #[allow(clippy::too_many_arguments)]
    pub fn upsert_note(
        &self,
        id: Option<String>,
        title: String,
        body: String,
        folder_id: Option<String>,
        color_hex: Option<String>,
        tags: Vec<String>,
        is_pinned: bool,
    ) -> CoreResult<Note> {
        let conn = self.lock_conn()?;
        let now = now_millis();
        let note_id = id.unwrap_or_else(new_id);
        let tags_json = serde_json::to_string(&tags)?;

        let existing: Option<(i64, i32, i32)> = conn
            .query_row(
                "SELECT created_at, is_archived, is_trashed FROM notes WHERE id = ?1",
                params![note_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;

        let (created_at, is_archived, is_trashed) = existing.unwrap_or((now, 0, 0));

        conn.execute(
            "INSERT INTO notes (id, title, body, folder_id, color_hex, tags_json, is_pinned, is_archived, is_trashed, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET
               title = excluded.title,
               body = excluded.body,
               folder_id = excluded.folder_id,
               color_hex = excluded.color_hex,
               tags_json = excluded.tags_json,
               is_pinned = excluded.is_pinned,
               updated_at = excluded.updated_at",
            params![
                note_id,
                title,
                body,
                folder_id,
                color_hex,
                tags_json,
                i32::from(is_pinned),
                is_archived,
                is_trashed,
                created_at,
                now
            ],
        )?;

        if is_trashed == 0 {
            upsert_search_entry(&conn, "NOTE", &note_id, &title, &body, &tags.join(" "))?;
        }

        Ok(Note {
            id: note_id,
            title,
            body,
            folder_id,
            color_hex,
            tags,
            is_pinned,
            is_archived: is_archived != 0,
            is_trashed: is_trashed != 0,
            created_at,
            updated_at: now,
        })
    }

    pub fn list_notes(
        &self,
        include_archived: bool,
        include_trashed: bool,
        folder_id: Option<String>,
    ) -> CoreResult<Vec<Note>> {
        let conn = self.lock_conn()?;
        Self::query_notes(
            &conn,
            include_archived,
            include_trashed,
            folder_id.as_deref(),
        )
    }

    pub fn get_note(&self, note_id: String) -> CoreResult<Option<Note>> {
        let conn = self.lock_conn()?;
        Self::query_note_by_id(&conn, &note_id)
    }

    pub fn toggle_note_pin(&self, note_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE notes SET is_pinned = CASE WHEN is_pinned = 0 THEN 1 ELSE 0 END, updated_at = ?2 WHERE id = ?1",
            params![note_id, now_millis()],
        )?;
        Ok(())
    }

    pub fn set_note_archived(&self, note_id: String, archived: bool) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE notes SET is_archived = ?2, is_trashed = 0, updated_at = ?3 WHERE id = ?1",
            params![note_id, i32::from(archived), now_millis()],
        )?;
        Ok(())
    }

    pub fn trash_note(&self, note_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE notes SET is_trashed = 1, is_pinned = 0, updated_at = ?2 WHERE id = ?1",
            params![note_id, now_millis()],
        )?;
        remove_search_entry(&conn, "NOTE", &note_id)?;
        Ok(())
    }

    pub fn restore_note(&self, note_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE notes SET is_trashed = 0, updated_at = ?2 WHERE id = ?1",
            params![note_id, now_millis()],
        )?;
        if let Some(note) = Self::query_note_by_id(&conn, &note_id)? {
            upsert_search_entry(
                &conn,
                "NOTE",
                &note.id,
                &note.title,
                &note.body,
                &note.tags.join(" "),
            )?;
        }
        Ok(())
    }

    pub fn delete_note_forever(&self, note_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM notes WHERE id = ?1", params![note_id])?;
        remove_search_entry(&conn, "NOTE", &note_id)?;
        Ok(())
    }

    pub fn empty_trash(&self) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        let trashed_ids: Vec<String> = {
            let mut stmt = conn.prepare("SELECT id FROM notes WHERE is_trashed = 1")?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for id in trashed_ids {
            remove_search_entry(&conn, "NOTE", &id)?;
        }
        conn.execute("DELETE FROM notes WHERE is_trashed = 1", [])?;
        Ok(())
    }

    // ==================== TASKS ====================

    #[allow(clippy::too_many_arguments)]
    pub fn upsert_task(
        &self,
        id: Option<String>,
        title: String,
        description: String,
        priority: TaskPriority,
        due_date: Option<String>,
        reminder_at: Option<i64>,
        recurrence: RecurrenceRule,
    ) -> CoreResult<Task> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidInput("Task title cannot be empty".into()));
        }
        let conn = self.lock_conn()?;
        let now = now_millis();
        let task_id = id.unwrap_or_else(new_id);

        let existing: Option<(i64, i32, Option<i64>)> = conn
            .query_row(
                "SELECT created_at, is_completed, completed_at FROM tasks WHERE id = ?1",
                params![task_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;

        let (created_at, is_completed, completed_at) = existing.unwrap_or((now, 0, None));

        conn.execute(
            "INSERT INTO tasks (id, title, description, priority, due_date, reminder_at, recurrence, is_completed, completed_at, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
             ON CONFLICT(id) DO UPDATE SET
               title = excluded.title,
               description = excluded.description,
               priority = excluded.priority,
               due_date = excluded.due_date,
               reminder_at = excluded.reminder_at,
               recurrence = excluded.recurrence,
               updated_at = excluded.updated_at",
            params![
                task_id,
                trimmed,
                description,
                priority.as_str(),
                due_date,
                reminder_at,
                recurrence.as_str(),
                is_completed,
                completed_at,
                created_at,
                now
            ],
        )?;

        upsert_search_entry(
            &conn,
            "TASK",
            &task_id,
            trimmed,
            &description,
            priority.as_str(),
        )?;
        let subtasks = Self::query_subtasks(&conn, &task_id)?;

        Ok(Task {
            id: task_id,
            title: trimmed.to_string(),
            description,
            priority,
            due_date,
            reminder_at,
            recurrence,
            is_completed: is_completed != 0,
            completed_at,
            subtasks,
            created_at,
            updated_at: now,
        })
    }

    pub fn list_tasks(&self, include_completed: bool) -> CoreResult<Vec<Task>> {
        let conn = self.lock_conn()?;
        Self::query_tasks(&conn, include_completed)
    }

    pub fn toggle_task_completed(
        &self,
        task_id: String,
        completed: bool,
    ) -> CoreResult<Option<Task>> {
        let conn = self.lock_conn()?;
        let now = now_millis();
        let completed_at = if completed { Some(now) } else { None };
        conn.execute(
            "UPDATE tasks SET is_completed = ?2, completed_at = ?3, updated_at = ?4 WHERE id = ?1",
            params![task_id, i32::from(completed), completed_at, now],
        )?;

        // Spawn next occurrence when completing a recurring task
        if completed
            && let Some(task) = Self::query_task_by_id(&conn, &task_id)?
            && task.recurrence != RecurrenceRule::None
        {
            let base_date = task
                .due_date
                .as_deref()
                .and_then(parse_iso_date)
                .unwrap_or_else(|| Utc::now().date_naive());
            if let Some(next_date) = next_occurrence(base_date, task.recurrence) {
                let next_id = new_id();
                let next_due = format_iso_date(next_date);
                conn.execute(
                    "INSERT INTO tasks (id, title, description, priority, due_date, reminder_at, recurrence, is_completed, completed_at, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6, 0, NULL, ?7, ?7)",
                    params![
                        next_id,
                        task.title,
                        task.description,
                        task.priority.as_str(),
                        next_due,
                        task.recurrence.as_str(),
                        now
                    ],
                )?;
                upsert_search_entry(
                    &conn,
                    "TASK",
                    &next_id,
                    &task.title,
                    &task.description,
                    task.priority.as_str(),
                )?;
                return Self::query_task_by_id(&conn, &next_id);
            }
        }
        Ok(None)
    }

    pub fn delete_task(&self, task_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM tasks WHERE id = ?1", params![task_id])?;
        remove_search_entry(&conn, "TASK", &task_id)?;
        Ok(())
    }

    pub fn add_subtask(&self, task_id: String, title: String) -> CoreResult<Subtask> {
        let conn = self.lock_conn()?;
        let max_order: i32 = conn.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) FROM subtasks WHERE task_id = ?1",
            params![task_id],
            |r| r.get(0),
        )?;
        let subtask = Subtask {
            id: new_id(),
            task_id,
            title,
            is_done: false,
            sort_order: max_order + 1,
        };
        conn.execute(
            "INSERT INTO subtasks (id, task_id, title, is_done, sort_order) VALUES (?1, ?2, ?3, 0, ?4)",
            params![subtask.id, subtask.task_id, subtask.title, subtask.sort_order],
        )?;
        Ok(subtask)
    }

    pub fn toggle_subtask(&self, subtask_id: String, done: bool) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE subtasks SET is_done = ?2 WHERE id = ?1",
            params![subtask_id, i32::from(done)],
        )?;
        Ok(())
    }

    pub fn delete_subtask(&self, subtask_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM subtasks WHERE id = ?1", params![subtask_id])?;
        Ok(())
    }

    // ==================== CHECKLISTS (TO-DO LISTS) ====================

    pub fn create_checklist(
        &self,
        title: String,
        recurrence: RecurrenceRule,
    ) -> CoreResult<Checklist> {
        let conn = self.lock_conn()?;
        let now = now_millis();
        let checklist = Checklist {
            id: new_id(),
            title,
            recurrence,
            items: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        conn.execute(
            "INSERT INTO checklists (id, title, recurrence, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                checklist.id,
                checklist.title,
                checklist.recurrence.as_str(),
                now,
                now
            ],
        )?;
        Ok(checklist)
    }

    pub fn list_checklists(&self) -> CoreResult<Vec<Checklist>> {
        let conn = self.lock_conn()?;
        Self::query_checklists(&conn)
    }

    pub fn delete_checklist(&self, list_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM checklists WHERE id = ?1", params![list_id])?;
        Ok(())
    }

    pub fn add_checklist_item(&self, list_id: String, text: String) -> CoreResult<ChecklistItem> {
        let conn = self.lock_conn()?;
        let max_order: i32 = conn.query_row(
            "SELECT COALESCE(MAX(sort_order), -1) FROM checklist_items WHERE list_id = ?1",
            params![list_id],
            |r| r.get(0),
        )?;
        let item = ChecklistItem {
            id: new_id(),
            list_id,
            text,
            is_checked: false,
            sort_order: max_order + 1,
        };
        conn.execute(
            "INSERT INTO checklist_items (id, list_id, text, is_checked, sort_order) VALUES (?1, ?2, ?3, 0, ?4)",
            params![item.id, item.list_id, item.text, item.sort_order],
        )?;
        Ok(item)
    }

    pub fn toggle_checklist_item(&self, item_id: String, checked: bool) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE checklist_items SET is_checked = ?2 WHERE id = ?1",
            params![item_id, i32::from(checked)],
        )?;
        Ok(())
    }

    pub fn reorder_checklist_items(
        &self,
        list_id: String,
        ordered_item_ids: Vec<String>,
    ) -> CoreResult<()> {
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;
        for (idx, item_id) in ordered_item_ids.iter().enumerate() {
            tx.execute(
                "UPDATE checklist_items SET sort_order = ?1 WHERE id = ?2 AND list_id = ?3",
                params![idx as i32, item_id, list_id],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn delete_checklist_item(&self, item_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM checklist_items WHERE id = ?1",
            params![item_id],
        )?;
        Ok(())
    }

    pub fn reset_checklist(&self, list_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "UPDATE checklist_items SET is_checked = 0 WHERE list_id = ?1",
            params![list_id],
        )?;
        Ok(())
    }

    // ==================== JOURNAL ====================

    pub fn upsert_journal_entry(
        &self,
        entry_date: String,
        prompt: Option<String>,
        mood: i32,
        body: String,
    ) -> CoreResult<JournalEntry> {
        if parse_iso_date(&entry_date).is_none() {
            return Err(CoreError::InvalidInput(format!(
                "Invalid ISO date: {entry_date}"
            )));
        }
        let clamped_mood = mood.clamp(1, 5);
        let conn = self.lock_conn()?;
        let now = now_millis();

        let existing: Option<(String, i64)> = conn
            .query_row(
                "SELECT id, created_at FROM journal_entries WHERE entry_date = ?1",
                params![entry_date],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;

        let (id, created_at) = existing.unwrap_or_else(|| (new_id(), now));

        conn.execute(
            "INSERT INTO journal_entries (id, entry_date, prompt, mood, body, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(entry_date) DO UPDATE SET
               prompt = excluded.prompt,
               mood = excluded.mood,
               body = excluded.body,
               updated_at = excluded.updated_at",
            params![id, entry_date, prompt, clamped_mood, body, created_at, now],
        )?;

        upsert_search_entry(
            &conn,
            "JOURNAL",
            &id,
            &entry_date,
            &body,
            prompt.as_deref().unwrap_or(""),
        )?;

        Ok(JournalEntry {
            id,
            entry_date,
            prompt,
            mood: clamped_mood,
            body,
            created_at,
            updated_at: now,
        })
    }

    pub fn list_journal_entries(&self) -> CoreResult<Vec<JournalEntry>> {
        let conn = self.lock_conn()?;
        Self::query_journal_entries(&conn)
    }

    pub fn delete_journal_entry(&self, entry_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute(
            "DELETE FROM journal_entries WHERE id = ?1",
            params![entry_id],
        )?;
        remove_search_entry(&conn, "JOURNAL", &entry_id)?;
        Ok(())
    }

    // ==================== HABITS ====================

    pub fn create_habit(
        &self,
        title: String,
        recurrence: RecurrenceRule,
        color_hex: String,
    ) -> CoreResult<Habit> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidInput(
                "Habit title cannot be empty".into(),
            ));
        }
        let conn = self.lock_conn()?;
        let now = now_millis();
        let id = new_id();
        conn.execute(
            "INSERT INTO habits (id, title, recurrence, color_hex, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, trimmed, recurrence.as_str(), color_hex, now],
        )?;
        Ok(Habit {
            id,
            title: trimmed.to_string(),
            recurrence,
            color_hex,
            completed_today: false,
            current_streak: 0,
            longest_streak: 0,
            created_at: now,
        })
    }

    pub fn list_habits(&self, today: String) -> CoreResult<Vec<Habit>> {
        let conn = self.lock_conn()?;
        let effective = if parse_iso_date(&today).is_some() {
            today
        } else {
            today_iso()
        };
        Self::query_habits(&conn, &effective)
    }

    pub fn toggle_habit_log(&self, habit_id: String, date: String) -> CoreResult<bool> {
        if parse_iso_date(&date).is_none() {
            return Err(CoreError::InvalidInput(format!("Invalid ISO date: {date}")));
        }
        let conn = self.lock_conn()?;
        let exists: Option<i32> = conn
            .query_row(
                "SELECT 1 FROM habit_logs WHERE habit_id = ?1 AND log_date = ?2",
                params![habit_id, date],
                |r| r.get(0),
            )
            .optional()?;

        if exists.is_some() {
            conn.execute(
                "DELETE FROM habit_logs WHERE habit_id = ?1 AND log_date = ?2",
                params![habit_id, date],
            )?;
            Ok(false)
        } else {
            conn.execute(
                "INSERT INTO habit_logs (habit_id, log_date) VALUES (?1, ?2)",
                params![habit_id, date],
            )?;
            Ok(true)
        }
    }

    pub fn delete_habit(&self, habit_id: String) -> CoreResult<()> {
        let conn = self.lock_conn()?;
        conn.execute("DELETE FROM habits WHERE id = ?1", params![habit_id])?;
        Ok(())
    }

    // ==================== FTS5 SEARCH ====================

    pub fn search(&self, query: String, limit: u32) -> CoreResult<Vec<SearchHit>> {
        let Some(fts_query) = build_fts_query(&query) else {
            return Ok(Vec::new());
        };
        let conn = self.lock_conn()?;
        let mut stmt = conn.prepare(
            "SELECT entity_type, entity_id, title, snippet(search_index, 3, '', '', '…', 16)
             FROM search_index
             WHERE search_index MATCH ?1
             ORDER BY rank
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![fts_query, i64::from(limit.clamp(1, 100))], |row| {
            let et: String = row.get(0)?;
            let entity_type = match et.as_str() {
                "TASK" => SearchEntityType::Task,
                "JOURNAL" => SearchEntityType::Journal,
                _ => SearchEntityType::Note,
            };
            Ok(SearchHit {
                entity_type,
                entity_id: row.get(1)?,
                title: row.get(2)?,
                snippet: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    // ==================== BACKUP & EXPORT ====================

    pub fn export_backup_json(&self) -> CoreResult<String> {
        let conn = self.lock_conn()?;
        let snapshot = BackupSnapshot {
            schema_version: BACKUP_SCHEMA_VERSION,
            exported_at: now_millis(),
            folders: Self::query_folders(&conn)?,
            notes: Self::query_all_notes(&conn)?,
            tasks: Self::query_tasks(&conn, true)?,
            checklists: Self::query_checklists(&conn)?,
            journal_entries: Self::query_journal_entries(&conn)?,
            habits: Self::query_habits(&conn, &today_iso())?,
            habit_logs: Self::query_all_habit_logs(&conn)?,
        };
        serialize_backup(&snapshot, &PlainJsonCodec)
    }

    pub fn import_backup_json(&self, json_payload: String) -> CoreResult<()> {
        let snapshot = deserialize_backup(&json_payload, &PlainJsonCodec)?;
        let mut conn = self.lock_conn()?;
        let tx = conn.transaction()?;

        tx.execute_batch(
            "
            DELETE FROM search_index;
            DELETE FROM habit_logs;
            DELETE FROM habits;
            DELETE FROM journal_entries;
            DELETE FROM checklist_items;
            DELETE FROM checklists;
            DELETE FROM subtasks;
            DELETE FROM tasks;
            DELETE FROM notes;
            DELETE FROM folders;
            ",
        )?;

        for f in &snapshot.folders {
            tx.execute(
                "INSERT INTO folders (id, name, color_hex, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![f.id, f.name, f.color_hex, f.created_at],
            )?;
        }

        for n in &snapshot.notes {
            let tags_json = serde_json::to_string(&n.tags)?;
            tx.execute(
                "INSERT INTO notes (id, title, body, folder_id, color_hex, tags_json, is_pinned, is_archived, is_trashed, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    n.id,
                    n.title,
                    n.body,
                    n.folder_id,
                    n.color_hex,
                    tags_json,
                    i32::from(n.is_pinned),
                    i32::from(n.is_archived),
                    i32::from(n.is_trashed),
                    n.created_at,
                    n.updated_at
                ],
            )?;
            if !n.is_trashed {
                upsert_search_entry(&tx, "NOTE", &n.id, &n.title, &n.body, &n.tags.join(" "))?;
            }
        }

        for t in &snapshot.tasks {
            tx.execute(
                "INSERT INTO tasks (id, title, description, priority, due_date, reminder_at, recurrence, is_completed, completed_at, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    t.id,
                    t.title,
                    t.description,
                    t.priority.as_str(),
                    t.due_date,
                    t.reminder_at,
                    t.recurrence.as_str(),
                    i32::from(t.is_completed),
                    t.completed_at,
                    t.created_at,
                    t.updated_at
                ],
            )?;
            upsert_search_entry(
                &tx,
                "TASK",
                &t.id,
                &t.title,
                &t.description,
                t.priority.as_str(),
            )?;
            for s in &t.subtasks {
                tx.execute(
                    "INSERT INTO subtasks (id, task_id, title, is_done, sort_order) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![s.id, s.task_id, s.title, i32::from(s.is_done), s.sort_order],
                )?;
            }
        }

        for c in &snapshot.checklists {
            tx.execute(
                "INSERT INTO checklists (id, title, recurrence, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![c.id, c.title, c.recurrence.as_str(), c.created_at, c.updated_at],
            )?;
            for item in &c.items {
                tx.execute(
                    "INSERT INTO checklist_items (id, list_id, text, is_checked, sort_order) VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![item.id, item.list_id, item.text, i32::from(item.is_checked), item.sort_order],
                )?;
            }
        }

        for j in &snapshot.journal_entries {
            tx.execute(
                "INSERT INTO journal_entries (id, entry_date, prompt, mood, body, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![j.id, j.entry_date, j.prompt, j.mood, j.body, j.created_at, j.updated_at],
            )?;
            upsert_search_entry(
                &tx,
                "JOURNAL",
                &j.id,
                &j.entry_date,
                &j.body,
                j.prompt.as_deref().unwrap_or(""),
            )?;
        }

        for h in &snapshot.habits {
            tx.execute(
                "INSERT INTO habits (id, title, recurrence, color_hex, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![h.id, h.title, h.recurrence.as_str(), h.color_hex, h.created_at],
            )?;
        }

        for l in &snapshot.habit_logs {
            tx.execute(
                "INSERT INTO habit_logs (habit_id, log_date) VALUES (?1, ?2)",
                params![l.habit_id, l.log_date],
            )?;
        }

        tx.commit()?;
        Ok(())
    }

    pub fn export_note_markdown(&self, note_id: String) -> CoreResult<String> {
        let conn = self.lock_conn()?;
        let note = Self::query_note_by_id(&conn, &note_id)?
            .ok_or_else(|| CoreError::NotFound(format!("Note {note_id}")))?;
        Ok(note_to_markdown(&note))
    }

    pub fn export_journal_markdown(&self, entry_date: String) -> CoreResult<String> {
        let conn = self.lock_conn()?;
        let entry = Self::query_journal_by_date(&conn, &entry_date)?
            .ok_or_else(|| CoreError::NotFound(format!("Journal {entry_date}")))?;
        Ok(journal_to_markdown(&entry))
    }
}

// ==================== INTERNAL HELPERS ====================

impl NotesYouCore {
    fn lock_conn(&self) -> CoreResult<std::sync::MutexGuard<'_, Connection>> {
        self.conn
            .lock()
            .map_err(|_| CoreError::Lock("Database mutex poisoned".into()))
    }

    fn query_folders(conn: &Connection) -> CoreResult<Vec<Folder>> {
        let mut stmt =
            conn.prepare("SELECT id, name, color_hex, created_at FROM folders ORDER BY name ASC")?;
        let rows = stmt.query_map([], |row| {
            Ok(Folder {
                id: row.get(0)?,
                name: row.get(1)?,
                color_hex: row.get(2)?,
                created_at: row.get(3)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn map_note_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Note> {
        let tags_json: String = row.get(5)?;
        let tags: Vec<String> = serde_json::from_str(&tags_json).unwrap_or_default();
        Ok(Note {
            id: row.get(0)?,
            title: row.get(1)?,
            body: row.get(2)?,
            folder_id: row.get(3)?,
            color_hex: row.get(4)?,
            tags,
            is_pinned: row.get::<_, i32>(6)? != 0,
            is_archived: row.get::<_, i32>(7)? != 0,
            is_trashed: row.get::<_, i32>(8)? != 0,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
        })
    }

    fn query_note_by_id(conn: &Connection, note_id: &str) -> CoreResult<Option<Note>> {
        Ok(conn
            .query_row(
                "SELECT id, title, body, folder_id, color_hex, tags_json, is_pinned, is_archived, is_trashed, created_at, updated_at
                 FROM notes WHERE id = ?1",
                params![note_id],
                Self::map_note_row,
            )
            .optional()?)
    }

    fn query_all_notes(conn: &Connection) -> CoreResult<Vec<Note>> {
        let mut stmt = conn.prepare(
            "SELECT id, title, body, folder_id, color_hex, tags_json, is_pinned, is_archived, is_trashed, created_at, updated_at
             FROM notes ORDER BY is_pinned DESC, updated_at DESC",
        )?;
        let rows = stmt.query_map([], Self::map_note_row)?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn query_notes(
        conn: &Connection,
        include_archived: bool,
        include_trashed: bool,
        folder_id: Option<&str>,
    ) -> CoreResult<Vec<Note>> {
        let mut notes = Self::query_all_notes(conn)?;
        notes.retain(|n| {
            if include_trashed {
                if !n.is_trashed {
                    return false;
                }
            } else if n.is_trashed {
                return false;
            }
            if !include_archived && n.is_archived {
                return false;
            }
            if let Some(fid) = folder_id
                && n.folder_id.as_deref() != Some(fid)
            {
                return false;
            }
            true
        });
        Ok(notes)
    }

    fn query_subtasks(conn: &Connection, task_id: &str) -> CoreResult<Vec<Subtask>> {
        let mut stmt = conn.prepare(
            "SELECT id, task_id, title, is_done, sort_order FROM subtasks WHERE task_id = ?1 ORDER BY sort_order ASC",
        )?;
        let rows = stmt.query_map(params![task_id], |row| {
            Ok(Subtask {
                id: row.get(0)?,
                task_id: row.get(1)?,
                title: row.get(2)?,
                is_done: row.get::<_, i32>(3)? != 0,
                sort_order: row.get(4)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn query_task_by_id(conn: &Connection, task_id: &str) -> CoreResult<Option<Task>> {
        let mut stmt = conn.prepare(
            "SELECT id, title, description, priority, due_date, reminder_at, recurrence, is_completed, completed_at, created_at, updated_at
             FROM tasks WHERE id = ?1",
        )?;
        let task = stmt
            .query_row(params![task_id], |row| {
                let id: String = row.get(0)?;
                let priority_str: String = row.get(3)?;
                let rec_str: String = row.get(6)?;
                Ok(Task {
                    id,
                    title: row.get(1)?,
                    description: row.get(2)?,
                    priority: TaskPriority::from_db(&priority_str),
                    due_date: row.get(4)?,
                    reminder_at: row.get(5)?,
                    recurrence: RecurrenceRule::from_db(&rec_str),
                    is_completed: row.get::<_, i32>(7)? != 0,
                    completed_at: row.get(8)?,
                    subtasks: Vec::new(),
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            })
            .optional()?;
        match task {
            Some(mut t) => {
                t.subtasks = Self::query_subtasks(conn, &t.id)?;
                Ok(Some(t))
            }
            None => Ok(None),
        }
    }

    fn query_tasks(conn: &Connection, include_completed: bool) -> CoreResult<Vec<Task>> {
        let sql = if include_completed {
            "SELECT id, title, description, priority, due_date, reminder_at, recurrence, is_completed, completed_at, created_at, updated_at FROM tasks"
        } else {
            "SELECT id, title, description, priority, due_date, reminder_at, recurrence, is_completed, completed_at, created_at, updated_at FROM tasks WHERE is_completed = 0"
        };
        let mut stmt = conn.prepare(sql)?;
        let mut tasks = stmt
            .query_map([], |row| {
                let priority_str: String = row.get(3)?;
                let rec_str: String = row.get(6)?;
                Ok(Task {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    description: row.get(2)?,
                    priority: TaskPriority::from_db(&priority_str),
                    due_date: row.get(4)?,
                    reminder_at: row.get(5)?,
                    recurrence: RecurrenceRule::from_db(&rec_str),
                    is_completed: row.get::<_, i32>(7)? != 0,
                    completed_at: row.get(8)?,
                    subtasks: Vec::new(),
                    created_at: row.get(9)?,
                    updated_at: row.get(10)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        for t in &mut tasks {
            t.subtasks = Self::query_subtasks(conn, &t.id)?;
        }

        tasks.sort_by(|a, b| {
            a.is_completed
                .cmp(&b.is_completed)
                .then_with(|| a.due_date.cmp(&b.due_date))
                .then_with(|| a.priority.sort_weight().cmp(&b.priority.sort_weight()))
                .then_with(|| b.updated_at.cmp(&a.updated_at))
        });

        Ok(tasks)
    }

    fn query_checklists(conn: &Connection) -> CoreResult<Vec<Checklist>> {
        let mut stmt = conn.prepare(
            "SELECT id, title, recurrence, created_at, updated_at FROM checklists ORDER BY updated_at DESC",
        )?;
        let mut lists = stmt
            .query_map([], |row| {
                let rec: String = row.get(2)?;
                Ok(Checklist {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    recurrence: RecurrenceRule::from_db(&rec),
                    items: Vec::new(),
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        for list in &mut lists {
            let mut item_stmt = conn.prepare(
                "SELECT id, list_id, text, is_checked, sort_order FROM checklist_items WHERE list_id = ?1 ORDER BY sort_order ASC",
            )?;
            let items = item_stmt
                .query_map(params![list.id], |row| {
                    Ok(ChecklistItem {
                        id: row.get(0)?,
                        list_id: row.get(1)?,
                        text: row.get(2)?,
                        is_checked: row.get::<_, i32>(3)? != 0,
                        sort_order: row.get(4)?,
                    })
                })?
                .collect::<Result<Vec<_>, _>>()?;
            list.items = items;
        }
        Ok(lists)
    }

    fn query_journal_by_date(
        conn: &Connection,
        entry_date: &str,
    ) -> CoreResult<Option<JournalEntry>> {
        Ok(conn
            .query_row(
                "SELECT id, entry_date, prompt, mood, body, created_at, updated_at FROM journal_entries WHERE entry_date = ?1",
                params![entry_date],
                |row| {
                    Ok(JournalEntry {
                        id: row.get(0)?,
                        entry_date: row.get(1)?,
                        prompt: row.get(2)?,
                        mood: row.get(3)?,
                        body: row.get(4)?,
                        created_at: row.get(5)?,
                        updated_at: row.get(6)?,
                    })
                },
            )
            .optional()?)
    }

    fn query_journal_entries(conn: &Connection) -> CoreResult<Vec<JournalEntry>> {
        let mut stmt = conn.prepare(
            "SELECT id, entry_date, prompt, mood, body, created_at, updated_at FROM journal_entries ORDER BY entry_date DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(JournalEntry {
                id: row.get(0)?,
                entry_date: row.get(1)?,
                prompt: row.get(2)?,
                mood: row.get(3)?,
                body: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }

    fn query_habits(conn: &Connection, today: &str) -> CoreResult<Vec<Habit>> {
        let today_date = parse_iso_date(today).unwrap_or_else(|| Utc::now().date_naive());
        let mut stmt = conn.prepare(
            "SELECT id, title, recurrence, color_hex, created_at FROM habits ORDER BY created_at ASC",
        )?;
        let mut habits = stmt
            .query_map([], |row| {
                let rec: String = row.get(2)?;
                Ok(Habit {
                    id: row.get(0)?,
                    title: row.get(1)?,
                    recurrence: RecurrenceRule::from_db(&rec),
                    color_hex: row.get(3)?,
                    completed_today: false,
                    current_streak: 0,
                    longest_streak: 0,
                    created_at: row.get(4)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        for habit in &mut habits {
            let mut log_stmt = conn.prepare(
                "SELECT log_date FROM habit_logs WHERE habit_id = ?1 ORDER BY log_date ASC",
            )?;
            let dates = log_stmt
                .query_map(params![habit.id], |r| r.get::<_, String>(0))?
                .collect::<Result<Vec<_>, _>>()?;
            habit.completed_today = dates.iter().any(|d| d == today);
            let (current, longest) = calculate_streaks(&dates, today_date, habit.recurrence);
            habit.current_streak = current;
            habit.longest_streak = longest;
        }
        Ok(habits)
    }

    fn query_all_habit_logs(conn: &Connection) -> CoreResult<Vec<HabitLog>> {
        let mut stmt = conn.prepare("SELECT habit_id, log_date FROM habit_logs")?;
        let rows = stmt.query_map([], |row| {
            Ok(HabitLog {
                habit_id: row.get(0)?,
                log_date: row.get(1)?,
            })
        })?;
        Ok(rows.collect::<Result<Vec<_>, _>>()?)
    }
}
