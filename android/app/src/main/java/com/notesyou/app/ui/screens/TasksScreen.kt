package com.notesyou.app.ui.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.ArrowDownward
import androidx.compose.material.icons.filled.ArrowUpward
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import com.notesyou.app.R
import com.notesyou.app.ui.MainUiState
import uniffi.notes_you_core.Checklist
import uniffi.notes_you_core.Task
import uniffi.notes_you_core.TaskPriority

private enum class TaskFilter { TODAY, UPCOMING, ALL, COMPLETED }

@Composable
fun TasksScreen(
    state: MainUiState,
    onToggleTask: (Task, Boolean) -> Unit,
    onDeleteTask: (String) -> Unit,
    onAddSubtask: (String, String) -> Unit,
    onToggleSubtask: (String, Boolean) -> Unit,
    onAddChecklistItem: (String, String) -> Unit,
    onToggleChecklistItem: (String, Boolean) -> Unit,
    onMoveChecklistItem: (Checklist, Int, Int) -> Unit,
    onResetChecklist: (String) -> Unit,
    onDeleteChecklist: (String) -> Unit,
) {
    var mode by remember { mutableIntStateOf(0) } // 0 = Tasks, 1 = Lists
    var filter by remember { mutableStateOf(TaskFilter.TODAY) }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp),
    ) {
        SingleChoiceSegmentedButtonRow(
            modifier = Modifier
                .fillMaxWidth()
                .padding(vertical = 10.dp),
        ) {
            SegmentedButton(
                selected = mode == 0,
                onClick = { mode = 0 },
                shape = SegmentedButtonDefaults.itemShape(0, 2),
            ) { Text(stringResource(R.string.tasks_tab_tasks)) }
            SegmentedButton(
                selected = mode == 1,
                onClick = { mode = 1 },
                shape = SegmentedButtonDefaults.itemShape(1, 2),
            ) { Text(stringResource(R.string.tasks_tab_lists)) }
        }

        if (mode == 0) {
            LazyRow(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                modifier = Modifier.padding(bottom = 10.dp),
            ) {
                items(TaskFilter.entries) { f ->
                    val labelRes = when (f) {
                        TaskFilter.TODAY -> R.string.tasks_filter_today
                        TaskFilter.UPCOMING -> R.string.tasks_filter_upcoming
                        TaskFilter.ALL -> R.string.tasks_filter_all
                        TaskFilter.COMPLETED -> R.string.tasks_filter_completed
                    }
                    FilterChip(
                        selected = filter == f,
                        onClick = { filter = f },
                        label = { Text(stringResource(labelRes)) },
                    )
                }
            }

            val filtered = state.tasks.filter { task ->
                when (filter) {
                    TaskFilter.TODAY -> !task.isCompleted && (task.dueDate == null || task.dueDate!! <= state.todayDate)
                    TaskFilter.UPCOMING -> !task.isCompleted && task.dueDate != null && task.dueDate!! > state.todayDate
                    TaskFilter.ALL -> !task.isCompleted
                    TaskFilter.COMPLETED -> task.isCompleted
                }
            }

            if (filtered.isEmpty()) {
                Column(
                    modifier = Modifier.fillMaxSize(),
                    verticalArrangement = Arrangement.Center,
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        stringResource(R.string.tasks_empty),
                        style = MaterialTheme.typography.bodyLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            } else {
                LazyColumn(
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                    contentPadding = PaddingValues(bottom = 96.dp),
                ) {
                    items(filtered, key = { it.id }) { task ->
                        TaskCard(
                            task = task,
                            onToggle = { onToggleTask(task, it) },
                            onDelete = { onDeleteTask(task.id) },
                            onAddSubtask = { onAddSubtask(task.id, it) },
                            onToggleSubtask = onToggleSubtask,
                        )
                    }
                }
            }
        } else {
            if (state.checklists.isEmpty()) {
                Column(
                    modifier = Modifier.fillMaxSize(),
                    verticalArrangement = Arrangement.Center,
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        stringResource(R.string.checklist_empty),
                        style = MaterialTheme.typography.bodyLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            } else {
                LazyColumn(
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                    contentPadding = PaddingValues(bottom = 96.dp),
                ) {
                    items(state.checklists, key = { it.id }) { list ->
                        ChecklistCard(
                            list = list,
                            onAddItem = { onAddChecklistItem(list.id, it) },
                            onToggleItem = onToggleChecklistItem,
                            onMoveItem = { idx, delta -> onMoveChecklistItem(list, idx, delta) },
                            onReset = { onResetChecklist(list.id) },
                            onDelete = { onDeleteChecklist(list.id) },
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun TaskCard(
    task: Task,
    onToggle: (Boolean) -> Unit,
    onDelete: () -> Unit,
    onAddSubtask: (String) -> Unit,
    onToggleSubtask: (String, Boolean) -> Unit,
) {
    var newSubtask by remember { mutableStateOf("") }
    val priorityRes = when (task.priority) {
        TaskPriority.LOW -> R.string.priority_low
        TaskPriority.MEDIUM -> R.string.priority_medium
        TaskPriority.HIGH -> R.string.priority_high
        TaskPriority.URGENT -> R.string.priority_urgent
    }

    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(20.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
    ) {
        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Checkbox(checked = task.isCompleted, onCheckedChange = onToggle)
                Column(Modifier.weight(1f)) {
                    Text(
                        text = task.title,
                        style = MaterialTheme.typography.titleMedium,
                        textDecoration = if (task.isCompleted) TextDecoration.LineThrough else TextDecoration.None,
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        Surface(
                            shape = RoundedCornerShape(8.dp),
                            color = MaterialTheme.colorScheme.secondaryContainer,
                        ) {
                            Text(
                                stringResource(priorityRes),
                                style = MaterialTheme.typography.labelLarge,
                                modifier = Modifier.padding(horizontal = 6.dp, vertical = 2.dp),
                            )
                        }
                        task.dueDate?.let {
                            Text(it, style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
                IconButton(onClick = onDelete) {
                    Icon(Icons.Filled.Delete, contentDescription = stringResource(R.string.action_delete))
                }
            }

            task.subtasks.forEach { sub ->
                Row(
                    modifier = Modifier.padding(start = 24.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Checkbox(checked = sub.isDone, onCheckedChange = { onToggleSubtask(sub.id, it) })
                    Text(
                        sub.title,
                        style = MaterialTheme.typography.bodyMedium,
                        textDecoration = if (sub.isDone) TextDecoration.LineThrough else TextDecoration.None,
                    )
                }
            }

            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 24.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                OutlinedTextField(
                    value = newSubtask,
                    onValueChange = { newSubtask = it },
                    placeholder = { Text(stringResource(R.string.subtask_hint)) },
                    singleLine = true,
                    modifier = Modifier.weight(1f),
                )
                Spacer(Modifier.width(6.dp))
                IconButton(
                    enabled = newSubtask.isNotBlank(),
                    onClick = {
                        onAddSubtask(newSubtask)
                        newSubtask = ""
                    },
                ) {
                    Icon(Icons.Filled.Add, contentDescription = stringResource(R.string.action_add))
                }
            }
        }
    }
}

@Composable
private fun ChecklistCard(
    list: Checklist,
    onAddItem: (String) -> Unit,
    onToggleItem: (String, Boolean) -> Unit,
    onMoveItem: (Int, Int) -> Unit,
    onReset: () -> Unit,
    onDelete: () -> Unit,
) {
    var newItem by remember { mutableStateOf("") }

    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(20.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
    ) {
        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(list.title, style = MaterialTheme.typography.titleMedium, modifier = Modifier.weight(1f))
                IconButton(onClick = onReset) {
                    Icon(Icons.Filled.Refresh, contentDescription = stringResource(R.string.action_reset))
                }
                IconButton(onClick = onDelete) {
                    Icon(Icons.Filled.Delete, contentDescription = stringResource(R.string.action_delete))
                }
            }

            list.items.forEachIndexed { idx, item ->
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Checkbox(checked = item.isChecked, onCheckedChange = { onToggleItem(item.id, it) })
                    Text(
                        item.text,
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.weight(1f),
                        textDecoration = if (item.isChecked) TextDecoration.LineThrough else TextDecoration.None,
                    )
                    IconButton(enabled = idx > 0, onClick = { onMoveItem(idx, -1) }) {
                        Icon(Icons.Filled.ArrowUpward, contentDescription = null)
                    }
                    IconButton(enabled = idx < list.items.lastIndex, onClick = { onMoveItem(idx, 1) }) {
                        Icon(Icons.Filled.ArrowDownward, contentDescription = null)
                    }
                }
            }

            Row(verticalAlignment = Alignment.CenterVertically) {
                OutlinedTextField(
                    value = newItem,
                    onValueChange = { newItem = it },
                    placeholder = { Text(stringResource(R.string.checklist_item_hint)) },
                    singleLine = true,
                    modifier = Modifier.weight(1f),
                )
                IconButton(
                    enabled = newItem.isNotBlank(),
                    onClick = {
                        onAddItem(newItem)
                        newItem = ""
                    },
                ) {
                    Icon(Icons.Filled.Add, contentDescription = stringResource(R.string.action_add))
                }
            }
        }
    }
}
