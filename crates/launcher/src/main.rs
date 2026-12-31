//! fgm-launcher — Discord fake game presence launcher.
//!
//! Architecture:
//!   main.rs          — App state, eframe glue, top-level render loop
//!   discord.rs       — Fetch + cache Discord detectable-games list
//!   faker.rs         — Spawn / kill fake_process child
//!   cover.rs         — Async cover art loader
//!   settings.rs      — Persistent user settings + startup registry
//!   tray.rs          — System tray icon
//!   ui/theme.rs      — Colour palette + egui visuals
//!   ui/widgets.rs    — Reusable widget helpers
//!   ui/game_list.rs  — Virtualised scrollable game list
//!   ui/settings_panel.rs — Settings drawer

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod cover;
mod discord;
mod embed;
mod faker;
mod rpc;
mod settings;
mod tray;
mod ui;

use cover::CoverCache;
use discord::Game;
use faker::FakeGame;
use fuzzy_matcher::{skim::SkimMatcherV2, FuzzyMatcher};
use settings::Settings;
use tray::{TrayEvent, TrayHandle};
use ui::theme;

use eframe::egui::{self, FontId, RichText};
use std::sync::{Arc, Mutex};
use std::thread;

// ── Load state ────────────────────────────────────────────────────────────────

#[derive(Default)]
enum LoadState {
    #[default]
    Idle,
    Loading,
    Done(Vec<Game>),
    Error(String),
}

// ── App ───────────────────────────────────────────────────────────────────────

struct App {
    // Data
    load_state: Arc<Mutex<LoadState>>,
    games: Vec<Game>,
    filtered: Vec<usize>,

    // Search
    search: String,

    // Active fake game
    active: Option<FakeGame>,

    // UI state
    status_msg: Option<(String, bool)>, // (text, is_error)
    show_settings: bool,
    settings: Settings,

    // Cover art
    covers: CoverCache,

    // Tray
    tray: Option<TrayHandle>,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);

        let settings = Settings::load();

        let tray = TrayHandle::new()
            .map_err(|e| log::warn!("Tray unavailable: {e}"))
            .ok();

        let mut app = Self {
            load_state: Arc::new(Mutex::new(LoadState::Idle)),
            games: Vec::new(),
            filtered: Vec::new(),
            search: String::new(),
            active: None,
            status_msg: None,
            show_settings: false,
            settings,
            covers: CoverCache::new(),
            tray,
        };

        app.start_load();
        app
    }

    // ── Background game-list load ─────────────────────────────────────────────

    fn start_load(&mut self) {
        let state = Arc::clone(&self.load_state);
        *state.lock().unwrap() = LoadState::Loading;
        thread::spawn(move || {
            let result = discord::fetch_games();
            *state.lock().unwrap() = match result {
                Ok(g) => LoadState::Done(g),
                Err(e) => LoadState::Error(e),
            };
        });
    }

    fn force_refresh(&mut self) {
        let state = Arc::clone(&self.load_state);
        *state.lock().unwrap() = LoadState::Loading;
        thread::spawn(move || {
            let result = discord::force_refresh();
            *state.lock().unwrap() = match result {
                Ok(g) => LoadState::Done(g),
                Err(e) => LoadState::Error(e),
            };
        });
        self.set_status("Refreshing game list…", false);
    }

    fn poll_load(&mut self) -> bool {
        // Extract state while holding the lock, then drop the lock before
        // calling any &mut self methods (which would cause a borrow conflict).
        let outcome = {
            let mut state = self.load_state.lock().unwrap();
            let still_loading = matches!(*state, LoadState::Loading);
            if matches!(*state, LoadState::Done(_) | LoadState::Error(_)) {
                let taken = std::mem::replace(&mut *state, LoadState::Idle);
                (still_loading, Some(taken))
            } else {
                (still_loading, None)
            }
        }; // lock dropped here

        let (still_loading, taken) = outcome;
        if let Some(taken) = taken {
            match taken {
                LoadState::Done(games) => {
                    self.games = games;
                    self.rebuild_filter();
                    let count = self.games.len();
                    self.set_status(&format!("Loaded {count} games"), false);
                }
                LoadState::Error(e) => {
                    self.set_status(&format!("Load failed: {e}"), true);
                }
                _ => {}
            }
        }

        still_loading
    }

    // ── Filter ────────────────────────────────────────────────────────────────

    fn rebuild_filter(&mut self) {
        if self.search.trim().is_empty() {
            self.filtered = (0..self.games.len()).collect();
            return;
        }

        let matcher = SkimMatcherV2::default();
        let q = self.search.trim();

        let mut scored: Vec<(i64, usize)> = self
            .games
            .iter()
            .enumerate()
            .filter_map(|(i, g)| {
                matcher
                    .fuzzy_match(&g.search_corpus(), q)
                    .map(|s| (s, i))
            })
            .collect();

        scored.sort_by(|a, b| b.0.cmp(&a.0));
        self.filtered = scored.into_iter().map(|(_, i)| i).collect();
    }

    // ── Game actions ──────────────────────────────────────────────────────────

    fn launch(&mut self, idx: usize) {
        if let Some(prev) = self.active.take() {
            prev.stop();
        }

        let (game_name, game_id, exe) = {
            let game = &self.games[idx];
            let exe = game.primary_exe()
                .unwrap_or("game.exe")
                .to_owned();
            (game.name.clone(), game.id.clone(), exe)
        };

        match FakeGame::start(&game_name, &game_id, &exe) {
            Ok(fg) => {
                self.set_status(&format!("▶  Now playing: {game_name}"), false);
                self.settings.last_game = Some(game_name);
                self.settings.save();
                if let Some(tray) = &self.tray {
                    tray.set_game_active(true);
                }
                self.active = Some(fg);
            }
            Err(e) => self.set_status(&e, true),
        }
    }

    fn stop_game(&mut self) {
        if let Some(fg) = self.active.take() {
            let name = fg.game_name.clone();
            fg.stop();
            self.set_status(&format!("⏹  Stopped: {name}"), false);
            if let Some(tray) = &self.tray {
                tray.set_game_active(false);
            }
        }
    }

    // ── Status ────────────────────────────────────────────────────────────────

    fn set_status(&mut self, msg: &str, is_error: bool) {
        self.status_msg = Some((msg.to_owned(), is_error));
    }
}

