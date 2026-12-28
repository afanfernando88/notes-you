use crate::app::{NotesYouApp, TaskEditorState, TasksFilter, TasksTab};
use crate::theme::Palette;
use egui::{Align, CornerRadius, Layout, RichText, Stroke};
use notes_you_core::{RecurrenceRule, TaskPriority};

pub fn show(app: &mut NotesYouApp, ui: &mut egui::Ui, palette: &Palette) {
    let s = app.strings();

    // Top Tasks / Lists tab switcher
    ui.horizontal(|ui| {
        for (tab, label) in [
            (TasksTab::Tasks, s.tasks_tab_tasks),
            (TasksTab::Lists, s.tasks_tab_lists),
        ] {
            let active = app.tasks_tab == tab;
            let btn =
                egui::Button::new(RichText::new(label).size(14.0).strong().color(if active {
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
                app.tasks_tab = tab;
            }
        }
    });

    ui.add_space(10.0);

    match app.tasks_tab {
        TasksTab::Tasks => show_tasks_tab(app, ui, palette),
        TasksTab::Lists => show_lists_tab(app, ui, palette),
    }
}

fn show_tasks_tab(app: &mut NotesYouApp, ui: &mut egui::Ui, palette: &Palette) {
    let s = app.strings();

    ui.horizontal_wrapped(|ui| {
        let filters = [
            (TasksFilter::Today, s.tasks_filter_today),
            (TasksFilter::Upcoming, s.tasks_filter_upcoming),
            (TasksFilter::All, s.tasks_filter_all),
            (TasksFilter::Completed, s.tasks_filter_completed),
        ];
        for (filter, label) in filters {
            let active = app.tasks_filter == filter;
            let btn = egui::Button::new(RichText::new(label).size(12.5).color(if active {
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
                app.tasks_filter = filter;
            }
        }
    });

    ui.add_space(10.0);

    let today = app.today_date.clone();
    let filtered: Vec<_> = app
        .tasks
        .iter()
        .filter(|t| match app.tasks_filter {
            TasksFilter::Today => {
                !t.is_completed
                    && t.due_date
                        .as_deref()
                        .map(|d| d <= today.as_str())
                        .unwrap_or(false)
            }
            TasksFilter::Upcoming => {
                !t.is_completed
                    && t.due_date
                        .as_deref()
                        .map(|d| d > today.as_str())
                        .unwrap_or(false)
            }
            TasksFilter::All => !t.is_completed,
            TasksFilter::Completed => t.is_completed,
        })
        .cloned()
        .collect();

    if filtered.is_empty() {
        ui.label(RichText::new(s.tasks_empty).color(palette.text_muted));
        return;
    }

    for task in filtered {
        palette.card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let mut completed = task.is_completed;
                if ui.checkbox(&mut completed, &task.title).changed() {
                    let _ = app.core.toggle_task_completed(task.id.clone(), completed);
                    app.refresh_all();
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .small_button(RichText::new(s.action_delete).color(palette.danger))
                        .clicked()
                    {
                        let _ = app.core.delete_task(task.id.clone());
                        app.refresh_all();
                    }
                    if ui.small_button(s.action_edit).clicked() {
                        app.task_editor = Some(TaskEditorState::from_task(&task));
                    }
                });
            });

            if !task.description.trim().is_empty() {
                ui.label(
                    RichText::new(&task.description)
                        .size(12.5)
                        .color(palette.text_muted),
                );
            }

            ui.horizontal_wrapped(|ui| {
                let prio_label = match task.priority {
                    TaskPriority::Low => s.priority_low,
                    TaskPriority::Medium => s.priority_medium,
                    TaskPriority::High => s.priority_high,
                    TaskPriority::Urgent => s.priority_urgent,
                };
                let prio_color = match task.priority {
                    TaskPriority::Urgent => palette.danger,
                    TaskPriority::High => palette.warning,
                    TaskPriority::Medium => palette.primary,
                    TaskPriority::Low => palette.text_muted,
                };
                ui.label(
                    RichText::new(prio_label)
                        .size(11.5)
                        .strong()
                        .color(prio_color),
                );

                if let Some(due) = &task.due_date {
                    ui.label(RichText::new(due).size(11.5).color(palette.text_muted));
                }

                if task.recurrence != RecurrenceRule::None {
                    let rec_label = recurrence_label(task.recurrence, s);
                    ui.label(RichText::new(rec_label).size(11.5).color(palette.primary));
                }
            });

            // Subtasks
            if !task.subtasks.is_empty() {
                ui.add_space(4.0);
                for sub in &task.subtasks {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        let mut done = sub.is_done;
                        if ui.checkbox(&mut done, &sub.title).changed() {
                            let _ = app.core.toggle_subtask(sub.id.clone(), done);
                            app.refresh_all();
                        }
                        if ui.small_button("x").clicked() {
                            let _ = app.core.delete_subtask(sub.id.clone());
                            app.refresh_all();
                        }
                    });
                }
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let draft = app.new_subtask_draft.entry(task.id.clone()).or_default();
                ui.add(
                    egui::TextEdit::singleline(draft)
                        .hint_text(s.subtask_hint)
                        .desired_width(190.0),
                );
                if ui.small_button(s.action_add).clicked() {
                    let title = draft.trim().to_string();
                    if !title.is_empty() {
                        draft.clear();
                        let _ = app.core.add_subtask(task.id.clone(), title);
                        app.refresh_all();
                    }
                }
            });
        });
        ui.add_space(8.0);
    }
}

