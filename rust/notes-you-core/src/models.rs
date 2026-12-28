use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Enum)]
pub enum TaskPriority {
    Low,
    Medium,
    High,
    Urgent,
}

impl TaskPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Low => "LOW",
            Self::Medium => "MEDIUM",
            Self::High => "HIGH",
            Self::Urgent => "URGENT",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "URGENT" => Self::Urgent,
            "HIGH" => Self::High,
            "LOW" => Self::Low,
            _ => Self::Medium,
        }
    }

    pub fn sort_weight(&self) -> i32 {
        match self {
            Self::Urgent => 0,
            Self::High => 1,
            Self::Medium => 2,
            Self::Low => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Enum)]
pub enum RecurrenceRule {
    None,
    Daily,
    Weekdays,
    Weekly,
    Monthly,
}

impl RecurrenceRule {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Daily => "DAILY",
            Self::Weekdays => "WEEKDAYS",
            Self::Weekly => "WEEKLY",
            Self::Monthly => "MONTHLY",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "DAILY" => Self::Daily,
            "WEEKDAYS" => Self::Weekdays,
            "WEEKLY" => Self::Weekly,
            "MONTHLY" => Self::Monthly,
            _ => Self::None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct Folder {
    pub id: String,
    pub name: String,
    pub color_hex: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub body: String,
    pub folder_id: Option<String>,
    pub color_hex: Option<String>,
    pub tags: Vec<String>,
    pub is_pinned: bool,
    pub is_archived: bool,
    pub is_trashed: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct Subtask {
    pub id: String,
    pub task_id: String,
    pub title: String,
    pub is_done: bool,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub priority: TaskPriority,
    /// ISO date string YYYY-MM-DD
    pub due_date: Option<String>,
    /// Epoch milliseconds for optional local reminder
    pub reminder_at: Option<i64>,
    pub recurrence: RecurrenceRule,
    pub is_completed: bool,
    pub completed_at: Option<i64>,
    pub subtasks: Vec<Subtask>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct ChecklistItem {
    pub id: String,
    pub list_id: String,
    pub text: String,
    pub is_checked: bool,
    pub sort_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct Checklist {
    pub id: String,
    pub title: String,
    pub recurrence: RecurrenceRule,
    pub items: Vec<ChecklistItem>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct JournalEntry {
    pub id: String,
    /// ISO date string YYYY-MM-DD (unique per day)
    pub entry_date: String,
    pub prompt: Option<String>,
    /// 1 (low) to 5 (great)
    pub mood: i32,
    pub body: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct Habit {
    pub id: String,
    pub title: String,
    pub recurrence: RecurrenceRule,
    pub color_hex: String,
    pub completed_today: bool,
    pub current_streak: i32,
    pub longest_streak: i32,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct HabitLog {
    pub habit_id: String,
    /// ISO date string YYYY-MM-DD
    pub log_date: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Enum)]
pub enum SearchEntityType {
    Note,
    Task,
    Journal,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct SearchHit {
    pub entity_type: SearchEntityType,
    pub entity_id: String,
    pub title: String,
    pub snippet: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct TodaySummary {
    pub date: String,
    pub due_tasks: Vec<Task>,
    pub habits: Vec<Habit>,
    pub today_journal: Option<JournalEntry>,
    pub pinned_notes: Vec<Note>,
    pub active_note_count: i32,
    pub open_task_count: i32,
    pub completed_today_habits: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Enum)]
pub enum MarkdownBlockKind {
    Heading1,
    Heading2,
    Heading3,
    Paragraph,
    BulletItem,
    ChecklistItem,
    CodeBlock,
    Quote,
    Divider,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct MarkdownBlock {
    pub kind: MarkdownBlockKind,
    pub text: String,
    pub checked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupSnapshot {
    pub schema_version: u32,
    pub exported_at: i64,
    pub folders: Vec<Folder>,
    pub notes: Vec<Note>,
    pub tasks: Vec<Task>,
    pub checklists: Vec<Checklist>,
    pub journal_entries: Vec<JournalEntry>,
    pub habits: Vec<Habit>,
    pub habit_logs: Vec<HabitLog>,
}
