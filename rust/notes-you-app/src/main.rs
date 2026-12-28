#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    notes_you_app::run_desktop()
}

#[cfg(target_os = "android")]
fn main() {}
