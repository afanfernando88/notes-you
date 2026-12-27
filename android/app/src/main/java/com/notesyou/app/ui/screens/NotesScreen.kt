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
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Archive
import androidx.compose.material.icons.filled.Delete
import androidx.compose.material.icons.filled.DeleteForever
import androidx.compose.material.icons.filled.PushPin
import androidx.compose.material.icons.filled.Restore
import androidx.compose.material.icons.outlined.PushPin
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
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
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.notesyou.app.R
import com.notesyou.app.ui.MainUiState
import com.notesyou.app.ui.NoteDraft
import com.notesyou.app.ui.components.MarkdownFormattingToolbar
import com.notesyou.app.ui.components.MarkdownPreview
import uniffi.notes_you_core.Note

private enum class NotesFilter { ACTIVE, ARCHIVED, TRASH }

@Composable
fun NotesScreen(
    state: MainUiState,
    noteDraft: NoteDraft?,
    onUpdateDraft: (title: String, body: String, tagsCsv: String) -> Unit,
    onDismissEditor: () -> Unit,
    onOpenNote: (Note?) -> Unit,
    onSaveNote: (id: String?, title: String, body: String, tagsCsv: String, isPinned: Boolean) -> Unit,
    onTogglePin: (String) -> Unit,
    onSetArchived: (String, Boolean) -> Unit,
    onTrash: (String) -> Unit,
    onRestore: (String) -> Unit,
    onDeleteForever: (String) -> Unit,
    onEmptyTrash: () -> Unit,
) {
    var filter by remember { mutableStateOf(NotesFilter.ACTIVE) }
    var pendingDeleteNoteId by remember { mutableStateOf<String?>(null) }
    var showEmptyTrashConfirm by remember { mutableStateOf(false) }

    val displayedNotes = when (filter) {
        NotesFilter.ACTIVE -> state.activeNotes
        NotesFilter.ARCHIVED -> state.archivedNotes
        NotesFilter.TRASH -> state.trashedNotes
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(horizontal = 16.dp),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(vertical = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            NotesFilter.entries.forEach { f ->
                val labelRes = when (f) {
                    NotesFilter.ACTIVE -> R.string.notes_filter_active
                    NotesFilter.ARCHIVED -> R.string.notes_filter_archived
                    NotesFilter.TRASH -> R.string.notes_filter_trash
                }
                FilterChip(
                    selected = filter == f,
                    onClick = { filter = f },
                    label = { Text(stringResource(labelRes)) },
                )
            }
            Spacer(Modifier.weight(1f))
            if (filter == NotesFilter.TRASH && displayedNotes.isNotEmpty()) {
                TextButton(onClick = { showEmptyTrashConfirm = true }) {
                    Text(stringResource(R.string.action_empty_trash))
                }
            }
        }

        if (displayedNotes.isEmpty()) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .padding(32.dp),
                verticalArrangement = Arrangement.Center,
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Text(
                    stringResource(R.string.notes_empty),
                    style = MaterialTheme.typography.bodyLarge,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Spacer(Modifier.height(12.dp))
                if (filter == NotesFilter.ACTIVE) {
                    Button(onClick = { onOpenNote(null) }) {
                        Text(stringResource(R.string.note_new))
                    }
                }
            }
        } else {
            LazyColumn(
                verticalArrangement = Arrangement.spacedBy(10.dp),
                contentPadding = PaddingValues(bottom = 96.dp),
            ) {
                items(displayedNotes, key = { it.id }) { note ->
                    Card(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { onOpenNote(note) },
                        shape = RoundedCornerShape(20.dp),
                        colors = CardDefaults.cardColors(
                            containerColor = if (note.isPinned) {
                                MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.45f)
                            } else {
                                MaterialTheme.colorScheme.surfaceContainerLow
                            },
                        ),
                    ) {
                        Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Text(
                                    text = note.title.ifBlank { stringResource(R.string.note_new) },
                                    style = MaterialTheme.typography.titleMedium,
                                    modifier = Modifier.weight(1f),
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                when (filter) {
                                    NotesFilter.ACTIVE -> {
                                        IconButton(onClick = { onTogglePin(note.id) }) {
                                            Icon(
                                                imageVector = if (note.isPinned) Icons.Filled.PushPin else Icons.Outlined.PushPin,
                                                contentDescription = stringResource(if (note.isPinned) R.string.action_unpin else R.string.action_pin),
                                            )
                                        }
                                        IconButton(onClick = { onSetArchived(note.id, true) }) {
                                            Icon(Icons.Filled.Archive, contentDescription = stringResource(R.string.action_archive))
                                        }
                                        IconButton(onClick = { onTrash(note.id) }) {
                                            Icon(Icons.Filled.Delete, contentDescription = stringResource(R.string.action_delete))
                                        }
                                    }
                                    NotesFilter.ARCHIVED -> {
                                        IconButton(onClick = { onSetArchived(note.id, false) }) {
                                            Icon(Icons.Filled.Restore, contentDescription = stringResource(R.string.action_unarchive))
                                        }
                                        IconButton(onClick = { onTrash(note.id) }) {
                                            Icon(Icons.Filled.Delete, contentDescription = stringResource(R.string.action_delete))
                                        }
                                    }
                                    NotesFilter.TRASH -> {
                                        IconButton(onClick = { onRestore(note.id) }) {
                                            Icon(Icons.Filled.Restore, contentDescription = stringResource(R.string.action_restore))
                                        }
                                        IconButton(onClick = { pendingDeleteNoteId = note.id }) {
                                            Icon(Icons.Filled.DeleteForever, contentDescription = stringResource(R.string.action_delete_forever))
                                        }
                                    }
                                }
                            }
                            if (note.body.isNotBlank()) {
                                Text(
                                    text = note.body,
                                    style = MaterialTheme.typography.bodyMedium,
                                    maxLines = 3,
                                    overflow = TextOverflow.Ellipsis,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                )
                            }
                            if (note.tags.isNotEmpty()) {
                                Text(
                                    text = note.tags.joinToString("  ") { "#$it" },
                                    style = MaterialTheme.typography.labelLarge,
                                    color = MaterialTheme.colorScheme.primary,
                                )
                            }
                        }
                    }
                }
            }
        }
    }

    if (noteDraft != null) {
        NoteEditorDialog(
            draft = noteDraft,
            onUpdateDraft = onUpdateDraft,
            onDismiss = onDismissEditor,
            onSave = {
                onSaveNote(
                    noteDraft.id,
                    noteDraft.title,
                    noteDraft.body,
                    noteDraft.tagsCsv,
                    noteDraft.isPinned,
                )
                onDismissEditor()
            },
        )
    }

    pendingDeleteNoteId?.let { noteId ->
        AlertDialog(
            onDismissRequest = { pendingDeleteNoteId = null },
            title = { Text(stringResource(R.string.confirm_delete_forever_title)) },
            text = { Text(stringResource(R.string.confirm_delete_forever_message)) },
            confirmButton = {
                Button(
                    onClick = {
                        pendingDeleteNoteId = null
                        onDeleteForever(noteId)
                    },
                ) {
                    Text(stringResource(R.string.action_delete_forever))
                }
            },
            dismissButton = {
                OutlinedButton(onClick = { pendingDeleteNoteId = null }) {
                    Text(stringResource(R.string.action_cancel))
                }
            },
        )
    }

    if (showEmptyTrashConfirm) {
        AlertDialog(
            onDismissRequest = { showEmptyTrashConfirm = false },
            title = { Text(stringResource(R.string.confirm_empty_trash_title)) },
            text = { Text(stringResource(R.string.confirm_empty_trash_message)) },
            confirmButton = {
                Button(
                    onClick = {
                        showEmptyTrashConfirm = false
                        onEmptyTrash()
                    },
                ) {
                    Text(stringResource(R.string.action_empty_trash))
                }
            },
            dismissButton = {
                OutlinedButton(onClick = { showEmptyTrashConfirm = false }) {
                    Text(stringResource(R.string.action_cancel))
                }
            },
        )
    }
}

