package com.notesyou.app

import android.os.Bundle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.AutoStories
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Description
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Today
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.viewmodel.compose.viewModel
import com.notesyou.app.ui.MainViewModel
import com.notesyou.app.ui.components.QuickCaptureSheet
import com.notesyou.app.ui.components.QuickCaptureType
import com.notesyou.app.ui.screens.JournalScreen
import com.notesyou.app.ui.screens.NotesScreen
import com.notesyou.app.ui.screens.SettingsDialog
import com.notesyou.app.ui.screens.TasksScreen
import com.notesyou.app.ui.screens.TodayScreen
import com.notesyou.app.ui.theme.NotesYouTheme

class MainActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        setContent {
            NotesYouRoot()
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun NotesYouRoot(vm: MainViewModel = viewModel()) {
    val prefs by vm.preferences.collectAsState()
    val state by vm.uiState.collectAsState()
    val lifecycleOwner = LocalLifecycleOwner.current

    DisposableEffect(lifecycleOwner) {
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                vm.refreshAll()
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose { lifecycleOwner.lifecycle.removeObserver(observer) }
    }

    var selectedTab by rememberSaveable { mutableIntStateOf(0) }
    var showQuickCapture by rememberSaveable { mutableStateOf(false) }
    var showSettings by rememberSaveable { mutableStateOf(false) }

    val navItems = listOf(
        Triple(0, R.string.nav_today, Icons.Filled.Today),
        Triple(1, R.string.nav_notes, Icons.Filled.Description),
        Triple(2, R.string.nav_tasks, Icons.Filled.CheckCircle),
        Triple(3, R.string.nav_journal, Icons.Filled.AutoStories),
    )

    NotesYouTheme(
        themeMode = prefs.themeMode,
        amoledBlack = prefs.amoledBlack,
        dynamicColor = prefs.dynamicColor,
    ) {
        Scaffold(
            topBar = {
                TopAppBar(
                    title = { Text(stringResource(R.string.app_name)) },
                    actions = {
                        IconButton(onClick = { showSettings = true }) {
                            Icon(
                                Icons.Filled.Settings,
                                contentDescription = stringResource(R.string.action_settings),
                            )
                        }
                    },
                )
            },
            bottomBar = {
                NavigationBar {
                    navItems.forEach { (index, labelRes, icon) ->
                        NavigationBarItem(
                            selected = selectedTab == index,
                            onClick = { selectedTab = index },
                            icon = { Icon(icon, contentDescription = null) },
                            label = { Text(stringResource(labelRes)) },
                        )
                    }
                }
            },
            floatingActionButton = {
                FloatingActionButton(onClick = { showQuickCapture = true }) {
                    Icon(
                        Icons.Filled.Add,
                        contentDescription = stringResource(R.string.quick_capture_title),
                    )
                }
            },
        ) { innerPadding ->
            Box(modifier = Modifier.padding(innerPadding)) {
                when (selectedTab) {
                    0 -> TodayScreen(
                        state = state,
                        localeTag = prefs.languageTag,
                        onSearchChange = vm::updateSearchQuery,
                        onToggleTask = vm::toggleTaskCompleted,
                        onToggleHabit = vm::toggleHabitToday,
                        onOpenJournalTab = { selectedTab = 3 },
                        onOpenNote = { note ->
                            vm.openNoteEditor(note)
                            selectedTab = 1
                        },
                    )
                    1 -> NotesScreen(
                        state = state,
                        noteDraft = state.noteDraft,
                        onUpdateDraft = vm::updateNoteDraft,
                        onDismissEditor = vm::closeNoteEditor,
                        onOpenNote = vm::openNoteEditor,
                        onSaveNote = vm::saveNote,
                        onTogglePin = vm::toggleNotePin,
                        onSetArchived = vm::setNoteArchived,
                        onTrash = vm::trashNote,
                        onRestore = vm::restoreNote,
                        onDeleteForever = vm::deleteNoteForever,
                        onEmptyTrash = vm::emptyTrash,
                    )
                    2 -> TasksScreen(
                        state = state,
                        onToggleTask = vm::toggleTaskCompleted,
                        onSaveTask = vm::saveTask,
                        onDeleteTask = vm::deleteTask,
                        onAddSubtask = vm::addSubtask,
                        onToggleSubtask = vm::toggleSubtask,
                        onAddChecklistItem = vm::addChecklistItem,
                        onToggleChecklistItem = vm::toggleChecklistItem,
                        onMoveChecklistItem = vm::moveChecklistItem,
                        onResetChecklist = vm::resetChecklist,
                        onDeleteChecklist = vm::deleteChecklist,
                    )
                    3 -> JournalScreen(
                        state = state,
                        onSaveJournal = vm::saveJournal,
                        onUpdateJournalDraft = vm::updateJournalDraft,
                        onClearJournalDraft = vm::clearJournalDraft,
                        onToggleHabit = vm::toggleHabitToday,
                        onDeleteHabit = vm::deleteHabit,
                    )
                }
            }
        }

        if (showQuickCapture) {
            QuickCaptureSheet(
                onDismiss = { showQuickCapture = false },
                onSave = { type, text ->
                    when (type) {
                        QuickCaptureType.NOTE -> vm.saveNote(title = text.lineSequence().first(), body = text)
                        QuickCaptureType.TASK -> vm.saveTask(title = text, dueDate = state.todayDate)
                        QuickCaptureType.CHECKLIST -> vm.createChecklist(title = text)
                        QuickCaptureType.HABIT -> vm.createHabit(title = text)
                    }
                },
            )
        }

        if (showSettings) {
            SettingsDialog(
                preferences = prefs,
                onDismiss = { showSettings = false },
                onThemeModeChange = vm::setThemeMode,
                onAmoledChange = vm::setAmoledBlack,
                onDynamicColorChange = vm::setDynamicColor,
                onLanguageChange = vm::setLanguage,
                onExportJson = vm::exportBackupJson,
                onImportJson = vm::importBackupJson,
            )
        }
    }
}
