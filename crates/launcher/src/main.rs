//! fgm-launcher — Discord fake game presence launcher.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod discord;
mod faker;

use discord::Game;
use faker::FakeGame;
use fuzzy_matcher::{skim::SkimMatcherV2, FuzzyMatcher};

use eframe::egui::{self, Color32, FontId, RichText, Stroke, Vec2};
use std::sync::{Arc, Mutex};
use std::thread;

// ── Palette ─────────────────────────────────────────────────────────────────

const BG: Color32 = Color32::from_rgb(18, 18, 24);
const SURFACE: Color32 = Color32::from_rgb(28, 28, 38);
const SURFACE2: Color32 = Color32::from_rgb(38, 38, 52);
const ACCENT: Color32 = Color32::from_rgb(88, 101, 242); // Discord blurple
const ACCENT_HOVER: Color32 = Color32::from_rgb(110, 124, 255);
const TEXT: Color32 = Color32::from_rgb(220, 221, 222);
const TEXT_MUTED: Color32 = Color32::from_rgb(120, 120, 140);
const SUCCESS: Color32 = Color32::from_rgb(59, 165, 93);
const DANGER: Color32 = Color32::from_rgb(237, 66, 69);

// ── App state ────────────────────────────────────────────────────────────────

#[derive(Default)]
enum LoadState {
    #[default]
    Idle,
    Loading,
    Done(Vec<Game>),
    Error(String),
}

struct App {
    load_state: Arc<Mutex<LoadState>>,
    games: Vec<Game>,
    search: String,
    filtered: Vec<usize>, // indices into `games`
    active: Option<FakeGame>,
    status_msg: Option<(String, bool)>, // (message, is_error)
    scroll_to_top: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            load_state: Arc::new(Mutex::new(LoadState::Idle)),
            games: Vec::new(),
            search: String::new(),
            filtered: Vec::new(),
            active: None,
            status_msg: None,
            scroll_to_top: false,
        }
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        let mut app = App::default();
        app.start_load();
        app
    }

    fn start_load(&mut self) {
        let state = Arc::clone(&self.load_state);
        *state.lock().unwrap() = LoadState::Loading;
        thread::spawn(move || {
            let result = discord::fetch_games();
            let mut s = state.lock().unwrap();
            *s = match result {
                Ok(games) => LoadState::Done(games),
                Err(e) => LoadState::Error(e),
            };
        });
    }

    fn rebuild_filter(&mut self) {
        if self.search.is_empty() {
            self.filtered = (0..self.games.len()).collect();
            return;
        }
        let matcher = SkimMatcherV2::default();
        let q = &self.search;
        let mut scored: Vec<(i64, usize)> = self
            .games
            .iter()
            .enumerate()
            .filter_map(|(i, g)| {
                matcher
                    .fuzzy_match(&g.name, q)
                    .map(|score| (score, i))
            })
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        self.filtered = scored.into_iter().map(|(_, i)| i).collect();
    }

    fn launch(&mut self, idx: usize) {
        // Stop any currently running fake game.
        if let Some(prev) = self.active.take() {
            prev.stop();
        }

        let game = &self.games[idx];
        let exe = match game.primary_exe() {
            Some(e) => e.to_owned(),
            None => {
                self.status_msg = Some((
                    format!("No detectable executable for \"{}\"", game.name),
                    true,
                ));
                return;
            }
        };

        match FakeGame::start(&game.name, &exe) {
            Ok(fg) => {
                self.status_msg = Some((
                    format!("▶  Now playing: {}", game.name),
                    false,
                ));
                self.active = Some(fg);
            }
            Err(e) => {
                self.status_msg = Some((e, true));
            }
        }
    }

    fn stop(&mut self) {
        if let Some(fg) = self.active.take() {
            let name = fg.game_name.clone();
            fg.stop();
            self.status_msg = Some((format!("⏹  Stopped: {}", name), false));
        }
    }
}

// ── Font setup ───────────────────────────────────────────────────────────────

fn setup_fonts(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        egui::TextStyle::Body,
        FontId::proportional(14.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Button,
        FontId::proportional(13.5),
    );
    style.text_styles.insert(
        egui::TextStyle::Heading,
        FontId::proportional(20.0),
    );
    style.text_styles.insert(
        egui::TextStyle::Small,
        FontId::proportional(11.5),
    );
    ctx.set_style(style);
}

