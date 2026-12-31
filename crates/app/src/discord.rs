//! Fetches and caches Discord's detectable-games list.

use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const ENDPOINT: &str = "https://discord.com/api/v9/applications/detectable";
const CACHE_MAX_AGE: Duration = Duration::from_secs(60 * 60 * 6);
const FETCH_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub executables: Vec<Executable>,
    pub icon: Option<String>,
    #[serde(default)]
    pub genres: Vec<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Executable {
    pub name: String,
    #[serde(rename = "is_launcher", default)]
    pub is_launcher: bool,
    #[serde(default)]
    pub os: String,
}

impl Game {
    pub fn primary_exe(&self) -> Option<&str> {
        self.executables
            .iter()
            .find(|e| {
                (e.os.is_empty() || e.os.eq_ignore_ascii_case("win32"))
                    && !e.is_launcher
                    && e.name.to_lowercase().ends_with(".exe")
            })
            .map(|e| e.name.as_str())
            .or_else(|| {
                self.executables
                    .iter()
                    .find(|e| e.name.to_lowercase().ends_with(".exe"))
                    .map(|e| e.name.as_str())
            })
    }

    pub fn cover_url(&self) -> Option<String> {
        self.icon.as_ref().map(|hash| {
            format!(
                "https://cdn.discordapp.com/app-icons/{}/{}.png?size=128",
                self.id, hash
            )
        })
    }

    pub fn search_corpus(&self) -> String {
        let exes: Vec<&str> = self.executables.iter().map(|e| e.name.as_str()).collect();
        format!("{} {}", self.name, exes.join(" "))
    }
}

#[derive(Serialize, Deserialize)]
struct CacheFile {
    fetched_at: u64,
    games: Vec<Game>,
}

fn cache_path() -> Option<PathBuf> {
    ProjectDirs::from("com", "fgm", "fgm-launcher")
        .map(|d| d.cache_dir().join("games_cache.json"))
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}

fn load_cache() -> Option<Vec<Game>> {
    let path = cache_path()?;
    let raw = std::fs::read_to_string(&path).ok()?;
    let cache: CacheFile = serde_json::from_str(&raw).ok()?;
    if now_secs().saturating_sub(cache.fetched_at) > CACHE_MAX_AGE.as_secs() {
        return None;
    }
    Some(cache.games)
}

fn save_cache(games: &[Game]) {
    let Some(path) = cache_path() else { return };
    if let Some(p) = path.parent() { let _ = std::fs::create_dir_all(p); }
    if let Ok(json) = serde_json::to_string(&CacheFile { fetched_at: now_secs(), games: games.to_vec() }) {
        let _ = std::fs::write(path, json);
    }
}

pub fn fetch_games() -> Result<Vec<Game>, String> {
    if let Some(cached) = load_cache() { return Ok(cached); }

    let client = reqwest::blocking::Client::builder()
        .timeout(FETCH_TIMEOUT)
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
        .gzip(true)
        .build()
        .map_err(|e| e.to_string())?;

    let mut last_err = String::new();
    for attempt in 1..=3u8 {
        match client.get(ENDPOINT)
            .header("Accept", "application/json")
            .header("Accept-Encoding", "gzip, deflate")
            .send()
        {
            Ok(resp) if resp.status().is_success() => {
                // Read as text first, then parse — avoids gzip decode issues
                let text = resp.text().map_err(|e| format!("read error: {e}"))?;
                let games: Vec<Game> = serde_json::from_str(&text)
                    .map_err(|e| format!("parse error: {e} (first 200 chars: {})", &text[..text.len().min(200)]))?;
                let games: Vec<Game> = games.into_iter().filter(|g| !g.executables.is_empty()).collect();
                save_cache(&games);
                return Ok(games);
            }
            Ok(resp) => last_err = format!("HTTP {}", resp.status()),
            Err(e)   => last_err = e.to_string(),
        }
        if attempt < 3 { std::thread::sleep(Duration::from_secs(2)); }
    }

    // Stale cache fallback
    if let Some(p) = cache_path() {
        if let Ok(raw) = std::fs::read_to_string(p) {
            if let Ok(c) = serde_json::from_str::<CacheFile>(&raw) {
                return Ok(c.games);
            }
        }
    }
    Err(last_err)
}

pub fn force_refresh() -> Result<Vec<Game>, String> {
    if let Some(p) = cache_path() { let _ = std::fs::remove_file(p); }
    fetch_games()
}