// ── eframe::App impl ─────────────────────────────────────────────────────────

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Keep theme applied every frame (handles system theme changes).
        theme::apply(ctx);

        // Poll background load.
        if self.poll_load() {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }

        // Poll tray events.
        if let Some(tray) = &self.tray {
            match tray.poll() {
                Some(TrayEvent::Show) => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                Some(TrayEvent::StopGame) => self.stop_game(),
                Some(TrayEvent::Quit) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                None => {}
            }
        }

        // Watchdog — cek apakah fake process masih hidup
        if let Some(fg) = &mut self.active {
            if !fg.is_alive() {
                self.set_status("Fake process exited unexpectedly", true);
                self.active = None;
            }
        }

        // ── Handle close (minimize to tray if setting enabled) ────────────────
        let close_requested = ctx.input(|i| i.viewport().close_requested());
        if close_requested && self.settings.minimize_to_tray && self.tray.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            return;
        }

        // ── Main layout ───────────────────────────────────────────────────────
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(theme::BG))
            .show(ctx, |ui| {
                // Settings panel slides in as a side panel.
                if self.show_settings {
                    render_settings_overlay(ui, &mut self.settings, &mut self.show_settings);
                    return;
                }

                render_main(ui, self, ctx);
            });
    }
}

// ── Main panel ────────────────────────────────────────────────────────────────

