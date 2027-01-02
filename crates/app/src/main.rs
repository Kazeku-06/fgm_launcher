#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod discord;
mod embed;
mod faker;

use faker::FakeGame;
use fuzzy_matcher::{skim::SkimMatcherV2, FuzzyMatcher};
use serde::Serialize;
use std::sync::Mutex;
use tauri::{Manager, State};

// ── App state ─────────────────────────────────────────────────────────────────

struct AppState {
    games: Vec<discord::Game>,
    active: Option<FakeGame>,
}

type SharedState = Mutex<AppState>;

// ── Tauri commands ────────────────────────────────────────────────────────────

#[derive(Serialize)]
struct GameDto {
    id:        String,
    name:      String,
    exe:       Option<String>,
    cover_url: Option<String>,
}

impl From<&discord::Game> for GameDto {
    fn from(g: &discord::Game) -> Self {
        let exe = g.primary_exe().map(|s| {
            // Show only filename, not full subpath
            s.rsplit('/').next()
             .or_else(|| s.rsplit('\\').next())
             .unwrap_or(s)
             .to_owned()
        });
        Self {
            id:        g.id.clone(),
            name:      g.name.clone(),
            exe,
            cover_url: g.cover_url(),
        }
    }
}

#[tauri::command]
async fn load_games(state: State<'_, SharedState>) -> Result<Vec<GameDto>, String> {
    let games = tauri::async_runtime::spawn_blocking(discord::fetch_games)
        .await
        .map_err(|e| e.to_string())??;
    let dtos: Vec<GameDto> = games.iter().map(GameDto::from).collect();
    state.lock().unwrap().games = games;
    Ok(dtos)
}

#[tauri::command]
async fn refresh_games(state: State<'_, SharedState>) -> Result<Vec<GameDto>, String> {
    let games = tauri::async_runtime::spawn_blocking(discord::force_refresh)
        .await
        .map_err(|e| e.to_string())??;
    let dtos: Vec<GameDto> = games.iter().map(GameDto::from).collect();
    state.lock().unwrap().games = games;
    Ok(dtos)
}

#[tauri::command]
async fn search_games(
    query: String,
    state: State<'_, SharedState>,
) -> Result<Vec<GameDto>, String> {
    let st = state.lock().unwrap();
    if query.trim().is_empty() {
        return Ok(st.games.iter().map(GameDto::from).collect());
    }

    let matcher = SkimMatcherV2::default();
    let mut scored: Vec<(i64, &discord::Game)> = st.games
        .iter()
        .filter_map(|g| matcher.fuzzy_match(&g.search_corpus(), query.trim()).map(|s| (s, g)))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0));

    Ok(scored.into_iter().map(|(_, g)| GameDto::from(g)).collect())
}

#[derive(Serialize)]
struct ActiveGame {
    name:      String,
    elapsed:   String,
    cover_url: Option<String>,
}

#[tauri::command]
async fn play_game(
    game_id: String,
    state: State<'_, SharedState>,
) -> Result<ActiveGame, String> {
    let mut st = state.lock().unwrap();

    // Stop any running game
    if let Some(prev) = st.active.take() {
        prev.stop();
    }

    let game = st.games.iter().find(|g| g.id == game_id)
        .ok_or("Game not found")?;

    let exe = game.primary_exe()
        .ok_or("No executable found for this game")?
        .to_owned();

    let game_name  = game.name.clone();
    let game_id_str = game.id.clone();
    let cover_url   = game.cover_url();

    let fg = FakeGame::start(&game_name, &game_id_str, &exe)?;
    let result = ActiveGame { name: game_name, elapsed: "00m 00s".into(), cover_url };
    st.active = Some(fg);
    Ok(result)
}

#[tauri::command]
async fn stop_game(state: State<'_, SharedState>) -> Result<(), String> {
    let mut st = state.lock().unwrap();
    if let Some(fg) = st.active.take() {
        fg.stop();
    }
    Ok(())
}

#[tauri::command]
async fn get_active(state: State<'_, SharedState>) -> Result<Option<ActiveGame>, String> {
    let mut st = state.lock().unwrap();

    // Watchdog
    if let Some(fg) = &mut st.active {
        if !fg.is_alive() {
            st.active = None;
            return Ok(None);
        }
        let elapsed = fg.elapsed_str();
        let name    = fg.game_name.clone();
        let cover = st.games.iter().find(|g| g.name == name).and_then(|g| g.cover_url());
        return Ok(Some(ActiveGame { name, elapsed, cover_url: cover }));
    }
    Ok(None)
}

// ── Window controls ───────────────────────────────────────────────────────────

#[tauri::command]
async fn window_minimize(app: tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.minimize();
    }
}

#[tauri::command]
async fn window_close(app: tauri::AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.close();
    }
}

// ── Entry point ───────────────────────────────────────────────────────────────

fn main() {
    env_logger::init();

    tauri::Builder::default()
        .manage(Mutex::new(AppState { games: Vec::new(), active: None }))
        .invoke_handler(tauri::generate_handler![
            load_games,
            refresh_games,
            search_games,
            play_game,
            stop_game,
            get_active,
            window_minimize,
            window_close,
        ])
        .setup(|app| {
            let win = app.get_webview_window("main").unwrap();
            win.set_title("FGM Launcher")?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
