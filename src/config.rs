use crate::core;
use crate::hotkey_utils::HotkeyCapture;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub mouse_unlock: HotkeyCapture,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            mouse_unlock: HotkeyCapture::new(core::DEFAULT_MODIFIERS, core::DEFAULT_VK_CODE),
        }
    }
}

fn get_config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|mut path| {
        path.push("i-wanna-lock-keyboard");
        path.push("config.json");
        path
    })
}

pub fn load_config() -> HotkeyConfig {
    if let Some(config_path) = get_config_path()
        && let Ok(content) = fs::read_to_string(&config_path)
        && let Ok(config) = serde_json::from_str::<HotkeyConfig>(&content)
    {
        return config;
    }
    HotkeyConfig::default()
}

pub fn save_config(config: &HotkeyConfig) -> Result<(), String> {
    if let Some(config_path) = get_config_path() {
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Cannot create config directory: {}", e))?;
        }

        let json = serde_json::to_string_pretty(config)
            .map_err(|e| format!("Serialization failed: {}", e))?;

        fs::write(&config_path, json).map_err(|e| format!("Failed to save config file: {}", e))?;

        Ok(())
    } else {
        Err("Cannot determine config file path".to_string())
    }
}