fn render_main(ui: &mut egui::Ui, app: &mut App, ctx: &egui::Context) {
    let w = ui.available_width();

    // ── Header ────────────────────────────────────────────────────────────────
    let header_h = 52.0_f32;
    let (hr, _) = ui.allocate_exact_size(egui::Vec2::new(w, header_h), egui::Sense::hover());

    ui.painter().rect_filled(hr, 0.0, theme::SURFACE);
    // Subtle accent glow left side
    ui.painter().rect_filled(
        egui::Rect::from_min_size(hr.min, egui::Vec2::new(w * 0.5, header_h)),
        0.0,
        egui::Color32::from_rgba_unmultiplied(theme::ACCENT.r(), theme::ACCENT.g(), theme::ACCENT.b(), 7),
    );

    let hb = egui::UiBuilder::new()
        .max_rect(egui::Rect::from_min_size(
            hr.min + egui::Vec2::new(14.0, 0.0),
            egui::Vec2::new(w - 28.0, header_h),
        ))
        .layout(egui::Layout::left_to_right(egui::Align::Center));
    let mut h_ui = ui.new_child(hb);

    h_ui.horizontal(|ui| {
        ui.label(
            RichText::new("FGM")
                .font(egui::FontId::monospace(16.0))
                .color(theme::WHITE)
                .strong(),
        );
        let (dr, _) = ui.allocate_exact_size(egui::Vec2::splat(6.0), egui::Sense::hover());
        ui.painter().circle_filled(dr.center(), 3.0, theme::ACCENT);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.add(
                egui::Button::new(
                    RichText::new("⚙").font(FontId::proportional(15.0)).color(theme::TEXT_MUTED),
                )
                .fill(egui::Color32::TRANSPARENT)
                .frame(false),
            ).on_hover_text("Settings").clicked() {
                app.show_settings = true;
            }
            ui.add_space(2.0);
            if ui.add(
                egui::Button::new(
                    RichText::new("↺").font(FontId::proportional(16.0)).color(theme::TEXT_MUTED),
                )
                .fill(egui::Color32::TRANSPARENT)
                .frame(false),
            ).on_hover_text("Refresh").clicked() {
                app.force_refresh();
            }

            if app.active.is_some() {
                ui.add_space(6.0);
                let galley = ui.painter().layout_no_wrap(
                    "● LIVE".into(), FontId::proportional(10.5), theme::SUCCESS,
                );
                let pill = galley.size() + egui::Vec2::new(12.0, 6.0);
                let (pr, _) = ui.allocate_exact_size(pill, egui::Sense::hover());
                ui.painter().rect_filled(pr, theme::cr(10),
                    egui::Color32::from_rgba_unmultiplied(52, 199, 89, 25));
                ui.painter().rect_stroke(pr, theme::cr(10),
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgba_unmultiplied(52, 199, 89, 100)),
                    egui::StrokeKind::Outside);
                ui.painter().galley(pr.min + egui::Vec2::new(6.0, 3.0), galley, theme::SUCCESS);
            }
        });
    });

    ui.painter().hline(
        egui::Rect::from_min_size(hr.min, egui::Vec2::new(w, header_h)).x_range(),
        hr.max.y,
        egui::Stroke::new(1.0_f32, theme::BORDER),
    );

    // ── Active game banner ────────────────────────────────────────────────────
    if let Some(fg) = &app.active {
        let elapsed = if app.settings.show_elapsed { fg.elapsed_str() } else { String::new() };
        let name = fg.game_name.clone();

        egui::Frame::default()
            .fill(egui::Color32::from_rgba_unmultiplied(52, 199, 89, 20))
            .inner_margin(egui::Margin { left: 14, right: 14, top: 10, bottom: 10 })
            .show(ui, |ui| {
                ui.set_min_width(w);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::Vec2::splat(10.0), egui::Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.0, theme::SUCCESS);
                    ui.painter().circle_filled(r.center(), 4.0,
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, 50));
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&name).color(theme::WHITE).strong()
                                .font(FontId::proportional(14.5)),
                        );
                        if !elapsed.is_empty() {
                            ui.label(
                                RichText::new(format!("● Running for {elapsed}"))
                                    .color(theme::SUCCESS)
                                    .font(theme::font_small()),
                            );
                        }
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui::widgets::btn_danger(ui, "■ Stop").clicked() {
                            app.stop_game();
                        }
                    });
                });
            });

        let r = ui.available_rect_before_wrap();
        ui.painter().hline(r.x_range(), r.top(), egui::Stroke::new(1.0_f32, theme::SUCCESS_DIM));
        ui.add_space(1.0);

        if app.settings.show_elapsed {
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }
    }

    // ── Status / loading ──────────────────────────────────────────────────────
    let is_loading = matches!(*app.load_state.lock().unwrap(), LoadState::Loading);
    if is_loading {
        egui::Frame::default()
            .fill(egui::Color32::from_rgba_unmultiplied(
                theme::ACCENT.r(), theme::ACCENT.g(), theme::ACCENT.b(), 10))
            .inner_margin(egui::Margin { left: 16, right: 16, top: 7, bottom: 7 })
            .show(ui, |ui| {
                ui.set_min_width(w);
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.add_space(10.0);
                    ui.label(RichText::new("Loading game library…")
                        .color(theme::TEXT_MUTED).font(theme::font_small()));
                });
            });
        let r = ui.available_rect_before_wrap();
        ui.painter().hline(r.x_range(), r.top(), egui::Stroke::new(1.0_f32, theme::BORDER));
        ui.add_space(1.0);
    } else if let Some((msg, is_err)) = &app.status_msg.clone() {
        let (color, bg) = if *is_err {
            (theme::DANGER, egui::Color32::from_rgba_unmultiplied(255, 69, 58, 10))
        } else {
            (theme::TEXT_DIM, egui::Color32::TRANSPARENT)
        };
        egui::Frame::default()
            .fill(bg)
            .inner_margin(egui::Margin { left: 16, right: 16, top: 5, bottom: 5 })
            .show(ui, |ui| {
                ui.set_min_width(w);
                ui.label(RichText::new(msg).color(color).font(theme::font_small()));
            });
        let r = ui.available_rect_before_wrap();
        ui.painter().hline(r.x_range(), r.top(), egui::Stroke::new(1.0_f32, theme::BORDER));
        ui.add_space(1.0);
    }

    // ── Search bar ────────────────────────────────────────────────────────────
    egui::Frame::default()
        .fill(theme::BG)
        .inner_margin(egui::Margin { left: 10, right: 10, top: 8, bottom: 6 })
        .show(ui, |ui| {
            ui.set_min_width(w);
            egui::Frame::default()
                .fill(theme::SURFACE2)
                .stroke(egui::Stroke::new(1.0_f32, theme::BORDER))
                .corner_radius(theme::cr(8))
                .inner_margin(egui::Margin { left: 12, right: 12, top: 7, bottom: 7 })
                .show(ui, |ui| {
                    ui.set_min_width(w - 20.0);
                    let resp = ui.add(
                        egui::TextEdit::singleline(&mut app.search)
                            .hint_text("🔍  Search 2000+ games…")
                            .desired_width(f32::INFINITY)
                            .font(theme::font_body())
                            .text_color(theme::TEXT)
                            .frame(false),
                    );
                    if resp.changed() { app.rebuild_filter(); }
                });
        });

    // Count
    egui::Frame::default()
        .inner_margin(egui::Margin { left: 14, right: 14, top: 2, bottom: 5 })
        .show(ui, |ui| {
            ui.set_min_width(w);
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} games", app.filtered.len()))
                    .color(theme::TEXT_DIM).font(theme::font_small()));
                if !app.search.is_empty() && app.filtered.len() < app.games.len() {
                    ui.add_space(6.0);
                    ui.label(RichText::new(format!("of {}", app.games.len()))
                        .color(theme::TEXT_DIM).font(theme::font_small()));
                }
            });
        });

    let r = ui.available_rect_before_wrap();
    ui.painter().hline(r.x_range(), r.top(), egui::Stroke::new(1.0_f32, theme::BORDER));
    ui.add_space(1.0);

    // ── Game list ─────────────────────────────────────────────────────────────
    let active_name = app.active.as_ref().map(|fg| fg.game_name.as_str());
    if let Some(idx) = ui::game_list::show(ui, &app.games, &app.filtered, active_name, &app.covers) {
        app.launch(idx);
    }
}


