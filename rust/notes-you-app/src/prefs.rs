use crate::i18n::Language;
use crate::theme::ThemeMode;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserPrefs {
    pub theme_mode: ThemeMode,
    pub amoled_black: bool,
    pub language: Language,
}

impl Default for UserPrefs {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::System,
            amoled_black: false,
            language: Language::En,
        }
    }
}

impl UserPrefs {
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(path, json);
        }
    }
}
