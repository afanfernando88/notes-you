package com.notesyou.app

import android.os.Bundle
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.appcompat.app.AppCompatActivity
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.AutoStories
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Description
import androidx.compose.material.icons.filled.Settings
import androidx.compose.material.icons.filled.Today
import androidx.compose.material.icons.outlined.AutoStories
import androidx.compose.material.icons.outlined.CheckCircle
import androidx.compose.material.icons.outlined.Description
import androidx.compose.material.icons.outlined.Today
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.viewmodel.compose.viewModel
import com.notesyou.app.ui.MainViewModel
import com.notesyou.app.ui.NoteDraft
import com.notesyou.app.ui.components.QuickCaptureSheet
import com.notesyou.app.ui.components.QuickCaptureType
import com.notesyou.app.ui.screens.JournalScreen
import com.notesyou.app.ui.screens.NoteEditorScreen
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

private data class BottomNavItem(
    val index: Int,
    val labelRes: Int,
    val selectedIcon: ImageVector,
    val unselectedIcon: ImageVector,
)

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
    var lastEditorDraft by remember { mutableStateOf<NoteDraft?>(null) }

    if (state.noteDraft != null) {
        lastEditorDraft = state.noteDraft
    }

    val navItems = remember {
        listOf(
            BottomNavItem(0, R.string.nav_today, Icons.Filled.Today, Icons.Outlined.Today),
            BottomNavItem(1, R.string.nav_notes, Icons.Filled.Description, Icons.Outlined.Description),
            BottomNavItem(2, R.string.nav_tasks, Icons.Filled.CheckCircle, Icons.Outlined.CheckCircle),
            BottomNavItem(3, R.string.nav_journal, Icons.Filled.AutoStories, Icons.Outlined.AutoStories),
        )
    }

    NotesYouTheme(
        themeMode = prefs.themeMode,
        amoledBlack = prefs.amoledBlack,
        dynamicColor = prefs.dynamicColor,
    ) {
        Box(modifier = Modifier.fillMaxSize()) {
            Scaffold(
                containerColor = MaterialTheme.colorScheme.background,
                topBar = {
                    TopAppBar(
                        title = { Text(stringResource(R.string.app_name)) },
                        colors = TopAppBarDefaults.topAppBarColors(
                            containerColor = MaterialTheme.colorScheme.background,
                        ),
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
                    SeamlessBottomBar(
                        items = navItems,
                        selectedIndex = selectedTab,
                        onSelect = { selectedTab = it },
                    )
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
                AnimatedContent(
                    targetState = selectedTab,
                    modifier = Modifier.padding(innerPadding),
                    transitionSpec = {
                        val direction = if (targetState > initialState) 1 else -1
                        (fadeIn(animationSpec = tween(220)) +
                            slideInHorizontally(animationSpec = tween(220)) { width -> direction * (width / 12) }) togetherWith
                            (fadeOut(animationSpec = tween(160)) +
                                slideOutHorizontally(animationSpec = tween(160)) { width -> -direction * (width / 12) })
                    },
                    label = "tab_transition",
                ) { tab ->
                    when (tab) {
                        0 -> TodayScreen(
                            state = state,
                            localeTag = prefs.languageTag,
                            onSearchChange = vm::updateSearchQuery,
                            onToggleTask = vm::toggleTaskCompleted,
                            onToggleHabit = vm::toggleHabitToday,
                            onOpenJournalTab = { selectedTab = 3 },
                            onOpenNote = { note -> vm.openNoteEditor(note) },
                        )
                        1 -> NotesScreen(
                            state = state,
                            onOpenNote = vm::openNoteEditor,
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

            AnimatedVisibility(
                visible = state.noteDraft != null,
                enter = fadeIn(animationSpec = tween(220)) +
                    slideInVertically(animationSpec = tween(260)) { height -> height / 8 },
                exit = fadeOut(animationSpec = tween(180)) +
                    slideOutVertically(animationSpec = tween(220)) { height -> height / 8 },
            ) {
                val activeDraft = state.noteDraft ?: lastEditorDraft
                if (activeDraft != null) {
                    NoteEditorScreen(
                        draft = activeDraft,
                        onUpdateDraft = vm::updateNoteDraft,
                        onDismiss = vm::closeNoteEditor,
                        onSave = {
                            vm.saveNote(
                                id = activeDraft.id,
                                title = activeDraft.title,
                                body = activeDraft.body,
                                tagsCsv = activeDraft.tagsCsv,
                                isPinned = activeDraft.isPinned,
                            )
                            vm.closeNoteEditor()
                        },
                    )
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
}

@Composable
private fun SeamlessBottomBar(
    items: List<BottomNavItem>,
    selectedIndex: Int,
    onSelect: (Int) -> Unit,
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .background(MaterialTheme.colorScheme.background)
            .navigationBarsPadding()
            .padding(horizontal = 20.dp, vertical = 10.dp)
            .height(48.dp),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        items.forEach { item ->
            val isSelected = selectedIndex == item.index
            val label = stringResource(item.labelRes)
            val pillColor by animateColorAsState(
                targetValue = if (isSelected) {
                    MaterialTheme.colorScheme.surfaceContainerHigh
                } else {
                    Color.Transparent
                },
                animationSpec = tween(200),
                label = "nav_pill_color",
            )
            val iconColor by animateColorAsState(
                targetValue = if (isSelected) {
                    MaterialTheme.colorScheme.onSurface
                } else {
                    MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.72f)
                },
                animationSpec = tween(200),
                label = "nav_icon_color",
            )
            Box(
                modifier = Modifier
                    .width(64.dp)
                    .height(42.dp)
                    .clip(RoundedCornerShape(50))
                    .background(pillColor)
                    .semantics {
                        role = Role.Tab
                        selected = isSelected
                        contentDescription = label
                    }
                    .clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = { onSelect(item.index) },
                    ),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = if (isSelected) item.selectedIcon else item.unselectedIcon,
                    contentDescription = null,
                    tint = iconColor,
                    modifier = Modifier.size(24.dp),
                )
            }
        }
    }
}