// ── Settings overlay ─────────────────────────────────────────────────────────

fn render_settings_overlay(ui: &mut egui::Ui, settings: &mut Settings, open: &mut bool) {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.add_space(16.0);
        // Back arrow
        if ui
            .add(
                egui::Button::new(
                    RichText::new("← Back").color(theme::TEXT_MUTED),
                )
                .fill(egui::Color32::TRANSPARENT)
                .frame(false),
            )
            .clicked()
        {
            *open = false;
            settings.save();
            settings.apply_startup();
        }
    });
    ui.add_space(10.0);

    ui.horizontal(|ui| {
        ui.add_space(16.0);
        ui.vertical(|ui| {
            ui.set_width(ui.available_width() - 16.0);
            // Cache age info (None for now — could wire up later).
            if ui::settings_panel::show(ui, settings, None) {
                *open = false;
                settings.save();
                settings.apply_startup();
            }
        });
    });
}

// ── Entry point ───────────────────────────────────────────────────────────────

fn main() -> eframe::Result<()> {
    env_logger::Builder::from_env(
        env_logger::Env::default().default_filter_or("info"),
    )
    .init();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("FGM Launcher")
            .with_inner_size([480.0, 680.0])
            .with_min_inner_size([380.0, 480.0])
            .with_resizable(true)
            .with_taskbar(true),
        ..Default::default()
    };

    eframe::run_native(
        "FGM Launcher",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
