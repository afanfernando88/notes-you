use crate::app::{ConfirmAction, NoteEditorState, NotesFilter, NotesYouApp};
use crate::theme::Palette;
use crate::ui_components::render_markdown_preview;
use egui::{Align, CornerRadius, Layout, RichText, Stroke};

pub fn show(app: &mut NotesYouApp, ui: &mut egui::Ui, palette: &Palette, now_secs: f64) {
    let s = app.strings();

    // Filter chips
    ui.horizontal_wrapped(|ui| {
        let filters = [
            (NotesFilter::Active, s.notes_filter_active),
            (NotesFilter::Archived, s.notes_filter_archived),
            (NotesFilter::Trash, s.notes_filter_trash),
        ];
        for (filter, label) in filters {
            let active = app.notes_filter == filter;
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
                app.notes_filter = filter;
                app.refresh_all();
            }
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let new_btn = egui::Button::new(RichText::new(s.note_new).color(palette.on_primary))
                .fill(palette.primary);
            if ui.add(new_btn).clicked() {
                app.note_editor = Some(NoteEditorState::new_empty(app.selected_folder_id.clone()));
            }
        });
    });

    if app.notes_filter == NotesFilter::Trash && !app.notes.is_empty() {
        ui.add_space(6.0);
        let btn =
            egui::Button::new(RichText::new(s.action_empty_trash).color(egui::Color32::WHITE))
                .fill(palette.danger);
        if ui.add(btn).clicked() {
            app.confirm_action = Some(ConfirmAction::EmptyTrash);
        }
    }

    ui.add_space(10.0);

    if app.notes.is_empty() {
        ui.label(RichText::new(s.notes_empty).color(palette.text_muted));
        return;
    }

    let notes = app.notes.clone();
    for note in notes {
        palette.card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let display_title = if note.title.trim().is_empty() {
                    s.note_new
                } else {
                    note.title.as_str()
                };
                ui.label(
                    RichText::new(display_title)
                        .size(16.0)
                        .strong()
                        .color(palette.text),
                );
                if note.is_pinned {
                    ui.label(
                        RichText::new(format!("[{}]", s.action_pin))
                            .size(11.0)
                            .color(palette.primary),
                    );
                }
            });

            if !note.body.trim().is_empty() {
                let snippet: String = note.body.lines().take(3).collect::<Vec<_>>().join(" ");
                ui.label(RichText::new(snippet).size(13.0).color(palette.text_muted));
            }

            if !note.tags.is_empty() {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for tag in &note.tags {
                        palette.pill_frame(false).show(ui, |ui| {
                            ui.label(
                                RichText::new(format!("#{tag}"))
                                    .size(11.0)
                                    .color(palette.primary),
                            );
                        });
                    }
                });
            }

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| match app.notes_filter {
                NotesFilter::Active => {
                    if ui.small_button(s.action_edit).clicked() {
                        app.note_editor = Some(NoteEditorState::from_note(&note));
                    }
                    let pin_label = if note.is_pinned {
                        s.action_unpin
                    } else {
                        s.action_pin
                    };
                    if ui.small_button(pin_label).clicked() {
                        let _ = app.core.toggle_note_pin(note.id.clone());
                        app.refresh_all();
                    }
                    if ui.small_button(s.action_archive).clicked() {
                        let _ = app.core.set_note_archived(note.id.clone(), true);
                        app.refresh_all();
                    }
                    if ui.small_button(s.action_export_md).clicked() {
                        app.export_note_md(&note.id, now_secs);
                    }
                    if ui.small_button(s.action_delete).clicked() {
                        let _ = app.core.trash_note(note.id.clone());
                        app.refresh_all();
                    }
                }
                NotesFilter::Archived => {
                    if ui.small_button(s.action_edit).clicked() {
                        app.note_editor = Some(NoteEditorState::from_note(&note));
                    }
                    if ui.small_button(s.action_unarchive).clicked() {
                        let _ = app.core.set_note_archived(note.id.clone(), false);
                        app.refresh_all();
                    }
                    if ui.small_button(s.action_delete).clicked() {
                        let _ = app.core.trash_note(note.id.clone());
                        app.refresh_all();
                    }
                }
                NotesFilter::Trash => {
                    if ui.small_button(s.action_restore).clicked() {
                        let _ = app.core.restore_note(note.id.clone());
                        app.refresh_all();
                    }
                    if ui
                        .small_button(RichText::new(s.action_delete_forever).color(palette.danger))
                        .clicked()
                    {
                        app.confirm_action =
                            Some(ConfirmAction::DeleteNoteForever(note.id.clone()));
                    }
                }
            });
        });
        ui.add_space(8.0);
    }
}

