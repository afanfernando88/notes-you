use crate::app::{NoteEditorState, NotesYouApp, Screen};
use crate::theme::Palette;
use egui::{Align, Layout, RichText};

pub fn show(app: &mut NotesYouApp, ui: &mut egui::Ui, palette: &Palette) {
    let s = app.strings();
    let lang = app.prefs.language;

    ui.label(
        RichText::new(s.today_greeting)
            .size(26.0)
            .strong()
            .color(palette.text),
    );
    ui.label(
        RichText::new(&app.today_date)
            .size(13.0)
            .color(palette.text_muted),
    );
    ui.add_space(12.0);

    let Some(summary) = app.today_summary.clone() else {
        return;
    };

    // Stats strip
    ui.horizontal_wrapped(|ui| {
        palette.pill_frame(true).show(ui, |ui| {
            ui.label(
                RichText::new(s.stats_notes(summary.active_note_count, lang))
                    .size(13.0)
                    .strong()
                    .color(palette.text),
            );
        });
        palette.pill_frame(false).show(ui, |ui| {
            ui.label(
                RichText::new(s.stats_tasks(summary.open_task_count, lang))
                    .size(13.0)
                    .strong()
                    .color(palette.text),
            );
        });
        palette.pill_frame(false).show(ui, |ui| {
            ui.label(
                RichText::new(s.stats_habits(
                    summary.completed_today_habits,
                    summary.habits.len() as i32,
                    lang,
                ))
                .size(13.0)
                .strong()
                .color(palette.text),
            );
        });
    });

    ui.add_space(14.0);

    // Due Tasks Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(s.today_due_tasks)
                    .size(16.0)
                    .strong()
                    .color(palette.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button(s.nav_tasks).clicked() {
                    app.current_screen = Screen::Tasks;
                }
            });
        });
        ui.add_space(6.0);
        if summary.due_tasks.is_empty() {
            ui.label(RichText::new(s.today_no_due_tasks).color(palette.text_muted));
        } else {
            for task in &summary.due_tasks {
                ui.horizontal(|ui| {
                    let mut checked = task.is_completed;
                    if ui.checkbox(&mut checked, &task.title).changed() {
                        let _ = app.core.toggle_task_completed(task.id.clone(), checked);
                        app.refresh_all();
                    }
                    if let Some(due) = &task.due_date {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(RichText::new(due).size(11.5).color(palette.text_muted));
                        });
                    }
                });
            }
        }
    });

    ui.add_space(10.0);

    // Habits Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(s.today_habits)
                    .size(16.0)
                    .strong()
                    .color(palette.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button(s.nav_journal).clicked() {
                    app.current_screen = Screen::Journal;
                }
            });
        });
        ui.add_space(6.0);
        if summary.habits.is_empty() {
            ui.label(RichText::new(s.today_no_habits).color(palette.text_muted));
        } else {
            for habit in &summary.habits {
                ui.horizontal(|ui| {
                    let mut done = habit.completed_today;
                    if ui.checkbox(&mut done, &habit.title).changed() {
                        let _ = app
                            .core
                            .toggle_habit_log(habit.id.clone(), app.today_date.clone());
                        app.refresh_all();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(s.streak_days(habit.current_streak, lang))
                                .size(12.0)
                                .strong()
                                .color(palette.primary),
                        );
                    });
                });
            }
        }
    });

    ui.add_space(10.0);

    // Daily Journal Reflection Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(s.today_journal_card)
                    .size(16.0)
                    .strong()
                    .color(palette.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button(s.action_edit).clicked() {
                    app.current_screen = Screen::Journal;
                    app.load_today_journal_into_editor();
                }
            });
        });
        ui.add_space(6.0);
        if let Some(entry) = &summary.today_journal {
            let preview = if entry.body.trim().is_empty() {
                s.today_journal_empty
            } else {
                entry.body.as_str()
            };
            ui.label(RichText::new(preview).color(palette.text));
        } else {
            ui.label(RichText::new(s.today_journal_empty).color(palette.text_muted));
        }
    });

    ui.add_space(10.0);

    // Pinned Notes Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(s.today_pinned_notes)
                    .size(16.0)
                    .strong()
                    .color(palette.text),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button(s.nav_notes).clicked() {
                    app.current_screen = Screen::Notes;
                }
            });
        });
        ui.add_space(6.0);
        if summary.pinned_notes.is_empty() {
            ui.label(RichText::new(s.today_no_pinned).color(palette.text_muted));
        } else {
            for note in &summary.pinned_notes {
                let title = if note.title.trim().is_empty() {
                    s.note_new
                } else {
                    note.title.as_str()
                };
                if ui.button(title).clicked() {
                    app.note_editor = Some(NoteEditorState::from_note(note));
                    app.current_screen = Screen::Notes;
                }
            }
        }
    });
}