@Composable
private fun NoteEditorDialog(
    draft: NoteDraft,
    onUpdateDraft: (title: String, body: String, tagsCsv: String) -> Unit,
    onDismiss: () -> Unit,
    onSave: () -> Unit,
) {
    var isPreview by rememberSaveable { mutableStateOf(false) }
    var showDiscardConfirm by remember { mutableStateOf(false) }

    val requestClose = {
        if (draft.isDirty) {
            showDiscardConfirm = true
        } else {
            onDismiss()
        }
    }

    AlertDialog(
        onDismissRequest = requestClose,
        title = {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(stringResource(if (draft.id == null) R.string.note_new else R.string.action_edit))
            }
        },
        text = {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
                    SegmentedButton(
                        selected = !isPreview,
                        onClick = { isPreview = false },
                        shape = SegmentedButtonDefaults.itemShape(index = 0, count = 2),
                    ) { Text(stringResource(R.string.action_edit)) }
                    SegmentedButton(
                        selected = isPreview,
                        onClick = { isPreview = true },
                        shape = SegmentedButtonDefaults.itemShape(index = 1, count = 2),
                    ) { Text(stringResource(R.string.action_preview)) }
                }

                OutlinedTextField(
                    value = draft.title,
                    onValueChange = { onUpdateDraft(it, draft.body, draft.tagsCsv) },
                    placeholder = { Text(stringResource(R.string.note_title_hint)) },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )

                if (!isPreview) {
                    MarkdownFormattingToolbar(
                        onInsert = { snippet ->
                            val newBody = if (draft.body.isEmpty() || draft.body.endsWith("\n")) {
                                "${draft.body}$snippet"
                            } else {
                                "${draft.body}\n$snippet"
                            }
                            onUpdateDraft(draft.title, newBody, draft.tagsCsv)
                        },
                    )
                    OutlinedTextField(
                        value = draft.body,
                        onValueChange = { onUpdateDraft(draft.title, it, draft.tagsCsv) },
                        placeholder = { Text(stringResource(R.string.note_body_hint)) },
                        minLines = 6,
                        modifier = Modifier.fillMaxWidth(),
                    )
                } else {
                    MarkdownPreview(markdown = draft.body)
                }

                OutlinedTextField(
                    value = draft.tagsCsv,
                    onValueChange = { onUpdateDraft(draft.title, draft.body, it) },
                    placeholder = { Text(stringResource(R.string.note_tags_hint)) },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        },
        confirmButton = {
            Button(onClick = onSave) {
                Text(stringResource(R.string.action_save))
            }
        },
        dismissButton = {
            OutlinedButton(onClick = requestClose) {
                Text(stringResource(R.string.action_cancel))
            }
        },
    )

    if (showDiscardConfirm) {
        AlertDialog(
            onDismissRequest = { showDiscardConfirm = false },
            title = { Text(stringResource(R.string.editor_discard_title)) },
            text = { Text(stringResource(R.string.editor_discard_message)) },
            confirmButton = {
                Button(
                    onClick = {
                        showDiscardConfirm = false
                        onDismiss()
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
}
