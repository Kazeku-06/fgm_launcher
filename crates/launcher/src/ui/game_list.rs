//! The scrollable game list panel.

use eframe::egui::{self, Color32, FontId, Response, RichText, Rounding, Stroke, Ui, Vec2};
use crate::cover::{CoverCache, CoverState};
use crate::discord::Game;
use crate::ui::theme::*;
use crate::ui::widgets::{btn_ghost, btn_primary, cover_placeholder};

const ROW_HEIGHT: f32  = 64.0;
const COVER_SIZE: Vec2 = Vec2::new(48.0, 48.0);

/// Renders the full game list.  Returns the index of a game the user
/// clicked Play on, if any.
pub fn show(
    ui: &mut Ui,
    games: &[Game],
    filtered: &[usize],
    active_name: Option<&str>,
    covers: &CoverCache,
) -> Option<usize> {
    let mut launched: Option<usize> = None;

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .id_salt("game_scroll")
        .show_rows(ui, ROW_HEIGHT, filtered.len(), |ui, range| {
            for &idx in &filtered[range] {
                let game = &games[idx];
                let is_active = active_name == Some(game.name.as_str());

                if game_row(ui, game, is_active, covers).clicked {
                    launched = Some(idx);
                }
            }
        });

    launched
}

// ── Single row ────────────────────────────────────────────────────────────────

struct RowResult {
    clicked: bool,
}

fn game_row(
    ui: &mut Ui,
    game: &Game,
    is_active: bool,
    covers: &CoverCache,
) -> RowResult {
    let mut clicked = false;

    let bg_color   = if is_active { Color32::from_rgba_unmultiplied(59, 165, 93, 14) } else { SURFACE };
    let border     = if is_active { SUCCESS_DIM } else { SURFACE2 };
    let hover_fill = SURFACE2;

    let frame = egui::Frame::default()
        .fill(bg_color)
        .rounding(Rounding::same(7.0))
        .stroke(Stroke::new(1.0, border))
        .inner_margin(egui::Margin::symmetric(12, 8));

    // We want the whole row to be hoverable.
    let available_width = ui.available_width() - 16.0 * 2.0;

    ui.horizontal(|ui| {
        ui.add_space(16.0);

        let resp = frame.show(ui, |ui| {
            ui.set_min_width(available_width);
            ui.set_min_height(ROW_HEIGHT - 12.0);

            ui.horizontal(|ui| {
                // ── Cover art ───────────────────────────────────────────
                match game.cover_url() {
                    Some(url) => {
                        match covers.get_or_fetch(ui.ctx(), &game.id, &url) {
                            CoverState::Ready(tex) => {
                                ui.add(
                                    egui::Image::new(&tex)
                                        .fit_to_exact_size(COVER_SIZE)
                                        .rounding(Rounding::same(5.0)),
                                );
                            }
                            CoverState::Loading | CoverState::Failed => {
                                cover_placeholder(ui, &game.name, COVER_SIZE);
                            }
                        }
                    }
                    None => cover_placeholder(ui, &game.name, COVER_SIZE),
                }

                ui.add_space(10.0);

                // ── Name + exe ──────────────────────────────────────────
                ui.vertical(|ui| {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&game.name)
                            .color(TEXT)
                            .strong()
                            .font(font_body()),
                    );
                    if let Some(exe) = game.primary_exe() {
                        ui.label(
                            RichText::new(exe)
                                .color(TEXT_MUTED)
                                .font(font_small()),
                        );
                    }
                });

                // ── Action ──────────────────────────────────────────────
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if is_active {
                        ui.label(
                            RichText::new("● Playing")
                                .color(SUCCESS)
                                .font(font_small()),
                        );
                    } else {
                        if btn_primary(ui, "▶  Play").clicked() {
                            clicked = true;
                        }
                    }
                });
            });
        });

        // Highlight on hover — repaint the background if hovered.
        let rect = resp.response.rect;
        if ui.rect_contains_pointer(rect) {
            ui.painter().rect_filled(
                rect,
                Rounding::same(7.0),
                Color32::from_rgba_unmultiplied(
                    hover_fill.r(),
                    hover_fill.g(),
                    hover_fill.b(),
                    30,
                ),
            );
            ui.ctx().request_repaint();
        }
    });

    ui.add_space(4.0);
    RowResult { clicked }
}
