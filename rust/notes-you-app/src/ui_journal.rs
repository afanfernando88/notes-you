use crate::app::{ConfirmAction, NotesYouApp};
use crate::theme::Palette;
use egui::{Align, Layout, RichText};
use notes_you_core::RecurrenceRule;

pub fn show(app: &mut NotesYouApp, ui: &mut egui::Ui, palette: &Palette, now_secs: f64) {
    let s = app.strings();
    let lang = app.prefs.language;

    // Daily Journal Editor Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(format!("{} - {}", s.today_journal_card, app.today_date))
                .size(16.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new(s.journal_prompt_label)
                .size(12.0)
                .color(palette.primary),
        );
        ui.label(
            RichText::new(&app.journal_prompt)
                .size(13.0)
                .italics()
                .color(palette.text_muted),
        );

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(s.journal_mood_label)
                    .size(13.0)
                    .color(palette.text),
            );
            for mood in 1..=5 {
                let active = app.journal_mood == mood;
                let btn = egui::Button::new(RichText::new(format!("{mood}")).color(if active {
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
                    app.journal_mood = mood;
                }
            }
        });

        ui.add_space(8.0);
        ui.add(
            egui::TextEdit::multiline(&mut app.journal_body)
                .hint_text(s.journal_body_hint)
                .desired_rows(5)
                .desired_width(f32::INFINITY),
        );

        ui.add_space(8.0);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let save_btn =
                egui::Button::new(RichText::new(s.action_save).color(palette.on_primary))
                    .fill(palette.primary);
            if ui.add(save_btn).clicked() {
                let _ = app.core.upsert_journal_entry(
                    app.today_date.clone(),
                    Some(app.journal_prompt.clone()),
                    app.journal_mood,
                    app.journal_body.clone(),
                );
                app.refresh_all();
                app.show_toast(s.journal_saved, now_secs);
            }
        });
    });

    ui.add_space(12.0);

    // Habits & Streaks Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(s.journal_habits_section)
                .size(16.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut app.new_habit_title)
                    .hint_text(s.habit_title_hint)
                    .desired_width(210.0),
            );
            let add_btn = egui::Button::new(RichText::new(s.action_add).color(palette.on_primary))
                .fill(palette.primary);
            if ui.add(add_btn).clicked() {
                let title = app.new_habit_title.trim().to_string();
                if !title.is_empty() {
                    app.new_habit_title.clear();
                    let _ =
                        app.core
                            .create_habit(title, RecurrenceRule::Daily, "#1D6A5B".to_string());
                    app.refresh_all();
                }
            }
        });

        ui.add_space(8.0);
        if app.habits.is_empty() {
            ui.label(RichText::new(s.today_no_habits).color(palette.text_muted));
        } else {
            let habits = app.habits.clone();
            for habit in habits {
                ui.horizontal(|ui| {
                    let mut done = habit.completed_today;
                    if ui.checkbox(&mut done, &habit.title).changed() {
                        let _ = app
                            .core
                            .toggle_habit_log(habit.id.clone(), app.today_date.clone());
                        app.refresh_all();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .small_button(RichText::new(s.action_delete).color(palette.danger))
                            .clicked()
                        {
                            app.confirm_action = Some(ConfirmAction::DeleteHabit(habit.id.clone()));
                        }
                        ui.label(
                            RichText::new(s.best_streak(habit.longest_streak, lang))
                                .size(11.5)
                                .color(palette.text_muted),
                        );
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

    ui.add_space(12.0);

    // Journal Timeline
    if !app.journal_entries.is_empty() {
        ui.label(
            RichText::new(s.journal_timeline)
                .size(16.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(6.0);
        let entries = app.journal_entries.clone();
        for entry in entries {
            palette.card_frame().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(&entry.entry_date)
                            .strong()
                            .color(palette.primary),
                    );
                    ui.label(
                        RichText::new(format!("{} {}/5", s.journal_mood_label, entry.mood))
                            .size(12.0)
                            .color(palette.text_muted),
                    );
                });
                ui.label(RichText::new(&entry.body).color(palette.text));
            });
            ui.add_space(6.0);
        }
    }
}
