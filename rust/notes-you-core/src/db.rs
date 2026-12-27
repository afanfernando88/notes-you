use crate::error::CoreResult;
use rusqlite::Connection;

pub const LATEST_SCHEMA_VERSION: i32 = 1;

pub fn initialize_database(conn: &Connection) -> CoreResult<()> {
    conn.execute_batch(
        "
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;
        PRAGMA synchronous = NORMAL;
        ",
    )?;

    let current_version: i32 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if current_version < 1 {
        apply_v1_schema(conn)?;
        conn.pragma_update(None, "user_version", LATEST_SCHEMA_VERSION)?;
    }

    Ok(())
}

fn apply_v1_schema(conn: &Connection) -> CoreResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS folders (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            color_hex TEXT NOT NULL,
            created_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS notes (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            body TEXT NOT NULL,
            folder_id TEXT REFERENCES folders(id) ON DELETE SET NULL,
            color_hex TEXT,
            tags_json TEXT NOT NULL DEFAULT '[]',
            is_pinned INTEGER NOT NULL DEFAULT 0,
            is_archived INTEGER NOT NULL DEFAULT 0,
            is_trashed INTEGER NOT NULL DEFAULT 0,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            priority TEXT NOT NULL DEFAULT 'MEDIUM',
            due_date TEXT,
            reminder_at INTEGER,
            recurrence TEXT NOT NULL DEFAULT 'NONE',
            is_completed INTEGER NOT NULL DEFAULT 0,
            completed_at INTEGER,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS subtasks (
            id TEXT PRIMARY KEY,
            task_id TEXT NOT NULL REFERENCES tasks(id) ON DELETE CASCADE,
            title TEXT NOT NULL,
            is_done INTEGER NOT NULL DEFAULT 0,
            sort_order INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS checklists (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            recurrence TEXT NOT NULL DEFAULT 'NONE',
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS checklist_items (
            id TEXT PRIMARY KEY,
            list_id TEXT NOT NULL REFERENCES checklists(id) ON DELETE CASCADE,
            text TEXT NOT NULL,
            is_checked INTEGER NOT NULL DEFAULT 0,
            sort_order INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS journal_entries (
            id TEXT PRIMARY KEY,
            entry_date TEXT NOT NULL UNIQUE,
            prompt TEXT,
            mood INTEGER NOT NULL DEFAULT 3,
            body TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS habits (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            recurrence TEXT NOT NULL DEFAULT 'DAILY',
            color_hex TEXT NOT NULL DEFAULT '#1D6A5B',
            created_at INTEGER NOT NULL
        );

        CREATE TABLE IF NOT EXISTS habit_logs (
            habit_id TEXT NOT NULL REFERENCES habits(id) ON DELETE CASCADE,
            log_date TEXT NOT NULL,
            PRIMARY KEY (habit_id, log_date)
        );

        CREATE INDEX IF NOT EXISTS idx_notes_flags ON notes(is_trashed, is_archived, is_pinned, updated_at);
        CREATE INDEX IF NOT EXISTS idx_tasks_due ON tasks(is_completed, due_date);
        CREATE INDEX IF NOT EXISTS idx_journal_date ON journal_entries(entry_date DESC);

        -- Unified FTS5 virtual table for instant offline full-text search
        CREATE VIRTUAL TABLE IF NOT EXISTS search_index USING fts5(
            entity_type UNINDEXED,
            entity_id UNINDEXED,
            title,
            body,
            tags,
            tokenize = 'unicode61 remove_diacritics 2'
        );
        ",
    )?;
    Ok(())
}

pub fn upsert_search_entry(
    conn: &Connection,
    entity_type: &str,
    entity_id: &str,
    title: &str,
    body: &str,
    tags: &str,
) -> CoreResult<()> {
    conn.execute(
        "DELETE FROM search_index WHERE entity_type = ?1 AND entity_id = ?2",
        (entity_type, entity_id),
    )?;
    conn.execute(
        "INSERT INTO search_index (entity_type, entity_id, title, body, tags) VALUES (?1, ?2, ?3, ?4, ?5)",
        (entity_type, entity_id, title, body, tags),
    )?;
    Ok(())
}

pub fn remove_search_entry(
    conn: &Connection,
    entity_type: &str,
    entity_id: &str,
) -> CoreResult<()> {
    conn.execute(
        "DELETE FROM search_index WHERE entity_type = ?1 AND entity_id = ?2",
        (entity_type, entity_id),
    )?;
    Ok(())
}

/// Converts raw user query into a safe FTS5 prefix query.
pub fn build_fts_query(raw: &str) -> Option<String> {
    let tokens: Vec<String> = raw
        .split_whitespace()
        .map(|t| {
            t.chars()
                .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
                .collect::<String>()
        })
        .filter(|t| !t.is_empty())
        .map(|t| format!("\"{t}\"*"))
        .collect();

    if tokens.is_empty() {
        None
    } else {
        Some(tokens.join(" AND "))
    }
}
