package com.notesyou.app.ui

import android.app.Application
import androidx.appcompat.app.AppCompatDelegate
import androidx.core.os.LocaleListCompat
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.viewModelScope
import com.notesyou.app.NotesYouApp
import com.notesyou.app.data.AppPreferences
import com.notesyou.app.data.ThemeMode
import com.notesyou.app.reminder.ReminderScheduler
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.notes_you_core.Checklist
import uniffi.notes_you_core.Folder
import uniffi.notes_you_core.Habit
import uniffi.notes_you_core.JournalEntry
import uniffi.notes_you_core.Note
import uniffi.notes_you_core.RecurrenceRule
import uniffi.notes_you_core.SearchHit
import uniffi.notes_you_core.Task
import uniffi.notes_you_core.TaskPriority
import uniffi.notes_you_core.TodaySummary
import java.time.LocalDate

data class NoteDraft(
    val id: String? = null,
    val originalTitle: String = "",
    val originalBody: String = "",
    val originalTagsCsv: String = "",
    val title: String = "",
    val body: String = "",
    val tagsCsv: String = "",
    val isPinned: Boolean = false,
) {
    val isDirty: Boolean
        get() = title != originalTitle || body != originalBody || tagsCsv != originalTagsCsv
}

data class JournalDraft(
    val date: String,
    val mood: Int,
    val body: String,
)

data class MainUiState(
    val todayDate: String = LocalDate.now().toString(),
    val todaySummary: TodaySummary? = null,
    val folders: List<Folder> = emptyList(),
    val activeNotes: List<Note> = emptyList(),
    val archivedNotes: List<Note> = emptyList(),
    val trashedNotes: List<Note> = emptyList(),
    val tasks: List<Task> = emptyList(),
    val checklists: List<Checklist> = emptyList(),
    val journalEntries: List<JournalEntry> = emptyList(),
    val habits: List<Habit> = emptyList(),
    val searchQuery: String = "",
    val searchHits: List<SearchHit> = emptyList(),
    val noteDraft: NoteDraft? = null,
    val journalDraft: JournalDraft? = null,
)

