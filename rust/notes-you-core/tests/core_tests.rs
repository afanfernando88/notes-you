use notes_you_core::{
    MarkdownBlockKind, NotesYouCore, RecurrenceRule, SearchEntityType, TaskPriority,
    parse_markdown_blocks,
};

#[test]
fn notes_crud_search_trash_and_markdown_export() {
    let core = NotesYouCore::open(":memory:".into()).unwrap();
    let folder = core.create_folder("Work".into(), "#1D6A5B".into()).unwrap();

    let note = core
        .upsert_note(
            None,
            "Architecture Plan".into(),
            "# Goals\n- Fast offline search\n- Clean UI".into(),
            Some(folder.id.clone()),
            Some("#1D6A5B".into()),
            vec!["rust".into(), "android".into()],
            true,
        )
        .unwrap();

    let listed = core.list_notes(false, false, None).unwrap();
    assert_eq!(listed.len(), 1);
    assert!(listed[0].is_pinned);

    let hits = core.search("offline".into(), 10).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].entity_type, SearchEntityType::Note);
    assert_eq!(hits[0].entity_id, note.id);

    let md = core.export_note_markdown(note.id.clone()).unwrap();
    assert!(md.contains("# Architecture Plan"));
    assert!(md.contains("tags: [rust, android]"));

    // Trash removes from active & search
    core.trash_note(note.id.clone()).unwrap();
    assert!(core.list_notes(false, false, None).unwrap().is_empty());
    assert!(core.search("offline".into(), 10).unwrap().is_empty());

    // Restore brings it back
    core.restore_note(note.id.clone()).unwrap();
    assert_eq!(core.list_notes(false, false, None).unwrap().len(), 1);
    assert_eq!(core.search("offline".into(), 10).unwrap().len(), 1);
}

#[test]
fn tasks_subtasks_and_recurring_spawn() {
    let core = NotesYouCore::open(":memory:".into()).unwrap();
    let task = core
        .upsert_task(
            None,
            "Daily Review".into(),
            "Check Inbox and tasks".into(),
            TaskPriority::High,
            Some("2026-12-27".into()),
            None,
            RecurrenceRule::Daily,
        )
        .unwrap();

    let sub = core
        .add_subtask(task.id.clone(), "Clear emails".into())
        .unwrap();
    core.toggle_subtask(sub.id, true).unwrap();

    let next = core
        .toggle_task_completed(task.id.clone(), true)
        .unwrap()
        .expect("recurring task should spawn next occurrence");
    assert_eq!(next.due_date.as_deref(), Some("2026-12-28"));
    assert!(!next.is_completed);
}

#[test]
fn checklists_reorder_and_reset() {
    let core = NotesYouCore::open(":memory:".into()).unwrap();
    let list = core
        .create_checklist("Morning Routine".into(), RecurrenceRule::Daily)
        .unwrap();

    let a = core
        .add_checklist_item(list.id.clone(), "Water".into())
        .unwrap();
    let b = core
        .add_checklist_item(list.id.clone(), "Stretch".into())
        .unwrap();

    core.toggle_checklist_item(a.id.clone(), true).unwrap();
    core.reorder_checklist_items(list.id.clone(), vec![b.id.clone(), a.id.clone()])
        .unwrap();

    let lists = core.list_checklists().unwrap();
    assert_eq!(lists[0].items[0].id, b.id);
    assert!(lists[0].items[1].is_checked);

    core.reset_checklist(list.id).unwrap();
    let lists_after = core.list_checklists().unwrap();
    assert!(lists_after[0].items.iter().all(|i| !i.is_checked));
}

#[test]
fn habits_streaks_and_journal_today_summary() {
    let core = NotesYouCore::open(":memory:".into()).unwrap();
    let habit = core
        .create_habit(
            "Read 20 min".into(),
            RecurrenceRule::Daily,
            "#1D6A5B".into(),
        )
        .unwrap();

    core.toggle_habit_log(habit.id.clone(), "2026-12-25".into())
        .unwrap();
    core.toggle_habit_log(habit.id.clone(), "2026-12-26".into())
        .unwrap();
    core.toggle_habit_log(habit.id.clone(), "2026-12-27".into())
        .unwrap();

    core.upsert_journal_entry(
        "2026-12-27".into(),
        Some("What went well today?".into()),
        5,
        "Built Notes You core!".into(),
    )
    .unwrap();

    let summary = core.get_today_summary("2026-12-27".into()).unwrap();
    assert_eq!(summary.completed_today_habits, 1);
    assert_eq!(summary.habits[0].current_streak, 3);
    assert_eq!(summary.habits[0].longest_streak, 3);
    assert!(summary.today_journal.is_some());
    assert_eq!(summary.today_journal.unwrap().mood, 5);
}

#[test]
fn backup_json_roundtrip() {
    let core = NotesYouCore::open(":memory:".into()).unwrap();
    core.upsert_note(
        None,
        "Keep Me".into(),
        "Backup body text".into(),
        None,
        None,
        vec!["backup".into()],
        false,
    )
    .unwrap();
    core.upsert_task(
        None,
        "Buy coffee".into(),
        "".into(),
        TaskPriority::Medium,
        Some("2026-12-28".into()),
        None,
        RecurrenceRule::None,
    )
    .unwrap();

    let json = core.export_backup_json().unwrap();
    let restored = NotesYouCore::open(":memory:".into()).unwrap();
    restored.import_backup_json(json).unwrap();

    assert_eq!(restored.list_notes(false, false, None).unwrap().len(), 1);
    assert_eq!(restored.list_tasks(true).unwrap().len(), 1);
    assert_eq!(restored.search("Backup".into(), 5).unwrap().len(), 1);
}

#[test]
fn markdown_block_parser_handles_common_syntax() {
    let blocks = parse_markdown_blocks(
        "# Title\n## Subtitle\n- item\n- [x] done\n- [ ] todo\n> quote\n```rust\nlet x = 1;\n```\n---\nhello"
            .into(),
    );
    assert_eq!(blocks[0].kind, MarkdownBlockKind::Heading1);
    assert_eq!(blocks[1].kind, MarkdownBlockKind::Heading2);
    assert_eq!(blocks[2].kind, MarkdownBlockKind::BulletItem);
    assert_eq!(blocks[3].kind, MarkdownBlockKind::ChecklistItem);
    assert!(blocks[3].checked);
    assert_eq!(blocks[4].kind, MarkdownBlockKind::ChecklistItem);
    assert!(!blocks[4].checked);
    assert_eq!(blocks[5].kind, MarkdownBlockKind::Quote);
    assert_eq!(blocks[6].kind, MarkdownBlockKind::CodeBlock);
    assert_eq!(blocks[7].kind, MarkdownBlockKind::Divider);
    assert_eq!(blocks[8].kind, MarkdownBlockKind::Paragraph);
}
