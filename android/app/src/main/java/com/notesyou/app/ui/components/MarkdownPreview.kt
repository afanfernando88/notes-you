package com.notesyou.app.ui.components

import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AssistChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import uniffi.notes_you_core.MarkdownBlockKind
import uniffi.notes_you_core.parseMarkdownBlocks

@Composable
fun MarkdownFormattingToolbar(
    onInsert: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    val actions = listOf(
        "H1" to "# ",
        "H2" to "## ",
        "Bold" to "**text**",
        "Italic" to "*text*",
        "• List" to "- ",
        "☐ Task" to "- [ ] ",
        "Quote" to "> ",
        "Code" to "```\n\n```",
    )
    Row(
        modifier = modifier
            .fillMaxWidth()
            .horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        actions.forEach { (label, snippet) ->
            AssistChip(
                onClick = { onInsert(snippet) },
                label = { Text(label, style = MaterialTheme.typography.labelLarge) },
            )
        }
    }
}

@Composable
fun MarkdownPreview(
    markdown: String,
    modifier: Modifier = Modifier,
) {
    val blocks = remember(markdown) { parseMarkdownBlocks(markdown) }
    Column(
        modifier = modifier.fillMaxWidth(),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        blocks.forEach { block ->
            when (block.kind) {
                MarkdownBlockKind.HEADING1 -> Text(
                    text = block.text,
                    style = MaterialTheme.typography.headlineSmall,
                    fontWeight = FontWeight.Bold,
                )
                MarkdownBlockKind.HEADING2 -> Text(
                    text = block.text,
                    style = MaterialTheme.typography.titleLarge,
                    fontWeight = FontWeight.SemiBold,
                )
                MarkdownBlockKind.HEADING3 -> Text(
                    text = block.text,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                )
                MarkdownBlockKind.PARAGRAPH -> Text(
                    text = block.text,
                    style = MaterialTheme.typography.bodyLarge,
                )
                MarkdownBlockKind.BULLET_ITEM -> Row(verticalAlignment = Alignment.Top) {
                    Text("•", style = MaterialTheme.typography.bodyLarge, modifier = Modifier.padding(end = 8.dp))
                    Text(block.text, style = MaterialTheme.typography.bodyLarge)
                }
                MarkdownBlockKind.CHECKLIST_ITEM -> Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        text = if (block.checked) "☑" else "☐",
                        color = if (block.checked) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(end = 8.dp),
                    )
                    Text(
                        text = block.text,
                        style = MaterialTheme.typography.bodyLarge,
                        textDecoration = if (block.checked) TextDecoration.LineThrough else TextDecoration.None,
                    )
                }
                MarkdownBlockKind.CODE_BLOCK -> Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(12.dp),
                    color = MaterialTheme.colorScheme.surfaceContainerHigh,
                ) {
                    Text(
                        text = block.text,
                        fontFamily = FontFamily.Monospace,
                        style = MaterialTheme.typography.bodyMedium,
                        modifier = Modifier.padding(12.dp),
                    )
                }
                MarkdownBlockKind.QUOTE -> Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .clip(RoundedCornerShape(8.dp))
                        .background(MaterialTheme.colorScheme.surfaceContainerLow)
                        .padding(10.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Spacer(
                        modifier = Modifier
                            .width(3.dp)
                            .height(20.dp)
                            .background(MaterialTheme.colorScheme.primary),
                    )
                    Spacer(Modifier.width(10.dp))
                    Text(
                        text = block.text,
                        style = MaterialTheme.typography.bodyMedium,
                        fontStyle = FontStyle.Italic,
                    )
                }
                MarkdownBlockKind.DIVIDER -> HorizontalDivider(modifier = Modifier.padding(vertical = 4.dp))
            }
        }
    }
}
