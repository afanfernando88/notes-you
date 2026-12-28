use crate::models::{MarkdownBlock, MarkdownBlockKind};

/// Parses a Markdown document into structured blocks for fast native Compose preview rendering.
#[uniffi::export]
pub fn parse_markdown_blocks(input: String) -> Vec<MarkdownBlock> {
    let mut blocks = Vec::new();
    let mut in_code_block = false;
    let mut code_lines: Vec<&str> = Vec::new();

    for line in input.lines() {
        let trimmed = line.trim_end();

        if trimmed.trim_start().starts_with("```") {
            if in_code_block {
                blocks.push(MarkdownBlock {
                    kind: MarkdownBlockKind::CodeBlock,
                    text: code_lines.join("\n"),
                    checked: false,
                });
                code_lines.clear();
                in_code_block = false;
            } else {
                in_code_block = true;
            }
            continue;
        }

        if in_code_block {
            code_lines.push(trimmed);
            continue;
        }

        let leading = trimmed.trim_start();
        if leading.is_empty() {
            continue;
        }

        if leading == "---" || leading == "***" {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::Divider,
                text: String::new(),
                checked: false,
            });
        } else if let Some(rest) = leading.strip_prefix("### ") {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::Heading3,
                text: rest.to_string(),
                checked: false,
            });
        } else if let Some(rest) = leading.strip_prefix("## ") {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::Heading2,
                text: rest.to_string(),
                checked: false,
            });
        } else if let Some(rest) = leading.strip_prefix("# ") {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::Heading1,
                text: rest.to_string(),
                checked: false,
            });
        } else if let Some(rest) = leading
            .strip_prefix("- [x] ")
            .or_else(|| leading.strip_prefix("- [X] "))
            .or_else(|| leading.strip_prefix("* [x] "))
        {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::ChecklistItem,
                text: rest.to_string(),
                checked: true,
            });
        } else if let Some(rest) = leading
            .strip_prefix("- [ ] ")
            .or_else(|| leading.strip_prefix("* [ ] "))
        {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::ChecklistItem,
                text: rest.to_string(),
                checked: false,
            });
        } else if let Some(rest) = leading
            .strip_prefix("- ")
            .or_else(|| leading.strip_prefix("* "))
        {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::BulletItem,
                text: rest.to_string(),
                checked: false,
            });
        } else if let Some(rest) = leading.strip_prefix("> ") {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::Quote,
                text: rest.to_string(),
                checked: false,
            });
        } else {
            blocks.push(MarkdownBlock {
                kind: MarkdownBlockKind::Paragraph,
                text: leading.to_string(),
                checked: false,
            });
        }
    }

    if in_code_block && !code_lines.is_empty() {
        blocks.push(MarkdownBlock {
            kind: MarkdownBlockKind::CodeBlock,
            text: code_lines.join("\n"),
            checked: false,
        });
    }

    blocks
}
