//! Fetches and caches Discord's public detectable-games list.

use serde::Deserialize;

const ENDPOINT: &str = "https://discord.com/api/v9/applications/detectable";

/// One entry from Discord's detectable-games list.
#[derive(Debug, Clone, Deserialize)]
pub struct Game {
    pub id: String,
    pub name: String,
    /// Executables Discord uses to detect this game.
    #[serde(default)]
    pub executables: Vec<Executable>,
    /// Cover image hash (optional, used for art later).
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Executable {
    pub name: String,
    #[serde(rename = "is_launcher")]
    pub is_launcher: bool,
    #[serde(default)]
    pub os: String,
}

impl Game {
    /// Returns the first Windows executable name, without the `.exe` suffix,
    /// to use as both the window class and title for detection.
    pub fn primary_exe(&self) -> Option<&str> {
        self.executables
            .iter()
            .find(|e| {
                (e.os.is_empty() || e.os.eq_ignore_ascii_case("win32"))
                    && !e.is_launcher
                    && e.name.to_lowercase().ends_with(".exe")
            })
            .map(|e| e.name.as_str())
            // fall back to any exe
            .or_else(|| {
                self.executables
                    .iter()
                    .find(|e| e.name.to_lowercase().ends_with(".exe"))
                    .map(|e| e.name.as_str())
            })
    }
}

/// Blocking fetch — call from a background thread.
pub fn fetch_games() -> Result<Vec<Game>, String> {
    let resp = reqwest::blocking::get(ENDPOINT)
        .map_err(|e| format!("Network error: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }

    let games: Vec<Game> = resp
        .json()
        .map_err(|e| format!("Parse error: {e}"))?;

    // Keep only games that have at least one detectable executable.
    let filtered: Vec<Game> = games
        .into_iter()
        .filter(|g| !g.executables.is_empty())
        .collect();

    Ok(filtered)
}
