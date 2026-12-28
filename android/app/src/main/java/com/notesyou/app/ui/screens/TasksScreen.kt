package com.notesyou.app.ui.screens

import android.Manifest
import android.app.DatePickerDialog
import android.app.TimePickerDialog
import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.ArrowDownward
import androidx.compose.material.icons.filled.ArrowUpward
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.NotificationsActive
import androidx.compose.material.icons.filled.Refresh
import androidx.compose.material.icons.filled.Repeat
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import com.notesyou.app.R
import com.notesyou.app.ui.MainUiState
import uniffi.notes_you_core.Checklist
import uniffi.notes_you_core.RecurrenceRule
import uniffi.notes_you_core.Task
import uniffi.notes_you_core.TaskPriority
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.util.Calendar
import java.util.Locale

private enum class TaskFilter { TODAY, UPCOMING, ALL, COMPLETED }

@Composable
fun TasksScreen(
    state: MainUiState,
    onToggleTask: (Task, Boolean) -> Unit,
    onSaveTask: (
        id: String?,
        title: String,
        description: String,
        priority: TaskPriority,
        dueDate: String?,
        reminderAt: Long?,
        recurrence: RecurrenceRule,
    ) -> Unit,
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
    var editingTask by remember { mutableStateOf<Task?>(null) }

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
                            modifier = Modifier.animateItem(),
                            task = task,
                            onToggle = { onToggleTask(task, it) },
                            onEdit = { editingTask = task },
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
                            modifier = Modifier.animateItem(),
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

    editingTask?.let { task ->
        TaskEditorDialog(
            task = task,
            onDismiss = { editingTask = null },
            onSave = { title, description, priority, dueDate, reminderAt, recurrence ->
                onSaveTask(task.id, title, description, priority, dueDate, reminderAt, recurrence)
                editingTask = null
            },
        )
    }
}