fn show_lists_tab(app: &mut NotesYouApp, ui: &mut egui::Ui, palette: &Palette) {
    let s = app.strings();

    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.new_checklist_title)
                .hint_text(s.checklist_new_title)
                .desired_width(220.0),
        );
        let add_btn = egui::Button::new(RichText::new(s.action_add).color(palette.on_primary))
            .fill(palette.primary);
        if ui.add(add_btn).clicked() {
            let title = app.new_checklist_title.trim().to_string();
            if !title.is_empty() {
                app.new_checklist_title.clear();
                let _ = app.core.create_checklist(title, RecurrenceRule::None);
                app.refresh_all();
            }
        }
    });

    ui.add_space(10.0);

    if app.checklists.is_empty() {
        ui.label(RichText::new(s.checklist_empty).color(palette.text_muted));
        return;
    }

    let lists = app.checklists.clone();
    for list in lists {
        palette.card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(&list.title)
                        .size(16.0)
                        .strong()
                        .color(palette.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .small_button(RichText::new(s.action_delete).color(palette.danger))
                        .clicked()
                    {
                        let _ = app.core.delete_checklist(list.id.clone());
                        app.refresh_all();
                    }
                    if ui.small_button(s.action_reset).clicked() {
                        let _ = app.core.reset_checklist(list.id.clone());
                        app.refresh_all();
                    }
                });
            });

            ui.add_space(6.0);
            for item in &list.items {
                ui.horizontal(|ui| {
                    let mut checked = item.is_checked;
                    if ui.checkbox(&mut checked, &item.text).changed() {
                        let _ = app.core.toggle_checklist_item(item.id.clone(), checked);
                        app.refresh_all();
                    }
                    if ui.small_button("x").clicked() {
                        let _ = app.core.delete_checklist_item(item.id.clone());
                        app.refresh_all();
                    }
                });
            }

            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let draft = app
                    .new_checklist_item_draft
                    .entry(list.id.clone())
                    .or_default();
                ui.add(
                    egui::TextEdit::singleline(draft)
                        .hint_text(s.checklist_item_hint)
                        .desired_width(200.0),
                );
                if ui.small_button(s.action_add).clicked() {
                    let text = draft.trim().to_string();
                    if !text.is_empty() {
                        draft.clear();
                        let _ = app.core.add_checklist_item(list.id.clone(), text);
                        app.refresh_all();
                    }
                }
            });
        });
        ui.add_space(8.0);
    }
}