class MainViewModel(
    application: Application,
    private val savedStateHandle: SavedStateHandle,
) : AndroidViewModel(application) {
    private val app = application as NotesYouApp
    private val core = app.core
    private val prefsRepo = app.preferences

    val preferences: StateFlow<AppPreferences> = prefsRepo.preferences.stateIn(
        scope = viewModelScope,
        started = SharingStarted.WhileSubscribed(5_000),
        initialValue = AppPreferences(),
    )

    private val _uiState = MutableStateFlow(
        MainUiState(
            noteDraft = restoreNoteDraft(),
            journalDraft = restoreJournalDraft(),
        ),
    )
    val uiState: StateFlow<MainUiState> = _uiState.asStateFlow()

    init {
        refreshAll()
    }

    private fun restoreNoteDraft(): NoteDraft? {
        if (savedStateHandle.get<Boolean>("note_draft_open") != true) return null
        return NoteDraft(
            id = savedStateHandle.get<String>("note_draft_id"),
            originalTitle = savedStateHandle.get<String>("note_draft_orig_title").orEmpty(),
            originalBody = savedStateHandle.get<String>("note_draft_orig_body").orEmpty(),
            originalTagsCsv = savedStateHandle.get<String>("note_draft_orig_tags").orEmpty(),
            title = savedStateHandle.get<String>("note_draft_title").orEmpty(),
            body = savedStateHandle.get<String>("note_draft_body").orEmpty(),
            tagsCsv = savedStateHandle.get<String>("note_draft_tags").orEmpty(),
            isPinned = savedStateHandle.get<Boolean>("note_draft_pinned") ?: false,
        )
    }

    private fun restoreJournalDraft(): JournalDraft? {
        val date = savedStateHandle.get<String>("journal_draft_date") ?: return null
        val mood = savedStateHandle.get<Int>("journal_draft_mood") ?: 4
        val body = savedStateHandle.get<String>("journal_draft_body").orEmpty()
        return JournalDraft(date = date, mood = mood, body = body)
    }

    fun openNoteEditor(note: Note?) {
        val tagsCsv = note?.tags?.joinToString(", ").orEmpty()
        val draft = NoteDraft(
            id = note?.id?.takeIf { it.isNotEmpty() },
            originalTitle = note?.title.orEmpty(),
            originalBody = note?.body.orEmpty(),
            originalTagsCsv = tagsCsv,
            title = note?.title.orEmpty(),
            body = note?.body.orEmpty(),
            tagsCsv = tagsCsv,
            isPinned = note?.isPinned ?: false,
        )
        persistNoteDraft(draft)
        _uiState.update { it.copy(noteDraft = draft) }
    }

    fun updateNoteDraft(title: String, body: String, tagsCsv: String) {
        _uiState.update { state ->
            val current = state.noteDraft ?: return@update state
            val updated = current.copy(title = title, body = body, tagsCsv = tagsCsv)
            persistNoteDraft(updated)
            state.copy(noteDraft = updated)
        }
    }

    fun closeNoteEditor() {
        persistNoteDraft(null)
        _uiState.update { it.copy(noteDraft = null) }
    }

    private fun persistNoteDraft(draft: NoteDraft?) {
        if (draft == null) {
            savedStateHandle["note_draft_open"] = false
            savedStateHandle.remove<String>("note_draft_id")
            savedStateHandle.remove<String>("note_draft_orig_title")
            savedStateHandle.remove<String>("note_draft_orig_body")
            savedStateHandle.remove<String>("note_draft_orig_tags")
            savedStateHandle.remove<String>("note_draft_title")
            savedStateHandle.remove<String>("note_draft_body")
            savedStateHandle.remove<String>("note_draft_tags")
            savedStateHandle.remove<Boolean>("note_draft_pinned")
        } else {
            savedStateHandle["note_draft_open"] = true
            savedStateHandle["note_draft_id"] = draft.id
            savedStateHandle["note_draft_orig_title"] = draft.originalTitle
            savedStateHandle["note_draft_orig_body"] = draft.originalBody
            savedStateHandle["note_draft_orig_tags"] = draft.originalTagsCsv
            savedStateHandle["note_draft_title"] = draft.title
            savedStateHandle["note_draft_body"] = draft.body
            savedStateHandle["note_draft_tags"] = draft.tagsCsv
            savedStateHandle["note_draft_pinned"] = draft.isPinned
        }
    }

    fun updateJournalDraft(date: String, mood: Int, body: String) {
        val draft = JournalDraft(date = date, mood = mood, body = body)
        savedStateHandle["journal_draft_date"] = date
        savedStateHandle["journal_draft_mood"] = mood
        savedStateHandle["journal_draft_body"] = body
        _uiState.update { it.copy(journalDraft = draft) }
    }

    fun clearJournalDraft() {
        savedStateHandle.remove<String>("journal_draft_date")
        savedStateHandle.remove<Int>("journal_draft_mood")
        savedStateHandle.remove<String>("journal_draft_body")
        _uiState.update { it.copy(journalDraft = null) }
    }

    fun refreshAll() {
        viewModelScope.launch(Dispatchers.IO) {
            val today = LocalDate.now().toString()
            val summary = runCatching { core.getTodaySummary(today) }.getOrNull()
            val folders = runCatching { core.listFolders() }.getOrDefault(emptyList())
            val allWithArchived = runCatching {
                core.listNotes(includeArchived = true, includeTrashed = false, folderId = null)
            }.getOrDefault(emptyList())
            val trashed = runCatching {
                core.listNotes(includeArchived = false, includeTrashed = true, folderId = null)
            }.getOrDefault(emptyList())
            val tasks = runCatching { core.listTasks(includeCompleted = true) }.getOrDefault(emptyList())
            val checklists = runCatching { core.listChecklists() }.getOrDefault(emptyList())
            val journals = runCatching { core.listJournalEntries() }.getOrDefault(emptyList())
            val habits = runCatching { core.listHabits(today) }.getOrDefault(emptyList())

            _uiState.update { state ->
                state.copy(
                    todayDate = today,
                    todaySummary = summary,
                    folders = folders,
                    activeNotes = allWithArchived.filter { !it.isArchived },
                    archivedNotes = allWithArchived.filter { it.isArchived },
                    trashedNotes = trashed,
                    tasks = tasks,
                    checklists = checklists,
                    journalEntries = journals,
                    habits = habits,
                )
            }
        }
    }

    // Search
    fun updateSearchQuery(query: String) {
        _uiState.update { it.copy(searchQuery = query) }
        if (query.isBlank()) {
            _uiState.update { it.copy(searchHits = emptyList()) }
            return
        }
        viewModelScope.launch(Dispatchers.IO) {
            val hits = runCatching { core.search(query, 30u) }.getOrDefault(emptyList())
            _uiState.update { it.copy(searchHits = hits) }
        }
    }

    // Notes
    fun saveNote(
        id: String? = null,
        title: String,
        body: String,
        tagsCsv: String = "",
        isPinned: Boolean = false,
        colorHex: String? = null,
    ) {
        val tags = tagsCsv.split(",").map { it.trim() }.filter { it.isNotEmpty() }
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                core.upsertNote(
                    id = id,
                    title = title,
                    body = body,
                    folderId = null,
                    colorHex = colorHex,
                    tags = tags,
                    isPinned = isPinned,
                )
            }
            refreshAll()
        }
    }

    fun toggleNotePin(id: String) = runAndRefresh { core.toggleNotePin(id) }
    fun setNoteArchived(id: String, archived: Boolean) = runAndRefresh { core.setNoteArchived(id, archived) }
    fun trashNote(id: String) = runAndRefresh { core.trashNote(id) }
    fun restoreNote(id: String) = runAndRefresh { core.restoreNote(id) }
    fun deleteNoteForever(id: String) = runAndRefresh { core.deleteNoteForever(id) }
    fun emptyTrash() = runAndRefresh { core.emptyTrash() }
    fun exportNoteMarkdown(id: String): String = runCatching { core.exportNoteMarkdown(id) }.getOrDefault("")

    // Tasks
    fun saveTask(
        id: String? = null,
        title: String,
        description: String = "",
        priority: TaskPriority = TaskPriority.MEDIUM,
        dueDate: String? = null,
        reminderAt: Long? = null,
        recurrence: RecurrenceRule = RecurrenceRule.NONE,
    ) {
        if (title.isBlank()) return
        viewModelScope.launch(Dispatchers.IO) {
            val saved = runCatching {
                core.upsertTask(id, title, description, priority, dueDate, reminderAt, recurrence)
            }.getOrNull()
            if (saved != null) {
                if (reminderAt != null) {
                    ReminderScheduler.schedule(app, saved.id, saved.title, reminderAt)
                } else {
                    ReminderScheduler.cancel(app, saved.id)
                }
            }
            refreshAll()
        }
    }

    fun toggleTaskCompleted(task: Task, completed: Boolean) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching { core.toggleTaskCompleted(task.id, completed) }
            if (completed) ReminderScheduler.cancel(app, task.id)
            refreshAll()
        }
    }

    fun deleteTask(id: String) {
        ReminderScheduler.cancel(app, id)
        runAndRefresh { core.deleteTask(id) }
    }

    fun addSubtask(taskId: String, title: String) {
        if (title.isBlank()) return
        runAndRefresh { core.addSubtask(taskId, title.trim()) }
    }

    fun toggleSubtask(subtaskId: String, done: Boolean) = runAndRefresh { core.toggleSubtask(subtaskId, done) }

    // Checklists
    fun createChecklist(title: String, recurrence: RecurrenceRule = RecurrenceRule.DAILY) {
        if (title.isBlank()) return
        runAndRefresh { core.createChecklist(title.trim(), recurrence) }
    }

    fun addChecklistItem(listId: String, text: String) {
        if (text.isBlank()) return
        runAndRefresh { core.addChecklistItem(listId, text.trim()) }
    }

    fun toggleChecklistItem(itemId: String, checked: Boolean) =
        runAndRefresh { core.toggleChecklistItem(itemId, checked) }

    fun moveChecklistItem(list: Checklist, index: Int, delta: Int) {
        val target = index + delta
        if (target !in list.items.indices) return
        val ids = list.items.map { it.id }.toMutableList()
        val moved = ids.removeAt(index)
        ids.add(target, moved)
        runAndRefresh { core.reorderChecklistItems(list.id, ids) }
    }

    fun resetChecklist(listId: String) = runAndRefresh { core.resetChecklist(listId) }
    fun deleteChecklist(listId: String) = runAndRefresh { core.deleteChecklist(listId) }

    // Journal
    fun saveJournal(date: String, prompt: String?, mood: Int, body: String) {
        runAndRefresh { core.upsertJournalEntry(date, prompt, mood, body) }
    }

    // Habits
    fun createHabit(title: String, recurrence: RecurrenceRule = RecurrenceRule.DAILY) {
        if (title.isBlank()) return
        runAndRefresh { core.createHabit(title.trim(), recurrence, "#1D6A5B") }
    }

    fun toggleHabitToday(habitId: String) {
        val today = _uiState.value.todayDate
        runAndRefresh { core.toggleHabitLog(habitId, today) }
    }

    fun deleteHabit(habitId: String) = runAndRefresh { core.deleteHabit(habitId) }

    // Backup
    fun exportBackupJson(): String = core.exportBackupJson()
    suspend fun importBackupJson(json: String): Result<Unit> = withContext(Dispatchers.IO) {
        val result = runCatching { core.importBackupJson(json) }
        if (result.isSuccess) {
            refreshAll()
        }
        result
    }

    // Settings
    fun setThemeMode(mode: ThemeMode) {
        viewModelScope.launch { prefsRepo.setThemeMode(mode) }
    }

    fun setAmoledBlack(enabled: Boolean) {
        viewModelScope.launch { prefsRepo.setAmoledBlack(enabled) }
    }

    fun setDynamicColor(enabled: Boolean) {
        viewModelScope.launch { prefsRepo.setDynamicColor(enabled) }
    }

    fun setLanguage(tag: String) {
        viewModelScope.launch {
            prefsRepo.setLanguageTag(tag)
            AppCompatDelegate.setApplicationLocales(LocaleListCompat.forLanguageTags(tag))
        }
    }

    private fun runAndRefresh(block: () -> Unit) {
        viewModelScope.launch(Dispatchers.IO) {
            runCatching { block() }
            refreshAll()
        }
    }
}