@Composable
private fun TaskCard(
    task: Task,
    onToggle: (Boolean) -> Unit,
    onEdit: () -> Unit,
    onDelete: () -> Unit,
    onAddSubtask: (String) -> Unit,
    onToggleSubtask: (String, Boolean) -> Unit,
    modifier: Modifier = Modifier,
) {
    val haptic = LocalHapticFeedback.current
    var newSubtask by remember { mutableStateOf("") }
    val priorityRes = when (task.priority) {
        TaskPriority.LOW -> R.string.priority_low
        TaskPriority.MEDIUM -> R.string.priority_medium
        TaskPriority.HIGH -> R.string.priority_high
        TaskPriority.URGENT -> R.string.priority_urgent
    }

    Card(
        modifier = modifier.fillMaxWidth(),
        shape = RoundedCornerShape(20.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
    ) {
        Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Checkbox(
                    checked = task.isCompleted,
                    onCheckedChange = {
                        haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                        onToggle(it)
                    },
                )
                Column(
                    Modifier
                        .weight(1f)
                        .clickable { onEdit() },
                ) {
                    Text(
                        text = task.title,
                        style = MaterialTheme.typography.titleMedium,
                        textDecoration = if (task.isCompleted) TextDecoration.LineThrough else TextDecoration.None,
                    )
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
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
                        if (task.recurrence != RecurrenceRule.NONE) {
                            Icon(
                                Icons.Filled.Repeat,
                                contentDescription = stringResource(R.string.task_recurrence_label),
                                modifier = Modifier.size(16.dp),
                                tint = MaterialTheme.colorScheme.primary,
                            )
                        }
                        if (task.reminderAt != null) {
                            Icon(
                                Icons.Filled.NotificationsActive,
                                contentDescription = stringResource(R.string.task_reminder_label),
                                modifier = Modifier.size(16.dp),
                                tint = MaterialTheme.colorScheme.primary,
                            )
                        }
                    }
                }
                IconButton(onClick = onEdit) {
                    Icon(Icons.Filled.Edit, contentDescription = stringResource(R.string.action_edit))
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
                    Checkbox(
                        checked = sub.isDone,
                        onCheckedChange = {
                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            onToggleSubtask(sub.id, it)
                        },
                    )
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
    modifier: Modifier = Modifier,
) {
    val haptic = LocalHapticFeedback.current
    var newItem by remember { mutableStateOf("") }

    Card(
        modifier = modifier.fillMaxWidth(),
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
                    Checkbox(
                        checked = item.isChecked,
                        onCheckedChange = {
                            haptic.performHapticFeedback(HapticFeedbackType.TextHandleMove)
                            onToggleItem(item.id, it)
                        },
                    )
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

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun TaskEditorDialog(
    task: Task,
    onDismiss: () -> Unit,
    onSave: (
        title: String,
        description: String,
        priority: TaskPriority,
        dueDate: String?,
        reminderAt: Long?,
        recurrence: RecurrenceRule,
    ) -> Unit,
) {
    val context = LocalContext.current
    var title by remember(task) { mutableStateOf(task.title) }
    var description by remember(task) { mutableStateOf(task.description) }
    var priority by remember(task) { mutableStateOf(task.priority) }
    var dueDate by remember(task) { mutableStateOf(task.dueDate) }
    var recurrence by remember(task) { mutableStateOf(task.recurrence) }
    var reminderAt by remember(task) { mutableStateOf(task.reminderAt) }
    var permissionDenied by remember { mutableStateOf(false) }

    val openReminderPickers = {
        val initial = Calendar.getInstance().apply {
            reminderAt?.let { timeInMillis = it }
        }
        DatePickerDialog(
            context,
            { _, year, month, day ->
                TimePickerDialog(
                    context,
                    { _, hour, minute ->
                        val picked = Calendar.getInstance().apply {
                            set(year, month, day, hour, minute, 0)
                            set(Calendar.MILLISECOND, 0)
                        }
                        reminderAt = picked.timeInMillis
                    },
                    initial.get(Calendar.HOUR_OF_DAY),
                    initial.get(Calendar.MINUTE),
                    true,
                ).show()
            },
            initial.get(Calendar.YEAR),
            initial.get(Calendar.MONTH),
            initial.get(Calendar.DAY_OF_MONTH),
        ).show()
    }

    val notificationPermissionLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission(),
    ) { granted ->
        if (granted) {
            permissionDenied = false
            openReminderPickers()
        } else {
            permissionDenied = true
        }
    }

    val formattedReminder = remember(reminderAt) {
        reminderAt?.let { millis ->
            val dt = Instant.ofEpochMilli(millis)
                .atZone(ZoneId.systemDefault())
                .toLocalDateTime()
            val formatter = DateTimeFormatter.ofLocalizedDateTime(FormatStyle.MEDIUM, FormatStyle.SHORT)
                .withLocale(Locale.getDefault())
            dt.format(formatter)
        }
    }

    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.task_edit_title)) },
        text = {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                OutlinedTextField(
                    value = title,
                    onValueChange = { title = it },
                    placeholder = { Text(stringResource(R.string.task_title_hint)) },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedTextField(
                    value = description,
                    onValueChange = { description = it },
                    placeholder = { Text(stringResource(R.string.task_desc_hint)) },
                    minLines = 2,
                    modifier = Modifier.fillMaxWidth(),
                )

                Text(stringResource(R.string.task_due_label), style = MaterialTheme.typography.labelLarge)
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    OutlinedButton(
                        onClick = {
                            val current = runCatching { LocalDate.parse(dueDate) }.getOrElse { LocalDate.now() }
                            DatePickerDialog(
                                context,
                                { _, year, month, day ->
                                    dueDate = LocalDate.of(year, month + 1, day).toString()
                                },
                                current.year,
                                current.monthValue - 1,
                                current.dayOfMonth,
                            ).show()
                        },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text(dueDate ?: stringResource(R.string.task_due_none))
                    }
                    if (dueDate != null) {
                        TextButton(onClick = { dueDate = null }) {
                            Text(stringResource(R.string.task_clear))
                        }
                    }
                }

                Text(stringResource(R.string.task_priority_label), style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf(
                        TaskPriority.LOW to R.string.priority_low,
                        TaskPriority.MEDIUM to R.string.priority_medium,
                        TaskPriority.HIGH to R.string.priority_high,
                        TaskPriority.URGENT to R.string.priority_urgent,
                    ).forEach { (value, labelRes) ->
                        FilterChip(
                            selected = priority == value,
                            onClick = { priority = value },
                            label = { Text(stringResource(labelRes)) },
                        )
                    }
                }

                Text(stringResource(R.string.task_recurrence_label), style = MaterialTheme.typography.labelLarge)
                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf(
                        RecurrenceRule.NONE to R.string.recurrence_none,
                        RecurrenceRule.DAILY to R.string.recurrence_daily,
                        RecurrenceRule.WEEKDAYS to R.string.recurrence_weekdays,
                        RecurrenceRule.WEEKLY to R.string.recurrence_weekly,
                        RecurrenceRule.MONTHLY to R.string.recurrence_monthly,
                    ).forEach { (value, labelRes) ->
                        FilterChip(
                            selected = recurrence == value,
                            onClick = { recurrence = value },
                            label = { Text(stringResource(labelRes)) },
                        )
                    }
                }

                Text(stringResource(R.string.task_reminder_label), style = MaterialTheme.typography.labelLarge)
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    OutlinedButton(
                        onClick = {
                            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
                                ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS)
                                != PackageManager.PERMISSION_GRANTED
                            ) {
                                notificationPermissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
                            } else {
                                permissionDenied = false
                                openReminderPickers()
                            }
                        },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text(formattedReminder ?: stringResource(R.string.task_reminder_set))
                    }
                    if (reminderAt != null) {
                        TextButton(onClick = { reminderAt = null }) {
                            Text(stringResource(R.string.task_clear))
                        }
                    }
                }
                if (permissionDenied) {
                    Text(
                        stringResource(R.string.task_notif_permission_denied),
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.error,
                    )
                }
            }
        },
        confirmButton = {
            Button(
                enabled = title.isNotBlank(),
                onClick = {
                    onSave(title.trim(), description.trim(), priority, dueDate, reminderAt, recurrence)
                },
            ) {
                Text(stringResource(R.string.action_save))
            }
        },
        dismissButton = {
            OutlinedButton(onClick = onDismiss) {
                Text(stringResource(R.string.action_cancel))
            }
        },
    )
}
