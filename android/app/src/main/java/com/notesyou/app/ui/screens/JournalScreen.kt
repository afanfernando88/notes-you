package com.notesyou.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.LocalFireDepartment
import androidx.compose.material.icons.filled.RadioButtonUnchecked
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.notesyou.app.R
import com.notesyou.app.ui.MainUiState
import com.notesyou.app.ui.components.MarkdownPreview

private val MOOD_EMOJIS = listOf(1 to "😔", 2 to "😕", 3 to "😐", 4 to "🙂", 5 to "😄")

@Composable
fun JournalScreen(
    state: MainUiState,
    onSaveJournal: (date: String, prompt: String?, mood: Int, body: String) -> Unit,
    onUpdateJournalDraft: (date: String, mood: Int, body: String) -> Unit,
    onClearJournalDraft: () -> Unit,
    onToggleHabit: (String) -> Unit,
    onDeleteHabit: (String) -> Unit,
) {
    val haptic = LocalHapticFeedback.current
    val existingToday = remember(state.journalEntries, state.todayDate) {
        state.journalEntries.firstOrNull { it.entryDate == state.todayDate }
    }
    val defaultPrompt = stringResource(R.string.journal_prompt_default)

    val activeDraft = state.journalDraft?.takeIf { it.date == state.todayDate }
    val mood = activeDraft?.mood ?: (existingToday?.mood ?: 4)
    val body = activeDraft?.body ?: (existingToday?.body ?: "")
    val isDirty = activeDraft != null && (
        activeDraft.mood != (existingToday?.mood ?: 4) ||
            activeDraft.body != (existingToday?.body ?: "")
        )

    var isPreview by rememberSaveable { mutableStateOf(false) }
    var showDiscardConfirm by remember { mutableStateOf(false) }
    var pendingDeleteHabitId by remember { mutableStateOf<String?>(null) }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 96.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item {
            ElevatedCard(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(24.dp),
            ) {
                Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(
                            text = "${stringResource(R.string.journal_prompt_label)} • ${state.todayDate}",
                            style = MaterialTheme.typography.labelLarge,
                            color = MaterialTheme.colorScheme.primary,
                            modifier = Modifier.weight(1f),
                        )
                        if (isDirty) {
                            Text(
                                text = stringResource(R.string.editor_unsaved_draft),
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.tertiary,
                            )
                        }
                    }
                    Text(
                        text = existingToday?.prompt ?: defaultPrompt,
                        style = MaterialTheme.typography.bodyLarge,
                    )

                    Text(stringResource(R.string.journal_mood_label), style = MaterialTheme.typography.labelLarge)
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        MOOD_EMOJIS.forEach { (value, emoji) ->
                            FilterChip(
                                selected = mood == value,
                                onClick = { onUpdateJournalDraft(state.todayDate, value, body) },
                                label = { Text(emoji) },
                            )
                        }
                    }

                    SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
                        SegmentedButton(
                            selected = !isPreview,
                            onClick = { isPreview = false },
                            shape = SegmentedButtonDefaults.itemShape(0, 2),
                        ) { Text(stringResource(R.string.action_edit)) }
                        SegmentedButton(
                            selected = isPreview,
                            onClick = { isPreview = true },
                            shape = SegmentedButtonDefaults.itemShape(1, 2),
                        ) { Text(stringResource(R.string.action_preview)) }
                    }

                    if (!isPreview) {
                        OutlinedTextField(
                            value = body,
                            onValueChange = { onUpdateJournalDraft(state.todayDate, mood, it) },
                            placeholder = { Text(stringResource(R.string.journal_body_hint)) },
                            minLines = 4,
                            modifier = Modifier.fillMaxWidth(),
                        )
                    } else {
                        MarkdownPreview(markdown = body)
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.End,
                    ) {
                        if (isDirty) {
                            TextButton(onClick = { showDiscardConfirm = true }) {
                                Text(stringResource(R.string.editor_discard_draft))
                            }
                        }
                        Button(
                            onClick = {
                                onSaveJournal(state.todayDate, defaultPrompt, mood, body)
                                onClearJournalDraft()
                            },
                        ) {
                            Text(stringResource(R.string.action_save))
                        }
                    }
                }
            }
        }

        item {
            Text(stringResource(R.string.journal_habits_section), style = MaterialTheme.typography.titleLarge)
        }

        if (state.habits.isEmpty()) {
            item {
                Text(
                    stringResource(R.string.today_no_habits),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        } else {
            items(state.habits, key = { it.id }) { habit ->
                Card(
                    modifier = Modifier
                        .fillMaxWidth()
                        .animateItem(),
                    shape = RoundedCornerShape(18.dp),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
                ) {
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 12.dp, vertical = 10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        IconButton(
                            onClick = {
                                haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                onToggleHabit(habit.id)
                            },
                        ) {
                            Icon(
                                imageVector = if (habit.completedToday) Icons.Filled.CheckCircle else Icons.Filled.RadioButtonUnchecked,
                                contentDescription = null,
                                tint = if (habit.completedToday) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                        Column(Modifier.weight(1f)) {
                            Text(habit.title, style = MaterialTheme.typography.titleMedium)
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                Icon(Icons.Filled.LocalFireDepartment, contentDescription = null, tint = MaterialTheme.colorScheme.primary)
                                Text(
                                    stringResource(R.string.streak_days, habit.currentStreak),
                                    style = MaterialTheme.typography.labelLarge,
                                )
                                Text(
                                    stringResource(R.string.habit_best_streak, habit.longestStreak),
                                    style = MaterialTheme.typography.labelLarge,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                        }
                        IconButton(onClick = { pendingDeleteHabitId = habit.id }) {
                            Icon(Icons.Filled.Delete, contentDescription = stringResource(R.string.action_delete))
                        }
                    }
                }
            }
        }

        item {
            Spacer(Modifier.height(4.dp))
            Text(stringResource(R.string.journal_timeline), style = MaterialTheme.typography.titleLarge)
        }

        items(state.journalEntries, key = { it.id }) { entry ->
            Card(
                modifier = Modifier
                    .fillMaxWidth()
                    .animateItem(),
                shape = RoundedCornerShape(18.dp),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
            ) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(entry.entryDate, style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
                        Text(MOOD_EMOJIS.firstOrNull { it.first == entry.mood }?.second ?: "😐")
                    }
                    Text(entry.body, style = MaterialTheme.typography.bodyMedium)
                }
            }
        }
    }

    if (showDiscardConfirm) {
        AlertDialog(
            onDismissRequest = { showDiscardConfirm = false },
            title = { Text(stringResource(R.string.editor_discard_title)) },
            text = { Text(stringResource(R.string.editor_discard_message)) },
            confirmButton = {
                Button(
                    onClick = {
                        showDiscardConfirm = false
                        onClearJournalDraft()
                    },
                ) {
                    Text(stringResource(R.string.editor_discard_confirm))
                }
            },
            dismissButton = {
                OutlinedButton(onClick = { showDiscardConfirm = false }) {
                    Text(stringResource(R.string.editor_keep_editing))
                }
            },
        )
    }

    pendingDeleteHabitId?.let { habitId ->
        AlertDialog(
            onDismissRequest = { pendingDeleteHabitId = null },
            title = { Text(stringResource(R.string.confirm_delete_habit_title)) },
            text = { Text(stringResource(R.string.confirm_delete_habit_message)) },
            confirmButton = {
                Button(
                    onClick = {
                        pendingDeleteHabitId = null
                        onDeleteHabit(habitId)
                    },
                ) {
                    Text(stringResource(R.string.action_delete))
                }
            },
            dismissButton = {
                OutlinedButton(onClick = { pendingDeleteHabitId = null }) {
                    Text(stringResource(R.string.action_cancel))
                }
            },
        )
    }
}
