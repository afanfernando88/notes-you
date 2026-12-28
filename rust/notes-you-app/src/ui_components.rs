use crate::app::{ConfirmAction, NoteEditorState, NotesYouApp, QuickCaptureKind, Screen};
use crate::theme::Palette;
use egui::{Align, CornerRadius, Layout, RichText, Stroke};
use notes_you_core::{MarkdownBlockKind, SearchEntityType, parse_markdown_blocks};

pub fn show_top_bar(app: &mut NotesYouApp, ui: &mut egui::Ui, palette: &Palette) {
    let s = app.strings();
    let title = match app.current_screen {
        Screen::Today => s.app_name,
        Screen::Notes => s.nav_notes,
        Screen::Tasks => s.nav_tasks,
        Screen::Journal => s.nav_journal,
        Screen::Settings => s.settings_title,
    };

    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(22.0).strong().color(palette.text));

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let settings_active = app.current_screen == Screen::Settings;
            let settings_btn = egui::Button::new(RichText::new(s.settings_title).size(13.0).color(
                if settings_active {
                    palette.on_primary
                } else {
                    palette.text
                },
            ))
            .fill(if settings_active {
                palette.primary
            } else {
                palette.surface_high
            });
            if ui.add(settings_btn).clicked() {
                app.current_screen = if settings_active {
                    Screen::Today
                } else {
                    Screen::Settings
                };
            }

            if ui
                .button(RichText::new("Search").size(13.0).color(palette.text))
                .clicked()
            {
                app.show_search = true;
                app.run_search();
            }

            let add_btn = egui::Button::new(
                RichText::new("+")
                    .size(18.0)
                    .strong()
                    .color(palette.on_primary),
            )
            .fill(palette.primary)
            .corner_radius(CornerRadius::same(18))
            .min_size(egui::vec2(36.0, 34.0));
            if ui.add(add_btn).clicked() {
                app.show_quick_capture = true;
            }
        });
    });
}

pub fn show_bottom_nav(app: &mut NotesYouApp, ui: &mut egui::Ui, palette: &Palette) {
    let s = app.strings();
    let items = [
        (Screen::Today, s.nav_today),
        (Screen::Notes, s.nav_notes),
        (Screen::Tasks, s.nav_tasks),
        (Screen::Journal, s.nav_journal),
    ];

    ui.columns(items.len(), |cols| {
        for (i, (screen, label)) in items.into_iter().enumerate() {
            let active = app.current_screen == screen;
            let col = &mut cols[i];
            col.vertical_centered(|ui| {
                let btn =
                    egui::Button::new(RichText::new(label).size(13.5).strong().color(if active {
                        palette.on_primary
                    } else {
                        palette.text_muted
                    }))
                    .fill(if active {
                        palette.primary
                    } else {
                        palette.surface
                    })
                    .stroke(Stroke::new(
                        1.0,
                        if active {
                            palette.primary
                        } else {
                            egui::Color32::TRANSPARENT
                        },
                    ))
                    .corner_radius(CornerRadius::same(18))
                    .min_size(egui::vec2(ui.available_width() - 4.0, 36.0));
                if ui.add(btn).clicked() {
                    app.current_screen = screen;
                    app.refresh_all();
                    if screen == Screen::Journal {
                        app.load_today_journal_into_editor();
                    }
                }
            });
        }
    });
}

