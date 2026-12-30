//! Fetches Discord's public detectable-games list and caches it on disk.
//!
//! Cache lives at:
//!   %APPDATA%\fgm-launcher\games_cache.json
//!
//! It is refreshed automatically when older than CACHE_MAX_AGE.

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ENDPOINT: &str = "https://discord.com/api/v9/applications/detectable";
const CACHE_MAX_AGE: Duration = Duration::from_secs(60 * 60 * 6); // 6 hours
const FETCH_TIMEOUT: Duration = Duration::from_secs(20);

// ── Data model ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub executables: Vec<Executable>,
    /// Discord CDN icon hash — used to build cover art URL.
    pub icon: Option<String>,
    /// Genres / tags — present in some entries.
    #[serde(default)]
    pub genres: Vec<String>,
    /// Short description when available.
    pub description: Option<String>,
    /// Publisher / developer slug.
    pub distributor_applications: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Executable {
    pub name: String,
    #[serde(rename = "is_launcher", default)]
    pub is_launcher: bool,
    #[serde(default)]
    pub os: String,
    #[serde(default)]
    pub arguments: String,
}

impl Game {
    /// Best Windows executable for Discord detection (not a launcher, .exe).
    pub fn primary_exe(&self) -> Option<&str> {
        // Prefer a non-launcher win32 exe.
        self.executables
            .iter()
            .find(|e| {
                (e.os.is_empty() || e.os.eq_ignore_ascii_case("win32"))
                    && !e.is_launcher
                    && e.name.to_lowercase().ends_with(".exe")
            })
            .map(|e| e.name.as_str())
            // Any exe as fallback.
            .or_else(|| {
                self.executables
                    .iter()
                    .find(|e| e.name.to_lowercase().ends_with(".exe"))
                    .map(|e| e.name.as_str())
            })
    }

    /// All non-launcher Windows exe names.
    #[allow(dead_code)]
    pub fn all_exes(&self) -> Vec<&str> {
        self.executables
            .iter()
            .filter(|e| {
                (e.os.is_empty() || e.os.eq_ignore_ascii_case("win32"))
                    && e.name.to_lowercase().ends_with(".exe")
            })
            .map(|e| e.name.as_str())
            .collect()
    }

    /// Discord CDN cover art URL (512 px).
    pub fn cover_url(&self) -> Option<String> {
        self.icon.as_ref().map(|hash| {
            format!(
                "https://cdn.discordapp.com/app-icons/{}/{}.png?size=128",
                self.id, hash
            )
        })
    }

    /// Searchable string — combines name + exe names for better fuzzy hits.
    pub fn search_corpus(&self) -> String {
        let exes: Vec<&str> = self.executables.iter().map(|e| e.name.as_str()).collect();
        format!("{} {}", self.name, exes.join(" "))
    }
}

// ── Cache ─────────────────────────────────────────────────────────────────────

#[derive(Serialize, Deserialize)]
struct CacheFile {
    fetched_at: u64, // Unix timestamp
    games: Vec<Game>,
}

fn cache_path() -> Option<PathBuf> {
    ProjectDirs::from("com", "fgm", "fgm-launcher").map(|dirs| {
        dirs.cache_dir().join("games_cache.json")
    })
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn load_cache() -> Option<Vec<Game>> {
    let path = cache_path()?;
    let raw = std::fs::read_to_string(&path).ok()?;
    let cache: CacheFile = serde_json::from_str(&raw).ok()?;

    let age = now_secs().saturating_sub(cache.fetched_at);
    if age > CACHE_MAX_AGE.as_secs() {
        log::info!("Cache is {age}s old — will refresh");
        return None;
    }

    log::info!(
        "Loaded {} games from cache ({}s old)",
        cache.games.len(),
        age
    );
    Some(cache.games)
}

fn save_cache(games: &[Game]) {
    let Some(path) = cache_path() else { return };

    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let cache = CacheFile {
        fetched_at: now_secs(),
        games: games.to_vec(),
    };

    match serde_json::to_string(&cache) {
        Ok(json) => {
            let _ = std::fs::write(&path, json);
            log::info!("Saved {} games to cache at {}", games.len(), path.display());
        }
        Err(e) => log::warn!("Failed to serialize cache: {e}"),
    }
}

// ── Fetch ─────────────────────────────────────────────────────────────────────

/// Blocking fetch with retry (up to 3 attempts, 2 s back-off).
/// Returns cache if network fails and cache exists (even if stale).
pub fn fetch_games() -> Result<Vec<Game>, String> {
    // Try cache first.
    if let Some(cached) = load_cache() {
        return Ok(cached);
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(FETCH_TIMEOUT)
        .user_agent("fgm-launcher/0.1")
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    let mut last_err = String::new();

    for attempt in 1..=3u8 {
        log::info!("Fetching game list (attempt {attempt}/3)…");
        match client.get(ENDPOINT).send() {
            Ok(resp) if resp.status().is_success() => {
                let games: Vec<Game> = resp
                    .json()
                    .map_err(|e| format!("Parse error: {e}"))?;

                let games: Vec<Game> = games
                    .into_iter()
                    .filter(|g| !g.executables.is_empty())
                    .collect();

                log::info!("Fetched {} detectable games", games.len());
                save_cache(&games);
                return Ok(games);
            }
            Ok(resp) => {
                last_err = format!("HTTP {}", resp.status());
                log::warn!("Attempt {attempt} failed: {last_err}");
            }
            Err(e) => {
                last_err = format!("Network error: {e}");
                log::warn!("Attempt {attempt} failed: {last_err}");
            }
        }

        if attempt < 3 {
            std::thread::sleep(Duration::from_secs(2));
        }
    }

    // Network failed — try stale cache as last resort.
    if let Some(path) = cache_path() {
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(cache) = serde_json::from_str::<CacheFile>(&raw) {
                log::warn!("Using stale cache as fallback");
                return Ok(cache.games);
            }
        }
    }

    Err(last_err)
}

/// Force-refresh, ignoring cache age.
pub fn force_refresh() -> Result<Vec<Game>, String> {
    if let Some(path) = cache_path() {
        let _ = std::fs::remove_file(path);
    }
    fetch_games()
}
