package com.notesyou.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.notesyou.app.R

enum class QuickCaptureType {
    NOTE,
    TASK,
    CHECKLIST,
    HABIT,
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun QuickCaptureSheet(
    onDismiss: () -> Unit,
    onSave: (QuickCaptureType, String) -> Unit,
) {
    var selectedType by remember { mutableStateOf(QuickCaptureType.NOTE) }
    var input by remember { mutableStateOf("") }

    ModalBottomSheet(onDismissRequest = onDismiss) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 20.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                text = stringResource(R.string.quick_capture_title),
                style = MaterialTheme.typography.titleLarge,
            )

            LazyRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                items(QuickCaptureType.entries) { type ->
                    val labelRes = when (type) {
                        QuickCaptureType.NOTE -> R.string.quick_capture_note
                        QuickCaptureType.TASK -> R.string.quick_capture_task
                        QuickCaptureType.CHECKLIST -> R.string.quick_capture_checklist
                        QuickCaptureType.HABIT -> R.string.quick_capture_habit
                    }
                    FilterChip(
                        selected = selectedType == type,
                        onClick = { selectedType = type },
                        label = { Text(stringResource(labelRes)) },
                    )
                }
            }

            OutlinedTextField(
                value = input,
                onValueChange = { input = it },
                placeholder = { Text(stringResource(R.string.quick_capture_hint)) },
                modifier = Modifier.fillMaxWidth(),
                minLines = if (selectedType == QuickCaptureType.NOTE) 3 else 1,
            )

            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.End,
            ) {
                Button(
                    enabled = input.isNotBlank(),
                    onClick = {
                        onSave(selectedType, input.trim())
                        onDismiss()
                    },
                ) {
                    Text(stringResource(R.string.action_save))
                }
            }
            Spacer(Modifier.height(16.dp))
        }
    }
}