pub fn show_quick_capture_modal(app: &mut NotesYouApp, ctx: &egui::Context, palette: &Palette) {
    if !app.show_quick_capture {
        return;
    }
    let s = app.strings();

    egui::Window::new(s.quick_capture_title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            egui::Frame::NONE
                .fill(palette.surface)
                .stroke(Stroke::new(1.5, palette.outline))
                .corner_radius(CornerRadius::same(20))
                .inner_margin(egui::Margin::same(18)),
        )
        .show(ctx, |ui| {
            ui.set_min_width(300.0);
            ui.horizontal_wrapped(|ui| {
                let kinds = [
                    (QuickCaptureKind::Note, s.quick_capture_note),
                    (QuickCaptureKind::Task, s.quick_capture_task),
                    (QuickCaptureKind::Checklist, s.quick_capture_checklist),
                    (QuickCaptureKind::Habit, s.quick_capture_habit),
                ];
                for (kind, label) in kinds {
                    let active = app.quick_capture_kind == kind;
                    let btn = egui::Button::new(RichText::new(label).size(13.0).color(if active {
                        palette.on_primary
                    } else {
                        palette.text
                    }))
                    .fill(if active {
                        palette.primary
                    } else {
                        palette.surface_high
                    });
                    if ui.add(btn).clicked() {
                        app.quick_capture_kind = kind;
                    }
                }
            });

            ui.add_space(10.0);
            let input = ui.add(
                egui::TextEdit::singleline(&mut app.quick_capture_text)
                    .hint_text(s.quick_capture_hint)
                    .desired_width(f32::INFINITY),
            );
            if input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                app.submit_quick_capture();
            }

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button(s.action_cancel).clicked() {
                    app.show_quick_capture = false;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let save_btn =
                        egui::Button::new(RichText::new(s.action_add).color(palette.on_primary))
                            .fill(palette.primary);
                    if ui.add(save_btn).clicked() {
                        app.submit_quick_capture();
                    }
                });
            });
        });
}

pub fn show_search_modal(app: &mut NotesYouApp, ctx: &egui::Context, palette: &Palette) {
    if !app.show_search {
        return;
    }
    let s = app.strings();

    egui::Window::new(s.search_title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_TOP, [0.0, 56.0])
        .frame(
            egui::Frame::NONE
                .fill(palette.surface)
                .stroke(Stroke::new(1.5, palette.outline))
                .corner_radius(CornerRadius::same(20))
                .inner_margin(egui::Margin::same(16)),
        )
        .show(ctx, |ui| {
            ui.set_min_width(320.0);
            ui.horizontal(|ui| {
                let changed = ui
                    .add(
                        egui::TextEdit::singleline(&mut app.search_query)
                            .hint_text(s.action_search)
                            .desired_width(240.0),
                    )
                    .changed();
                if changed {
                    app.run_search();
                }
                if ui.button(s.action_close).clicked() {
                    app.show_search = false;
                }
            });

            ui.add_space(8.0);
            egui::ScrollArea::vertical()
                .max_height(320.0)
                .show(ui, |ui| {
                    if app.search_results.is_empty() {
                        ui.label(RichText::new(s.search_empty).color(palette.text_muted));
                    } else {
                        let hits = app.search_results.clone();
                        for hit in hits {
                            let badge = match hit.entity_type {
                                SearchEntityType::Note => s.search_type_note,
                                SearchEntityType::Task => s.search_type_task,
                                SearchEntityType::Journal => s.search_type_journal,
                            };
                            palette.card_frame().show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(badge)
                                            .size(11.0)
                                            .strong()
                                            .color(palette.primary),
                                    );
                                    ui.label(
                                        RichText::new(&hit.title).strong().color(palette.text),
                                    );
                                });
                                if !hit.snippet.is_empty() {
                                    ui.label(
                                        RichText::new(&hit.snippet)
                                            .size(12.0)
                                            .color(palette.text_muted),
                                    );
                                }
                                if ui.small_button(s.action_edit).clicked() {
                                    match hit.entity_type {
                                        SearchEntityType::Note => {
                                            if let Ok(Some(note)) =
                                                app.core.get_note(hit.entity_id.clone())
                                            {
                                                app.note_editor =
                                                    Some(NoteEditorState::from_note(&note));
                                                app.current_screen = Screen::Notes;
                                            }
                                        }
                                        SearchEntityType::Task => {
                                            app.current_screen = Screen::Tasks;
                                        }
                                        SearchEntityType::Journal => {
                                            app.current_screen = Screen::Journal;
                                            app.load_today_journal_into_editor();
                                        }
                                    }
                                    app.show_search = false;
                                }
                            });
                            ui.add_space(6.0);
                        }
                    }
                });
        });
}

