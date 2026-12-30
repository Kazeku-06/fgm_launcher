//! Persistent user settings stored in:
//!   %APPDATA%\fgm-launcher\settings.json

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// Start fgm-launcher when Windows starts.
    pub launch_on_startup: bool,
    /// Minimize to system tray instead of closing.
    pub minimize_to_tray: bool,
    /// Show elapsed time on the active game card.
    pub show_elapsed: bool,
    /// Show the exe name hint under game titles.
    pub show_exe_hint: bool,
    /// Last played game name (restored on next launch).
    pub last_game: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_on_startup: false,
            minimize_to_tray: true,
            show_elapsed: true,
            show_exe_hint: true,
            last_game: None,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        match settings_path().and_then(|p| std::fs::read_to_string(p).ok()) {
            Some(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            None => Self::default(),
        }
    }

    pub fn save(&self) {
        let Some(path) = settings_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }

    /// Register or remove fgm-launcher.exe from Windows startup via registry.
    pub fn apply_startup(&self) {
        #[cfg(windows)]
        {
            use winreg::enums::*;
            use winreg::RegKey;

            let hkcu = RegKey::predef(HKEY_CURRENT_USER);
            let run_path = r"Software\Microsoft\Windows\CurrentVersion\Run";

            match hkcu.open_subkey_with_flags(run_path, KEY_SET_VALUE) {
                Ok(key) => {
                    if self.launch_on_startup {
                        if let Ok(exe) = std::env::current_exe() {
                            let val = format!("\"{}\"", exe.display());
                            let _ = key.set_value("FGMLauncher", &val);
                            log::info!("Registered startup entry: {val}");
                        }
                    } else {
                        let _ = key.delete_value("FGMLauncher");
                        log::info!("Removed startup entry");
                    }
                }
                Err(e) => log::warn!("Could not access registry: {e}"),
            }
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    ProjectDirs::from("com", "fgm", "fgm-launcher")
        .map(|d| d.config_dir().join("settings.json"))
}
