//! Virtualised scrollable game list — styled like the web feature grid.

use eframe::egui::{self, Color32, RichText, Stroke, Ui, Vec2};
use crate::cover::{CoverCache, CoverState};
use crate::discord::Game;
use crate::ui::theme::*;
use crate::ui::widgets::{btn_primary, cover_placeholder};

const ROW_H:      f32  = 62.0;
const COVER_SIZE: Vec2 = Vec2::new(38.0, 38.0);
const PAD:        f32  = 14.0;

/// Returns the index of a game whose Play button was clicked.
pub fn show(
    ui: &mut Ui,
    games: &[Game],
    filtered: &[usize],
    active_name: Option<&str>,
    covers: &CoverCache,
) -> Option<usize> {
    let mut launched = None;
    let avail = ui.available_width();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .id_salt("game_scroll")
        .show_rows(ui, ROW_H + 1.0, filtered.len(), |ui, range| {
            for &idx in &filtered[range] {
                let game   = &games[idx];
                let active = active_name == Some(game.name.as_str());
                if row(ui, game, active, covers, avail) {
                    launched = Some(idx);
                }
                // 1 px separator
                let r = ui.available_rect_before_wrap();
                ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0_f32, BORDER));
                ui.add_space(1.0);
            }
        });

    launched
}

// ── Single row ────────────────────────────────────────────────────────────────

fn row(ui: &mut Ui, game: &Game, is_active: bool, covers: &CoverCache, avail: f32) -> bool {
    let mut clicked = false;

    let bg = if is_active {
        Color32::from_rgba_unmultiplied(59, 165, 93, 12)
    } else {
        Color32::TRANSPARENT
    };

    // Allocate the full row rect manually so hover covers the whole row.
    let desired = egui::Vec2::new(avail, ROW_H);
    let (rect, response) = ui.allocate_exact_size(desired, egui::Sense::hover());

    // Hover highlight
    let hovered = response.hovered();
    let row_bg  = if hovered && !is_active {
        Color32::from_rgba_unmultiplied(255, 255, 255, 5)
    } else {
        bg
    };
    if row_bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, 0.0, row_bg);
    }

    // Active left-edge indicator
    if is_active {
        let bar = egui::Rect::from_min_size(
            rect.min,
            egui::Vec2::new(2.0, rect.height()),
        );
        ui.painter().rect_filled(bar, 0.0, SUCCESS);
    }

    // Layout inside the row using a child ui
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(egui::Vec2::new(PAD, 0.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );

    child.horizontal(|ui| {
        // Cover
        match game.cover_url() {
            Some(url) => match covers.get_or_fetch(ui.ctx(), &game.id, &url) {
                CoverState::Ready(tex) => {
                    ui.add(
                        egui::Image::new(&tex)
                            .fit_to_exact_size(COVER_SIZE)
                            .corner_radius(cr(4)),
                    );
                }
                _ => cover_placeholder(ui, &game.name, COVER_SIZE),
            },
            None => cover_placeholder(ui, &game.name, COVER_SIZE),
        }

        ui.add_space(12.0);

        // Name + exe — left-aligned, takes remaining width
        let btn_w   = 64.0;
        let gap     = 12.0;
        let text_w  = avail - PAD * 2.0 - COVER_SIZE.x - 12.0 - btn_w - gap;

        ui.vertical(|ui| {
            ui.set_max_width(text_w);
            ui.add_space(2.0);
            ui.label(
                RichText::new(&game.name)
                    .color(TEXT)
                    .strong()
                    .font(font_body()),
            );
            if let Some(exe) = game.primary_exe() {
                ui.label(
                    RichText::new(exe)
                        .color(TEXT_DIM)
                        .font(font_small()),
                );
            }
        });

        // Right: action
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if is_active {
                ui.label(
                    RichText::new("Playing")
                        .color(SUCCESS)
                        .font(font_small()),
                );
            } else if btn_primary(ui, "Play").clicked() {
                clicked = true;
            }
        });
    });

    if hovered {
        ui.ctx().request_repaint();
    }

    clicked
}