pub fn show_task_editor_modal(app: &mut NotesYouApp, ctx: &egui::Context, palette: &Palette) {
    if app.task_editor.is_none() {
        return;
    }
    let s = app.strings();
    let mut save_clicked = false;
    let mut cancel_clicked = false;

    egui::Window::new(s.task_edit_title)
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
            let Some(editor) = &mut app.task_editor else {
                return;
            };

            ui.add(
                egui::TextEdit::singleline(&mut editor.title)
                    .hint_text(s.task_title_hint)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            ui.add(
                egui::TextEdit::multiline(&mut editor.description)
                    .hint_text(s.task_desc_hint)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY),
            );
            ui.add_space(6.0);
            ui.label(
                RichText::new(s.task_due_label)
                    .size(12.0)
                    .color(palette.text_muted),
            );
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut editor.due_date)
                        .hint_text(s.task_due_hint)
                        .desired_width(180.0),
                );
                if ui.small_button(s.task_clear).clicked() {
                    editor.due_date.clear();
                }
            });
            if editor.due_date.trim().is_empty() {
                ui.label(
                    RichText::new(s.task_due_none)
                        .size(11.0)
                        .color(palette.text_muted),
                );
            }

            ui.add_space(8.0);
            ui.label(
                RichText::new(s.task_priority_label)
                    .size(12.0)
                    .color(palette.text_muted),
            );
            ui.horizontal_wrapped(|ui| {
                for (prio, label) in [
                    (TaskPriority::Low, s.priority_low),
                    (TaskPriority::Medium, s.priority_medium),
                    (TaskPriority::High, s.priority_high),
                    (TaskPriority::Urgent, s.priority_urgent),
                ] {
                    let active = editor.priority == prio;
                    let btn = egui::Button::new(RichText::new(label).size(12.0).color(if active {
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
                        editor.priority = prio;
                    }
                }
            });

            ui.add_space(8.0);
            ui.label(
                RichText::new(s.task_recurrence_label)
                    .size(12.0)
                    .color(palette.text_muted),
            );
            ui.horizontal_wrapped(|ui| {
                for rule in [
                    RecurrenceRule::None,
                    RecurrenceRule::Daily,
                    RecurrenceRule::Weekdays,
                    RecurrenceRule::Weekly,
                    RecurrenceRule::Monthly,
                ] {
                    let active = editor.recurrence == rule;
                    let btn = egui::Button::new(
                        RichText::new(recurrence_label(rule, s))
                            .size(12.0)
                            .color(if active {
                                palette.on_primary
                            } else {
                                palette.text
                            }),
                    )
                    .fill(if active {
                        palette.primary
                    } else {
                        palette.surface_high
                    });
                    if ui.add(btn).clicked() {
                        editor.recurrence = rule;
                    }
                }
            });

            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button(s.action_cancel).clicked() {
                    cancel_clicked = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let save_btn =
                        egui::Button::new(RichText::new(s.action_save).color(palette.on_primary))
                            .fill(palette.primary);
                    if ui.add(save_btn).clicked() {
                        save_clicked = true;
                    }
                });
            });
        });

    if cancel_clicked {
        app.task_editor = None;
    } else if save_clicked && let Some(editor) = app.task_editor.take() {
        let due = if editor.due_date.trim().is_empty() {
            None
        } else {
            Some(editor.due_date.trim().to_string())
        };
        let _ = app.core.upsert_task(
            editor.id,
            editor.title.trim().to_string(),
            editor.description,
            editor.priority,
            due,
            None,
            editor.recurrence,
        );
        app.refresh_all();
    }
}

fn recurrence_label(rule: RecurrenceRule, s: &crate::i18n::Strings) -> &'static str {
    match rule {
        RecurrenceRule::None => s.recurrence_none,
        RecurrenceRule::Daily => s.recurrence_daily,
        RecurrenceRule::Weekdays => s.recurrence_weekdays,
        RecurrenceRule::Weekly => s.recurrence_weekly,
        RecurrenceRule::Monthly => s.recurrence_monthly,
    }
}