pub fn show_confirm_dialog(
    app: &mut NotesYouApp,
    ctx: &egui::Context,
    palette: &Palette,
    now_secs: f64,
) {
    let Some(action) = app.confirm_action.clone() else {
        return;
    };
    let s = app.strings();

    let (title, message, confirm_label, cancel_label) = match &action {
        ConfirmAction::DeleteNoteForever(_) => (
            s.confirm_delete_forever_title,
            s.confirm_delete_forever_message,
            s.action_delete_forever,
            s.action_cancel,
        ),
        ConfirmAction::EmptyTrash => (
            s.confirm_empty_trash_title,
            s.confirm_empty_trash_message,
            s.action_empty_trash,
            s.action_cancel,
        ),
        ConfirmAction::DeleteHabit(_) => (
            s.confirm_delete_habit_title,
            s.confirm_delete_habit_message,
            s.action_delete,
            s.action_cancel,
        ),
        ConfirmAction::DiscardNoteEditor => (
            s.editor_discard_title,
            s.editor_discard_message,
            s.editor_discard_confirm,
            s.editor_keep_editing,
        ),
        ConfirmAction::ImportBackup(_) => (
            s.settings_import_confirm_title,
            s.settings_import_confirm_message,
            s.settings_import_confirm_action,
            s.action_cancel,
        ),
    };

    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .frame(
            egui::Frame::NONE
                .fill(palette.surface)
                .stroke(Stroke::new(1.5, palette.danger))
                .corner_radius(CornerRadius::same(20))
                .inner_margin(egui::Margin::same(18)),
        )
        .show(ctx, |ui| {
            ui.set_max_width(300.0);
            ui.label(RichText::new(message).color(palette.text));
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button(cancel_label).clicked() {
                    app.confirm_action = None;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let danger_btn =
                        egui::Button::new(RichText::new(confirm_label).color(egui::Color32::WHITE))
                            .fill(palette.danger);
                    if ui.add(danger_btn).clicked() {
                        app.confirm_action = None;
                        app.execute_confirm(action.clone(), now_secs);
                    }
                });
            });
        });
}

pub fn show_toast(app: &NotesYouApp, ctx: &egui::Context, palette: &Palette) {
    let Some((msg, _)) = &app.toast_message else {
        return;
    };

    egui::Area::new(egui::Id::unique("toast_area"))
        .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -72.0])
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(palette.surface_high)
                .stroke(Stroke::new(1.0, palette.primary))
                .corner_radius(CornerRadius::same(18))
                .inner_margin(egui::Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.label(RichText::new(msg).size(13.0).color(palette.text));
                });
        });
}

pub fn render_markdown_preview(ui: &mut egui::Ui, markdown: &str, palette: &Palette) {
    let blocks = parse_markdown_blocks(markdown.to_string());
    if blocks.is_empty() {
        return;
    }

    for block in blocks {
        match block.kind {
            MarkdownBlockKind::Heading1 => {
                ui.add_space(6.0);
                ui.label(
                    RichText::new(block.text)
                        .size(22.0)
                        .strong()
                        .color(palette.text),
                );
            }
            MarkdownBlockKind::Heading2 => {
                ui.add_space(4.0);
                ui.label(
                    RichText::new(block.text)
                        .size(18.0)
                        .strong()
                        .color(palette.text),
                );
            }
            MarkdownBlockKind::Heading3 => {
                ui.label(
                    RichText::new(block.text)
                        .size(16.0)
                        .strong()
                        .color(palette.text),
                );
            }
            MarkdownBlockKind::Paragraph => {
                ui.label(RichText::new(block.text).size(14.5).color(palette.text));
            }
            MarkdownBlockKind::BulletItem => {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("*").strong().color(palette.primary));
                    ui.label(RichText::new(block.text).size(14.5).color(palette.text));
                });
            }
            MarkdownBlockKind::ChecklistItem => {
                let mark = if block.checked { "[x]" } else { "[ ]" };
                let text = if block.checked {
                    RichText::new(block.text)
                        .strikethrough()
                        .color(palette.text_muted)
                } else {
                    RichText::new(block.text).color(palette.text)
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(mark).monospace().color(palette.primary));
                    ui.label(text);
                });
            }
            MarkdownBlockKind::CodeBlock => {
                egui::Frame::NONE
                    .fill(palette.surface_high)
                    .stroke(Stroke::new(1.0, palette.outline))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(egui::Margin::same(10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(block.text)
                                .monospace()
                                .size(13.0)
                                .color(palette.text),
                        );
                    });
            }
            MarkdownBlockKind::Quote => {
                egui::Frame::NONE
                    .fill(palette.primary_container)
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(block.text).italics().color(palette.text));
                    });
            }
            MarkdownBlockKind::Divider => {
                ui.separator();
            }
        }
        ui.add_space(4.0);
    }
}
