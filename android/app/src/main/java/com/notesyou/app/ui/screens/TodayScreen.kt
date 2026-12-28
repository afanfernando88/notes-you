package com.notesyou.app.ui.screens

import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.LocalFireDepartment
import androidx.compose.material.icons.filled.RadioButtonUnchecked
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.notesyou.app.R
import com.notesyou.app.ui.MainUiState
import uniffi.notes_you_core.Note
import uniffi.notes_you_core.Task
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.util.Locale

@Composable
fun TodayScreen(
    state: MainUiState,
    localeTag: String,
    onSearchChange: (String) -> Unit,
    onToggleTask: (Task, Boolean) -> Unit,
    onToggleHabit: (String) -> Unit,
    onOpenJournalTab: () -> Unit,
    onOpenNote: (Note) -> Unit,
) {
    val haptic = LocalHapticFeedback.current
    val summary = state.todaySummary
    val formattedDate = remember(state.todayDate, localeTag) {
        val locale = if (localeTag == "id") Locale("id", "ID") else Locale.ENGLISH
        runCatching {
            LocalDate.parse(state.todayDate)
                .format(DateTimeFormatter.ofPattern("EEEE, d MMMM yyyy", locale))
        }.getOrDefault(state.todayDate)
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text(
                    text = stringResource(R.string.today_greeting),
                    style = MaterialTheme.typography.displaySmall,
                )
                Text(
                    text = formattedDate,
                    style = MaterialTheme.typography.bodyLarge,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }

        item {
            OutlinedTextField(
                value = state.searchQuery,
                onValueChange = onSearchChange,
                placeholder = { Text(stringResource(R.string.action_search)) },
                leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) },
                singleLine = true,
                shape = RoundedCornerShape(28.dp),
                modifier = Modifier.fillMaxWidth(),
            )
        }

        if (state.searchQuery.isNotBlank()) {
            items(state.searchHits, key = { "${it.entityType}-${it.entityId}" }) { hit ->
                Card(
                    modifier = Modifier
                        .fillMaxWidth()
                        .animateItem(),
                    colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
                ) {
                    Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text(hit.entityType.name, style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary)
                        Text(hit.title.ifBlank { "—" }, style = MaterialTheme.typography.titleMedium)
                        if (hit.snippet.isNotBlank()) {
                            Text(hit.snippet, style = MaterialTheme.typography.bodyMedium, maxLines = 2, overflow = TextOverflow.Ellipsis)
                        }
                    }
                }
            }
        } else {
            // Stats pills
            item {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    StatPill(
                        label = stringResource(R.string.today_stats_notes, summary?.activeNoteCount ?: 0),
                        modifier = Modifier.weight(1f),
                    )
                    StatPill(
                        label = stringResource(R.string.today_stats_tasks, summary?.openTaskCount ?: 0),
                        modifier = Modifier.weight(1f),
                    )
                    StatPill(
                        label = stringResource(
                            R.string.today_stats_habits,
                            summary?.completedTodayHabits ?: 0,
                            state.habits.size,
                        ),
                        modifier = Modifier.weight(1f),
                    )
                }
            }

            // Habits section
            item {
                Text(stringResource(R.string.today_habits), style = MaterialTheme.typography.titleLarge)
                Spacer(Modifier.height(8.dp))
                if (state.habits.isEmpty()) {
                    Text(
                        stringResource(R.string.today_no_habits),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                } else {
                    LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        items(state.habits, key = { it.id }) { habit ->
                            FilterChip(
                                modifier = Modifier.animateItem(),
                                selected = habit.completedToday,
                                onClick = {
                                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                    onToggleHabit(habit.id)
                                },
                                leadingIcon = {
                                    Icon(
                                        imageVector = if (habit.completedToday) Icons.Filled.CheckCircle else Icons.Filled.RadioButtonUnchecked,
                                        contentDescription = null,
                                    )
                                },
                                label = {
                                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                                        Text(habit.title)
                                        if (habit.currentStreak > 0) {
                                            Icon(Icons.Filled.LocalFireDepartment, contentDescription = null)
                                            Text(stringResource(R.string.streak_days, habit.currentStreak))
                                        }
                                    }
                                },
                            )
                        }
                    }
                }
            }

            // Due Today Tasks
            item {
                Text(stringResource(R.string.today_due_tasks), style = MaterialTheme.typography.titleLarge)
            }
            val dueTasks = summary?.dueTasks.orEmpty()
            if (dueTasks.isEmpty()) {
                item {
                    Card(
                        modifier = Modifier.fillMaxWidth(),
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
                    ) {
                        Text(
                            stringResource(R.string.today_no_due_tasks),
                            modifier = Modifier.padding(16.dp),
                            style = MaterialTheme.typography.bodyMedium,
                        )
                    }
                }
            } else {
                items(dueTasks, key = { it.id }) { task ->
                    Card(
                        modifier = Modifier
                            .fillMaxWidth()
                            .animateItem(),
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
                    ) {
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 12.dp, vertical = 10.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Checkbox(
                                checked = task.isCompleted,
                                onCheckedChange = {
                                    haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                                    onToggleTask(task, it)
                                },
                            )
                            Column(Modifier.weight(1f)) {
                                Text(task.title, style = MaterialTheme.typography.titleMedium)
                                if (task.description.isNotBlank()) {
                                    Text(task.description, style = MaterialTheme.typography.bodyMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                                }
                            }
                        }
                    }
                }
            }

            // Journal card
            item {
                val journal = summary?.todayJournal
                ElevatedCard(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clickable(onClick = onOpenJournalTab),
                    shape = RoundedCornerShape(24.dp),
                ) {
                    Column(Modifier.padding(18.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text(stringResource(R.string.today_journal_card), style = MaterialTheme.typography.titleMedium)
                        Text(
                            text = journal?.body?.takeIf { it.isNotBlank() } ?: stringResource(R.string.today_journal_empty),
                            style = MaterialTheme.typography.bodyMedium,
                            maxLines = 3,
                            overflow = TextOverflow.Ellipsis,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
            }

            // Pinned Notes
            item {
                Text(stringResource(R.string.today_pinned_notes), style = MaterialTheme.typography.titleLarge)
                Spacer(Modifier.height(8.dp))
                val pinned = summary?.pinnedNotes.orEmpty()
                if (pinned.isEmpty()) {
                    Text(
                        stringResource(R.string.today_no_pinned),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                } else {
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        pinned.forEach { note ->
                            Card(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clickable { onOpenNote(note) },
                                shape = RoundedCornerShape(18.dp),
                            ) {
                                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                                    Text(
                                        note.title.ifBlank { stringResource(R.string.note_new) },
                                        style = MaterialTheme.typography.titleMedium,
                                        fontWeight = FontWeight.SemiBold,
                                    )
                                    Text(
                                        note.body,
                                        style = MaterialTheme.typography.bodyMedium,
                                        maxLines = 2,
                                        overflow = TextOverflow.Ellipsis,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun StatPill(label: String, modifier: Modifier = Modifier) {
    Surface(
        modifier = modifier,
        shape = RoundedCornerShape(20.dp),
        color = MaterialTheme.colorScheme.primaryContainer,
    ) {
        Text(
            text = label,
            style = MaterialTheme.typography.labelLarge,
            color = MaterialTheme.colorScheme.onPrimaryContainer,
            modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
        )
    }
}
