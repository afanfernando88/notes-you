use crate::i18n::{Language, Strings};
use crate::prefs::UserPrefs;
use crate::theme::{Palette, ThemeMode};
use crate::{ui_components, ui_journal, ui_notes, ui_settings, ui_tasks, ui_today};
use chrono::Local;
use notes_you_core::{
    Checklist, Folder, Habit, JournalEntry, Note, NotesYouCore, RecurrenceRule, SearchHit, Task,
    TaskPriority, TodaySummary,
};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Today,
    Notes,
    Tasks,
    Journal,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotesFilter {
    Active,
    Archived,
    Trash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TasksTab {
    Tasks,
    Lists,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TasksFilter {
    Today,
    Upcoming,
    All,
    Completed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuickCaptureKind {
    Note,
    Task,
    Checklist,
    Habit,
}

#[derive(Debug, Clone)]
pub enum ConfirmAction {
    DeleteNoteForever(String),
    EmptyTrash,
    DeleteHabit(String),
    DiscardNoteEditor,
    ImportBackup(String),
}

#[derive(Debug, Clone)]
pub struct NoteEditorState {
    pub id: Option<String>,
    pub title: String,
    pub body: String,
    pub tags_csv: String,
    pub folder_id: Option<String>,
    pub is_pinned: bool,
    pub preview_mode: bool,
    pub original_title: String,
    pub original_body: String,
    pub original_tags: String,
}

impl NoteEditorState {
    pub fn new_empty(folder_id: Option<String>) -> Self {
        Self {
            id: None,
            title: String::new(),
            body: String::new(),
            tags_csv: String::new(),
            folder_id,
            is_pinned: false,
            preview_mode: false,
            original_title: String::new(),
            original_body: String::new(),
            original_tags: String::new(),
        }
    }

    pub fn from_note(note: &Note) -> Self {
        let tags_csv = note.tags.join(", ");
        Self {
            id: Some(note.id.clone()),
            title: note.title.clone(),
            body: note.body.clone(),
            tags_csv: tags_csv.clone(),
            folder_id: note.folder_id.clone(),
            is_pinned: note.is_pinned,
            preview_mode: false,
            original_title: note.title.clone(),
            original_body: note.body.clone(),
            original_tags: tags_csv,
        }
    }

    pub fn is_dirty(&self) -> bool {
        self.title != self.original_title
            || self.body != self.original_body
            || self.tags_csv != self.original_tags
    }
}

#[derive(Debug, Clone)]
pub struct TaskEditorState {
    pub id: Option<String>,
    pub title: String,
    pub description: String,
    pub due_date: String,
    pub priority: TaskPriority,
    pub recurrence: RecurrenceRule,
}

impl TaskEditorState {
    pub fn from_task(task: &Task) -> Self {
        Self {
            id: Some(task.id.clone()),
            title: task.title.clone(),
            description: task.description.clone(),
            due_date: task.due_date.clone().unwrap_or_default(),
            priority: task.priority,
            recurrence: task.recurrence,
        }
    }
}

pub struct NotesYouApp {
    pub data_dir: PathBuf,
    pub prefs_path: PathBuf,
    pub prefs: UserPrefs,
    pub core: NotesYouCore,

    pub current_screen: Screen,
    pub today_date: String,

    // Cached data from SQLite core
    pub today_summary: Option<TodaySummary>,
    pub folders: Vec<Folder>,
    pub notes: Vec<Note>,
    pub tasks: Vec<Task>,
    pub checklists: Vec<Checklist>,
    pub journal_entries: Vec<JournalEntry>,
    pub habits: Vec<Habit>,

    // Notes UI state
    pub notes_filter: NotesFilter,
    pub selected_folder_id: Option<String>,
    pub note_editor: Option<NoteEditorState>,

    // Tasks & Checklists UI state
    pub tasks_tab: TasksTab,
    pub tasks_filter: TasksFilter,
    pub task_editor: Option<TaskEditorState>,
    pub new_subtask_draft: std::collections::HashMap<String, String>,
    pub new_checklist_title: String,
    pub new_checklist_item_draft: std::collections::HashMap<String, String>,

    // Journal & Habits UI state
    pub journal_mood: i32,
    pub journal_prompt: String,
    pub journal_body: String,
    pub new_habit_title: String,

    // Modals & transient feedback
    pub show_quick_capture: bool,
    pub quick_capture_kind: QuickCaptureKind,
    pub quick_capture_text: String,

    pub show_search: bool,
    pub search_query: String,
    pub search_results: Vec<SearchHit>,

    pub confirm_action: Option<ConfirmAction>,
    pub toast_message: Option<(String, f64)>,

    last_applied_theme: Option<(ThemeMode, bool, bool)>,
}

impl NotesYouApp {
    pub fn new(data_dir: PathBuf, ctx: &egui::Context) -> Self {
        let _ = fs::create_dir_all(&data_dir);
        let prefs_path = data_dir.join("prefs.json");
        let prefs = UserPrefs::load(&prefs_path);
        let db_path = data_dir.join("notes_you.db");
        let core = NotesYouCore::open(db_path.to_string_lossy().into_owned())
            .or_else(|_| NotesYouCore::open(":memory:".to_string()))
            .expect("Failed to open SQLite database");

        let today_date = Local::now().format("%Y-%m-%d").to_string();
        let strings = Strings::for_lang(prefs.language);

        let mut app = Self {
            data_dir,
            prefs_path,
            prefs,
            core,
            current_screen: Screen::Today,
            today_date,
            today_summary: None,
            folders: Vec::new(),
            notes: Vec::new(),
            tasks: Vec::new(),
            checklists: Vec::new(),
            journal_entries: Vec::new(),
            habits: Vec::new(),
            notes_filter: NotesFilter::Active,
            selected_folder_id: None,
            note_editor: None,
            tasks_tab: TasksTab::Tasks,
            tasks_filter: TasksFilter::Today,
            task_editor: None,
            new_subtask_draft: Default::default(),
            new_checklist_title: String::new(),
            new_checklist_item_draft: Default::default(),
            journal_mood: 3,
            journal_prompt: strings.journal_prompt_default.to_string(),
            journal_body: String::new(),
            new_habit_title: String::new(),
            show_quick_capture: false,
            quick_capture_kind: QuickCaptureKind::Note,
            quick_capture_text: String::new(),
            show_search: false,
            search_query: String::new(),
            search_results: Vec::new(),
            confirm_action: None,
            toast_message: None,
            last_applied_theme: None,
        };

        app.refresh_all();
        app.load_today_journal_into_editor();
        app.ensure_theme(ctx);
        app
    }

    pub fn strings(&self) -> &'static Strings {
        Strings::for_lang(self.prefs.language)
    }

    pub fn palette(&self, ctx: &egui::Context) -> Palette {
        let system_dark = ctx.system_theme() == Some(egui::Theme::Dark);
        Palette::resolve(self.prefs.theme_mode, self.prefs.amoled_black, system_dark)
    }

    pub fn ensure_theme(&mut self, ctx: &egui::Context) {
        let system_dark = ctx.system_theme() == Some(egui::Theme::Dark);
        let key = (self.prefs.theme_mode, self.prefs.amoled_black, system_dark);
        if self.last_applied_theme != Some(key) {
            let palette = Palette::resolve(key.0, key.1, key.2);
            palette.apply(ctx);
            self.last_applied_theme = Some(key);
        }
    }

    pub fn save_prefs(&self) {
        self.prefs.save(&self.prefs_path);
    }

    pub fn set_language(&mut self, lang: Language) {
        self.prefs.language = lang;
        self.save_prefs();
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.prefs.theme_mode = mode;
        self.last_applied_theme = None;
        self.save_prefs();
    }

    pub fn set_amoled(&mut self, amoled: bool) {
        self.prefs.amoled_black = amoled;
        self.last_applied_theme = None;
        self.save_prefs();
    }

    pub fn show_toast(&mut self, msg: impl Into<String>, now_secs: f64) {
        self.toast_message = Some((msg.into(), now_secs + 3.0));
    }

    pub fn refresh_all(&mut self) {
        self.today_date = Local::now().format("%Y-%m-%d").to_string();
        self.today_summary = self.core.get_today_summary(self.today_date.clone()).ok();
        self.folders = self.core.list_folders().unwrap_or_default();

        let (archived, trashed) = match self.notes_filter {
            NotesFilter::Active => (false, false),
            NotesFilter::Archived => (true, false),
            NotesFilter::Trash => (false, true),
        };
        let folder_filter = if self.notes_filter == NotesFilter::Active {
            self.selected_folder_id.clone()
        } else {
            None
        };
        self.notes = self
            .core
            .list_notes(archived, trashed, folder_filter)
            .unwrap_or_default();

        self.tasks = self.core.list_tasks(true).unwrap_or_default();
        self.checklists = self.core.list_checklists().unwrap_or_default();
        self.journal_entries = self.core.list_journal_entries().unwrap_or_default();
        self.habits = self
            .core
            .list_habits(self.today_date.clone())
            .unwrap_or_default();
    }

    pub fn load_today_journal_into_editor(&mut self) {
        if let Some(entry) = self
            .journal_entries
            .iter()
            .find(|e| e.entry_date == self.today_date)
        {
            self.journal_mood = entry.mood;
            self.journal_prompt = entry
                .prompt
                .clone()
                .unwrap_or_else(|| self.strings().journal_prompt_default.to_string());
            self.journal_body = entry.body.clone();
        } else {
            self.journal_mood = 3;
            self.journal_prompt = self.strings().journal_prompt_default.to_string();
            self.journal_body.clear();
        }
    }

    pub fn run_search(&mut self) {
        let q = self.search_query.trim().to_string();
        if q.is_empty() {
            self.search_results.clear();
        } else {
            self.search_results = self.core.search(q, 30).unwrap_or_default();
        }
    }

    pub fn execute_confirm(&mut self, action: ConfirmAction, now_secs: f64) {
        let strings = self.strings();
        match action {
            ConfirmAction::DeleteNoteForever(id) => {
                if self.core.delete_note_forever(id).is_ok() {
                    self.refresh_all();
                }
            }
            ConfirmAction::EmptyTrash => {
                if self.core.empty_trash().is_ok() {
                    self.refresh_all();
                }
            }
            ConfirmAction::DeleteHabit(id) => {
                if self.core.delete_habit(id).is_ok() {
                    self.refresh_all();
                }
            }
            ConfirmAction::DiscardNoteEditor => {
                self.note_editor = None;
            }
            ConfirmAction::ImportBackup(payload) => match self.core.import_backup_json(payload) {
                Ok(()) => {
                    self.refresh_all();
                    self.load_today_journal_into_editor();
                    self.show_toast(strings.settings_backup_imported, now_secs);
                }
                Err(err) => {
                    self.show_toast(
                        format!("{}: {err}", strings.settings_backup_error),
                        now_secs,
                    );
                }
            },
        }
    }

    pub fn save_note_editor(&mut self) {
        let Some(editor) = self.note_editor.take() else {
            return;
        };
        let tags: Vec<String> = editor
            .tags_csv
            .split(',')
            .map(|t| t.trim().to_string())
            .filter(|t| !t.is_empty())
            .collect();
        let _ = self.core.upsert_note(
            editor.id,
            editor.title.trim().to_string(),
            editor.body,
            editor.folder_id,
            None,
            tags,
            editor.is_pinned,
        );
        self.refresh_all();
    }

    pub fn export_note_md(&mut self, note_id: &str, now_secs: f64) {
        let exports_dir = self.data_dir.join("exports");
        let _ = fs::create_dir_all(&exports_dir);
        match self.core.export_note_markdown(note_id.to_string()) {
            Ok(md) => {
                let target = exports_dir.join(format!("note-{note_id}.md"));
                if fs::write(&target, md).is_ok() {
                    self.show_toast(
                        format!(
                            "{}: {}",
                            self.strings().note_exported_md,
                            target.file_name().unwrap_or_default().to_string_lossy()
                        ),
                        now_secs,
                    );
                }
            }
            Err(err) => self.show_toast(err.to_string(), now_secs),
        }
    }

    pub fn export_backup_file(&mut self, now_secs: f64) {
        let backups_dir = self.data_dir.join("backups");
        let _ = fs::create_dir_all(&backups_dir);
        let path = backups_dir.join("notes-you-backup.json");
        match self.core.export_backup_json() {
            Ok(json) => {
                if fs::write(&path, json).is_ok() {
                    self.show_toast(
                        format!(
                            "{}: {}",
                            self.strings().settings_backup_exported,
                            path.to_string_lossy()
                        ),
                        now_secs,
                    );
                } else {
                    self.show_toast(self.strings().settings_backup_error, now_secs);
                }
            }
            Err(_) => self.show_toast(self.strings().settings_backup_error, now_secs),
        }
    }

    pub fn request_import_backup_file(&mut self, now_secs: f64) {
        let path = self.data_dir.join("backups").join("notes-you-backup.json");
        match fs::read_to_string(&path) {
            Ok(json) => {
                self.confirm_action = Some(ConfirmAction::ImportBackup(json));
            }
            Err(_) => {
                self.show_toast(self.strings().settings_backup_error, now_secs);
            }
        }
    }

    pub fn submit_quick_capture(&mut self) {
        let text = self.quick_capture_text.trim().to_string();
        if text.is_empty() {
            return;
        }
        match self.quick_capture_kind {
            QuickCaptureKind::Note => {
                let _ =
                    self.core
                        .upsert_note(None, text, String::new(), None, None, Vec::new(), false);
            }
            QuickCaptureKind::Task => {
                let _ = self.core.upsert_task(
                    None,
                    text,
                    String::new(),
                    TaskPriority::Medium,
                    Some(self.today_date.clone()),
                    None,
                    RecurrenceRule::None,
                );
            }
            QuickCaptureKind::Checklist => {
                let _ = self.core.create_checklist(text, RecurrenceRule::None);
            }
            QuickCaptureKind::Habit => {
                let _ = self
                    .core
                    .create_habit(text, RecurrenceRule::Daily, "#1D6A5B".to_string());
            }
        }
        self.quick_capture_text.clear();
        self.show_quick_capture = false;
        self.refresh_all();
    }
}

impl eframe::App for NotesYouApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.ensure_theme(&ctx);
        let palette = self.palette(&ctx);
        let now_secs = ctx.input(|i| i.time);

        if let Some((_, expires_at)) = &self.toast_message
            && now_secs > *expires_at
        {
            self.toast_message = None;
        }

        // Full-screen note editor replaces normal chrome
        if self.note_editor.is_some() {
            ui_notes::show_note_editor(self, ui, &palette, now_secs);
            ui_components::show_confirm_dialog(self, &ctx, &palette, now_secs);
            return;
        }

        // Top app bar
        egui::Panel::top("top_bar")
            .frame(
                egui::Frame::NONE
                    .fill(palette.bg)
                    .inner_margin(egui::Margin::symmetric(16, 12)),
            )
            .show(ui, |ui| {
                ui_components::show_top_bar(self, ui, &palette);
            });

        // Bottom navigation bar
        egui::Panel::bottom("bottom_bar")
            .frame(
                egui::Frame::NONE
                    .fill(palette.surface)
                    .stroke(egui::Stroke::new(1.0, palette.outline))
                    .inner_margin(egui::Margin::symmetric(10, 8)),
            )
            .show(ui, |ui| {
                ui_components::show_bottom_nav(self, ui, &palette);
            });

        // Central scrollable screen content
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(palette.bg)
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.current_screen {
                        Screen::Today => ui_today::show(self, ui, &palette),
                        Screen::Notes => ui_notes::show(self, ui, &palette, now_secs),
                        Screen::Tasks => ui_tasks::show(self, ui, &palette),
                        Screen::Journal => ui_journal::show(self, ui, &palette, now_secs),
                        Screen::Settings => ui_settings::show(self, ui, &palette, now_secs),
                    });
            });

        // Modals & floating toast
        ui_components::show_quick_capture_modal(self, &ctx, &palette);
        ui_components::show_search_modal(self, &ctx, &palette);
        ui_tasks::show_task_editor_modal(self, &ctx, &palette);
        ui_components::show_confirm_dialog(self, &ctx, &palette, now_secs);
        ui_components::show_toast(self, &ctx, &palette);
    }
}
