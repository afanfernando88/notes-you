use crate::app::NotesYouApp;
use crate::i18n::Language;
use crate::theme::{Palette, ThemeMode};
use egui::RichText;

pub fn show(app: &mut NotesYouApp, ui: &mut egui::Ui, palette: &Palette, now_secs: f64) {
    let s = app.strings();

    // Appearance Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(s.settings_appearance)
                .size(16.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(8.0);

        ui.horizontal_wrapped(|ui| {
            for (mode, label) in [
                (ThemeMode::System, s.settings_theme_system),
                (ThemeMode::Light, s.settings_theme_light),
                (ThemeMode::Dark, s.settings_theme_dark),
            ] {
                let active = app.prefs.theme_mode == mode;
                let btn = egui::Button::new(RichText::new(label).color(if active {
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
                    app.set_theme_mode(mode);
                }
            }
        });

        ui.add_space(8.0);
        let mut amoled = app.prefs.amoled_black;
        if ui.checkbox(&mut amoled, s.settings_amoled).changed() {
            app.set_amoled(amoled);
        }
        ui.label(
            RichText::new(s.settings_amoled_desc)
                .size(12.0)
                .color(palette.text_muted),
        );
    });

    ui.add_space(10.0);

    // Language Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(s.settings_language)
                .size(16.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            for lang in [Language::En, Language::Id] {
                let active = app.prefs.language == lang;
                let btn = egui::Button::new(RichText::new(lang.display_name()).color(if active {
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
                    app.set_language(lang);
                }
            }
        });
    });

    ui.add_space(10.0);

    // Local Backup Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(s.settings_data)
                .size(16.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(8.0);

        ui.horizontal_wrapped(|ui| {
            let export_btn =
                egui::Button::new(RichText::new(s.settings_export_json).color(palette.on_primary))
                    .fill(palette.primary);
            if ui.add(export_btn).clicked() {
                app.export_backup_file(now_secs);
            }
            if ui.button(s.settings_import_json).clicked() {
                app.request_import_backup_file(now_secs);
            }
        });
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!(
                "{}: {}",
                s.settings_storage_path,
                app.data_dir.to_string_lossy()
            ))
            .size(11.0)
            .color(palette.text_muted),
        );
    });

    ui.add_space(10.0);

    // About Card
    palette.card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(s.settings_about)
                .size(16.0)
                .strong()
                .color(palette.text),
        );
        ui.add_space(4.0);
        ui.label(RichText::new(s.settings_about_desc).color(palette.text));
        ui.label(
            RichText::new(s.settings_about_engine)
                .size(12.0)
                .color(palette.primary),
        );
    });
}
