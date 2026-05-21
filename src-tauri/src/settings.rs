use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_target_lang")]
    pub target_lang: String,
    #[serde(default = "default_screenshot_hotkey")]
    pub screenshot_hotkey: String,
    #[serde(default = "default_selection_hotkey")]
    pub selection_hotkey: String,
    #[serde(default = "default_history_limit")]
    pub history_limit: u32,
}

fn default_target_lang() -> String {
    "Chinese".to_string()
}
fn default_screenshot_hotkey() -> String {
    "Ctrl+X".to_string()
}
fn default_selection_hotkey() -> String {
    "Ctrl+H".to_string()
}
fn default_history_limit() -> u32 {
    50
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            target_lang: default_target_lang(),
            screenshot_hotkey: default_screenshot_hotkey(),
            selection_hotkey: default_selection_hotkey(),
            history_limit: default_history_limit(),
        }
    }
}

fn config_path() -> Option<PathBuf> {
    ProjectDirs::from("com", "screenshot-translator", "ScreenshotTranslator").map(|dirs| {
        let config_dir = dirs.config_dir();
        fs::create_dir_all(config_dir).ok();
        config_dir.join("settings.json")
    })
}

pub fn load_settings() -> AppSettings {
    if let Some(path) = config_path() {
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(settings) = serde_json::from_str::<AppSettings>(&content) {
                return settings;
            }
        }
    }
    AppSettings::default()
}

pub fn save_settings(settings: &AppSettings) -> Result<(), String> {
    let path = config_path().ok_or_else(|| "Could not determine config path".to_string())?;
    let content =
        serde_json::to_string_pretty(settings).map_err(|e| format!("Serialization error: {}", e))?;
    fs::write(&path, content).map_err(|e| format!("Write error: {}", e))?;
    Ok(())
}

const KEYRING_SERVICE: &str = "screenshot-translator";
const KEYRING_USERNAME: &str = "deepseek-api-key";

pub fn get_api_key() -> Result<String, String> {
    let keyring = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USERNAME)
        .map_err(|e| format!("Keyring access error: {}", e))?;
    keyring.get_password().map_err(|e| {
        if matches!(e, keyring::Error::NoEntry) {
            "No API key configured.".to_string()
        } else {
            format!("Keyring error: {}", e)
        }
    })
}

pub fn set_api_key(api_key: &str) -> Result<(), String> {
    let keyring = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USERNAME)
        .map_err(|e| format!("Keyring access error: {}", e))?;
    keyring
        .set_password(api_key)
        .map_err(|e| format!("Keyring save error: {}", e))
}
