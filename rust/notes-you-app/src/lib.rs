pub mod app;
pub mod i18n;
pub mod prefs;
pub mod theme;
pub mod ui_components;
pub mod ui_journal;
pub mod ui_notes;
pub mod ui_settings;
pub mod ui_tasks;
pub mod ui_today;

use app::NotesYouApp;
use std::path::PathBuf;

pub fn create_app(data_dir: PathBuf, cc: &eframe::CreationContext<'_>) -> NotesYouApp {
    NotesYouApp::new(data_dir, &cc.egui_ctx)
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default()
            .with_max_level(log::LevelFilter::Info)
            .with_tag("NotesYou"),
    );

    let data_dir = android_app
        .internal_data_path()
        .unwrap_or_else(|| PathBuf::from("/data/data/com.notesyou.app/files"));

    let _ = std::fs::create_dir_all(&data_dir);

    let mut options = eframe::NativeOptions::default();
    options.android_app = Some(android_app);

    let result = eframe::run_native(
        "Notes You",
        options,
        Box::new(move |cc| Ok(Box::new(create_app(data_dir.clone(), cc)))),
    );

    if let Err(err) = result {
        log::error!("eframe exited with error: {err}");
    }
}

#[cfg(not(target_os = "android"))]
pub fn run_desktop() -> eframe::Result<()> {
    let data_dir = std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("notes-you");

    let _ = std::fs::create_dir_all(&data_dir);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Notes You")
            .with_inner_size([420.0, 860.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Notes You",
        options,
        Box::new(move |cc| Ok(Box::new(create_app(data_dir.clone(), cc)))),
    )
}
