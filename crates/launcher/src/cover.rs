//! Asynchronous cover-art loader.
//!
//! Images are fetched from Discord's CDN on a background thread and cached
//! in memory keyed by game ID.  On cache hit the texture handle is returned
//! immediately; on miss a placeholder is shown while the fetch is in flight.

use eframe::egui;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub enum CoverState {
    Loading,
    Ready(egui::TextureHandle),
    Failed,
}

type CoverMap = Arc<Mutex<HashMap<String, CoverState>>>;

#[derive(Clone)]
pub struct CoverCache {
    map: CoverMap,
}

impl CoverCache {
    pub fn new() -> Self {
        Self {
            map: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Returns the current state for a game's cover.
    /// Kicks off a background fetch on first call.
    pub fn get_or_fetch(
        &self,
        ctx: &egui::Context,
        game_id: &str,
        url: &str,
    ) -> CoverState {
        let mut map = self.map.lock().unwrap();

        if let Some(state) = map.get(game_id) {
            return state.clone();
        }

        // Mark as loading and kick off background fetch.
        map.insert(game_id.to_owned(), CoverState::Loading);
        drop(map);

        let map_clone = Arc::clone(&self.map);
        let ctx_clone = ctx.clone();
        let game_id_owned = game_id.to_owned();
        let url_owned = url.to_owned();

        std::thread::spawn(move || {
            match fetch_image_bytes(&url_owned) {
                Ok(bytes) => {
                    match load_texture(&ctx_clone, &game_id_owned, &bytes) {
                        Ok(handle) => {
                            map_clone
                                .lock()
                                .unwrap()
                                .insert(game_id_owned, CoverState::Ready(handle));
                        }
                        Err(e) => {
                            log::warn!("Failed to decode cover for {game_id_owned}: {e}");
                            map_clone
                                .lock()
                                .unwrap()
                                .insert(game_id_owned, CoverState::Failed);
                        }
                    }
                }
                Err(e) => {
                    log::warn!("Failed to fetch cover for {game_id_owned}: {e}");
                    map_clone
                        .lock()
                        .unwrap()
                        .insert(game_id_owned, CoverState::Failed);
                }
            }
            ctx_clone.request_repaint();
        });

        CoverState::Loading
    }

    /// Pre-warm covers for the first N visible games.
    #[allow(dead_code)]
    pub fn prefetch(&self, ctx: &egui::Context, games: &[(&str, &str)]) {
        for (id, url) in games {
            self.get_or_fetch(ctx, id, url);
        }
    }
}

fn fetch_image_bytes(url: &str) -> Result<Vec<u8>, String> {
    let resp = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(8))
        .user_agent("fgm-launcher/0.1")
        .build()
        .map_err(|e| e.to_string())?
        .get(url)
        .send()
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }

    resp.bytes()
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

fn load_texture(
    ctx: &egui::Context,
    id: &str,
    bytes: &[u8],
) -> Result<egui::TextureHandle, String> {
    let img = image::load_from_memory(bytes)
        .map_err(|e| format!("image decode: {e}"))?
        .into_rgba8();

    let (w, h) = img.dimensions();
    let pixels: Vec<egui::Color32> = img
        .pixels()
        .map(|p| egui::Color32::from_rgba_unmultiplied(p[0], p[1], p[2], p[3]))
        .collect();

    let color_image = egui::ColorImage {
        size: [w as usize, h as usize],
        pixels,
    };

    Ok(ctx.load_texture(
        format!("cover_{id}"),
        color_image,
        egui::TextureOptions::LINEAR,
    ))
}