pub fn show_note_editor(
    app: &mut NotesYouApp,
    ui: &mut egui::Ui,
    palette: &Palette,
    now_secs: f64,
) {
    let s = app.strings();

    egui::Panel::top("editor_top_bar")
        .frame(
            egui::Frame::NONE
                .fill(palette.surface)
                .stroke(Stroke::new(1.0, palette.outline))
                .inner_margin(egui::Margin::symmetric(12, 10)),
        )
        .show(ui, |ui| {
            let mut request_close = false;
            let mut request_save = false;
            let mut request_export = None;

            ui.horizontal(|ui| {
                if ui.button(s.action_back).clicked() {
                    request_close = true;
                }

                if let Some(editor) = &mut app.note_editor {
                    if editor.is_dirty() {
                        ui.label(
                            RichText::new(s.editor_unsaved_draft)
                                .size(11.5)
                                .color(palette.warning),
                        );
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let save_btn = egui::Button::new(
                            RichText::new(s.action_save).color(palette.on_primary),
                        )
                        .fill(palette.primary);
                        if ui.add(save_btn).clicked() {
                            request_save = true;
                        }

                        let mode_label = if editor.preview_mode {
                            s.action_edit
                        } else {
                            s.action_preview
                        };
                        if ui.button(mode_label).clicked() {
                            editor.preview_mode = !editor.preview_mode;
                        }

                        let pin_label = if editor.is_pinned {
                            s.action_unpin
                        } else {
                            s.action_pin
                        };
                        if ui.button(pin_label).clicked() {
                            editor.is_pinned = !editor.is_pinned;
                        }

                        if let Some(id) = &editor.id
                            && ui.button("MD").clicked()
                        {
                            request_export = Some(id.clone());
                        }
                    });
                }
            });

            if request_save {
                app.save_note_editor();
            } else if request_close {
                let dirty = app
                    .note_editor
                    .as_ref()
                    .map(|e| e.is_dirty())
                    .unwrap_or(false);
                if dirty {
                    app.confirm_action = Some(ConfirmAction::DiscardNoteEditor);
                } else {
                    app.note_editor = None;
                }
            }

            if let Some(note_id) = request_export {
                app.export_note_md(&note_id, now_secs);
            }
        });

    egui::CentralPanel::default()
        .frame(
            egui::Frame::NONE
                .fill(palette.bg)
                .inner_margin(egui::Margin::same(16)),
        )
        .show(ui, |ui| {
            let Some(editor) = &mut app.note_editor else {
                return;
            };
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut editor.title)
                        .hint_text(s.note_title_hint)
                        .font(egui::TextStyle::Heading)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(6.0);
                ui.add(
                    egui::TextEdit::singleline(&mut editor.tags_csv)
                        .hint_text(s.note_tags_hint)
                        .desired_width(f32::INFINITY),
                );
                ui.add_space(10.0);

                if editor.preview_mode {
                    egui::Frame::NONE
                        .fill(palette.surface)
                        .stroke(Stroke::new(1.0, palette.outline))
                        .corner_radius(CornerRadius::same(14))
                        .inner_margin(egui::Margin::same(14))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            render_markdown_preview(ui, &editor.body, palette);
                        });
                } else {
                    ui.add(
                        egui::TextEdit::multiline(&mut editor.body)
                            .hint_text(s.note_body_hint)
                            .desired_rows(18)
                            .desired_width(f32::INFINITY),
                    );
                }
            });
        });
}