// ── eframe impl ──────────────────────────────────────────────────────────────

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Poll background load.
        {
            let mut state = self.load_state.lock().unwrap();
            if matches!(*state, LoadState::Done(_) | LoadState::Error(_)) {
                match std::mem::replace(&mut *state, LoadState::Idle) {
                    LoadState::Done(games) => {
                        self.games = games;
                        self.rebuild_filter();
                    }
                    LoadState::Error(e) => {
                        self.status_msg = Some((format!("Failed to load games: {e}"), true));
                    }
                    _ => {}
                }
            }
            let still_loading = matches!(*state, LoadState::Loading);
            drop(state);
            if still_loading {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }

        // Apply dark theme.
        apply_theme(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(BG))
            .show(ctx, |ui| {
                ui.add_space(12.0);

                // ── Header ──────────────────────────────────────────────
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new("FGM Launcher")
                            .font(FontId::proportional(22.0))
                            .color(TEXT)
                            .strong(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(16.0);
                        if self.active.is_some() {
                            ui.label(
                                RichText::new("● LIVE")
                                    .font(FontId::proportional(12.0))
                                    .color(SUCCESS),
                            );
                        }
                    });
                });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(10.0);

                // ── Status bar ──────────────────────────────────────────
                if let Some((msg, is_err)) = &self.status_msg {
                    let color = if *is_err { DANGER } else { SUCCESS };
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        ui.label(RichText::new(msg).color(color).small());
                    });
                    ui.add_space(6.0);
                }

                // ── Active game card ────────────────────────────────────
                if let Some(fg) = &self.active {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        egui::Frame::default()
                            .fill(SURFACE2)
                            .rounding(8.0)
                            .stroke(Stroke::new(1.0, SUCCESS))
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width() - 32.0);
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("🎮  {}", fg.game_name))
                                            .color(TEXT)
                                            .strong(),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if styled_button(ui, "Stop", DANGER).clicked() {
                                                self.stop();
                                            }
                                        },
                                    );
                                });
                            });
                    });
                    ui.add_space(10.0);
                }

                // ── Loading indicator ───────────────────────────────────
                let is_loading = matches!(
                    *self.load_state.lock().unwrap(),
                    LoadState::Loading
                );
                if is_loading {
                    ui.horizontal(|ui| {
                        ui.add_space(16.0);
                        ui.spinner();
                        ui.label(RichText::new("  Fetching game list…").color(TEXT_MUTED));
                    });
                    ui.add_space(8.0);
                }

                // ── Search bar ──────────────────────────────────────────
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    let search_resp = ui.add(
                        egui::TextEdit::singleline(&mut self.search)
                            .hint_text("🔍  Search games…")
                            .desired_width(ui.available_width() - 32.0)
                            .font(FontId::proportional(14.0))
                            .text_color(TEXT),
                    );
                    if search_resp.changed() {
                        self.rebuild_filter();
                        self.scroll_to_top = true;
                    }
                });

                ui.add_space(6.0);

                // Game count
                ui.horizontal(|ui| {
                    ui.add_space(16.0);
                    ui.label(
                        RichText::new(format!("{} games", self.filtered.len()))
                            .color(TEXT_MUTED)
                            .small(),
                    );
                });

                ui.add_space(6.0);

                // ── Game list ───────────────────────────────────────────
                let scroll = egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .id_salt("game_list");

                let scroll = if self.scroll_to_top {
                    self.scroll_to_top = false;
                    scroll.vertical_scroll_offset(0.0)
                } else {
                    scroll
                };

                scroll.show(ui, |ui| {
                    ui.add_space(4.0);
                    let indices: Vec<usize> = self.filtered.clone();
                    for idx in indices {
                        let game = &self.games[idx];
                        let is_active = self
                            .active
                            .as_ref()
                            .map(|fg| fg.game_name == game.name)
                            .unwrap_or(false);

                        let launch_clicked = game_row(ui, game, is_active);
                        if launch_clicked {
                            self.launch(idx);
                        }
                    }
                    ui.add_space(16.0);
                });
            });
    }
}

// ── Game row widget ───────────────────────────────────────────────────────────

/// Returns true if the launch button was clicked.
fn game_row(ui: &mut egui::Ui, game: &Game, is_active: bool) -> bool {
    let mut clicked = false;

    ui.horizontal(|ui| {
        ui.add_space(16.0);

        let border_color = if is_active { SUCCESS } else { SURFACE2 };

        egui::Frame::default()
            .fill(SURFACE)
            .rounding(6.0)
            .stroke(Stroke::new(1.0, border_color))
            .inner_margin(egui::Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width() - 32.0);
                ui.horizontal(|ui| {
                    // Game name + exe hint
                    ui.vertical(|ui| {
                        ui.label(RichText::new(&game.name).color(TEXT).strong());
                        if let Some(exe) = game.primary_exe() {
                            ui.label(
                                RichText::new(exe)
                                    .color(TEXT_MUTED)
                                    .font(FontId::proportional(11.0)),
                            );
                        }
                    });

                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            if is_active {
                                ui.label(RichText::new("Playing").color(SUCCESS).small());
                            } else if styled_button(ui, "Play", ACCENT).clicked() {
                                clicked = true;
                            }
                        },
                    );
                });
            });
    });

    ui.add_space(4.0);
    clicked
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn styled_button(ui: &mut egui::Ui, label: &str, color: Color32) -> egui::Response {
    let btn = egui::Button::new(RichText::new(label).color(Color32::WHITE).strong())
        .fill(color)
        .min_size(Vec2::new(64.0, 28.0))
        .rounding(6.0);
    ui.add(btn)
}

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = BG;
    visuals.panel_fill = BG;
    visuals.widgets.noninteractive.bg_fill = SURFACE;
    visuals.widgets.inactive.bg_fill = SURFACE;
    visuals.widgets.hovered.bg_fill = SURFACE2;
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.selection.bg_fill = ACCENT;
    visuals.hyperlink_color = ACCENT_HOVER;
    visuals.override_text_color = Some(TEXT);
    // Subtle rounding across the board
    visuals.window_rounding = 8.0.into();
    visuals.widgets.noninteractive.rounding = 4.0.into();
    visuals.widgets.inactive.rounding = 4.0.into();
    visuals.widgets.hovered.rounding = 4.0.into();
    visuals.widgets.active.rounding = 4.0.into();
    ctx.set_visuals(visuals);
}

// ── Entry point ───────────────────────────────────────────────────────────────

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("FGM Launcher")
            .with_inner_size([520.0, 680.0])
            .with_min_inner_size([400.0, 400.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "FGM Launcher",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    )
}
