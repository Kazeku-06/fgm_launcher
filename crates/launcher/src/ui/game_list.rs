//! Game list — card-based layout dengan cover art, genre badge, hover effect.

use eframe::egui::{self, Color32, FontId, Pos2, Rect, RichText, Stroke, Ui, Vec2};
use crate::cover::{CoverCache, CoverState};
use crate::discord::Game;
use crate::ui::theme::*;
use crate::ui::widgets::{btn_primary, cover_placeholder, status_pill};

const ROW_H:      f32 = 72.0;
const COVER_W:    f32 = 54.0;
const COVER_H:    f32 = 54.0;
const H_PAD:      f32 = 12.0;
const BTN_W:      f32 = 62.0;

pub fn show(
    ui: &mut Ui,
    games: &[Game],
    filtered: &[usize],
    active_name: Option<&str>,
    covers: &CoverCache,
) -> Option<usize> {
    let mut launched = None;

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .id_salt("game_scroll")
        .show_rows(ui, ROW_H + 1.0, filtered.len(), |ui, range| {
            for &idx in &filtered[range] {
                let game = &games[idx];
                let is_active = active_name == Some(game.name.as_str());
                if row(ui, game, is_active, covers) {
                    launched = Some(idx);
                }
                // thin separator
                let r = ui.available_rect_before_wrap();
                ui.painter().hline(
                    r.x_range(),
                    r.top(),
                    Stroke::new(1.0_f32, BORDER),
                );
                ui.add_space(1.0);
            }
        });

    launched
}

fn row(ui: &mut Ui, game: &Game, is_active: bool, covers: &CoverCache) -> bool {
    let mut clicked = false;
    let avail_w = ui.available_width();
    let desired  = Vec2::new(avail_w, ROW_H);
    let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::hover());
    let hovered = resp.hovered();

    // ── Background ────────────────────────────────────────────────────────────
    let base_bg = if is_active {
        Color32::from_rgba_unmultiplied(52, 199, 89, 18)
    } else {
        SURFACE
    };
    ui.painter().rect_filled(rect, 0.0, base_bg);

    // Hover glow overlay
    if hovered && !is_active {
        ui.painter().rect_filled(
            rect, 0.0,
            Color32::from_rgba_unmultiplied(99, 102, 241, 12),
        );
    }

    // Active left accent bar (3px wide, full height)
    if is_active {
        let bar = Rect::from_min_size(rect.min, Vec2::new(3.0, rect.height()));
        // Draw gradient-like bar: bright at center, fade at edges
        ui.painter().rect_filled(bar, 0.0, SUCCESS);
        ui.painter().rect_filled(
            bar, 0.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 40),
        );
    }

    // ── Cover art ─────────────────────────────────────────────────────────────
    let cover_rect = Rect::from_min_size(
        Pos2::new(
            rect.min.x + H_PAD + if is_active { 3.0 } else { 0.0 },
            rect.min.y + (ROW_H - COVER_H) / 2.0,
        ),
        Vec2::new(COVER_W, COVER_H),
    );

    let cover_child = egui::UiBuilder::new()
        .max_rect(cover_rect)
        .layout(egui::Layout::centered_and_justified(egui::Direction::TopDown));

    let mut cover_ui = ui.new_child(cover_child);

    match game.cover_url() {
        Some(url) => match covers.get_or_fetch(cover_ui.ctx(), &game.id, &url) {
            CoverState::Ready(tex) => {
                cover_ui.add(
                    egui::Image::new(&tex)
                        .fit_to_exact_size(Vec2::new(COVER_W, COVER_H))
                        .corner_radius(cr(8)),
                );
            }
            CoverState::Loading => {
                cover_placeholder(&mut cover_ui, &game.name, Vec2::new(COVER_W, COVER_H));
                // Shimmer loading effect
                cover_ui.painter().rect_filled(
                    cover_rect, cr(8),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 8),
                );
            }
            CoverState::Failed => {
                cover_placeholder(&mut cover_ui, &game.name, Vec2::new(COVER_W, COVER_H));
            }
        },
        None => {
            cover_placeholder(&mut cover_ui, &game.name, Vec2::new(COVER_W, COVER_H));
        }
    }

    // Cover border
    ui.painter().rect_stroke(
        cover_rect,
        cr(8),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 12)),
        egui::StrokeKind::Outside,
    );

    // ── Text area ─────────────────────────────────────────────────────────────
    let text_x    = cover_rect.max.x + 12.0;
    let right_res = H_PAD + BTN_W + 10.0;
    let text_w    = (avail_w - text_x + rect.min.x - right_res).max(60.0);

    let text_rect = Rect::from_min_size(
        Pos2::new(text_x, rect.min.y),
        Vec2::new(text_w, ROW_H),
    );

    let text_builder = egui::UiBuilder::new()
        .max_rect(text_rect)
        .layout(egui::Layout::top_down(egui::Align::LEFT));
    let mut text_ui = ui.new_child(text_builder);

    text_ui.add_space((ROW_H - 38.0) / 2.0);

    // Game name
    let name_color = if is_active { SUCCESS } else if hovered { Color32::WHITE } else { TEXT };
    text_ui.label(
        RichText::new(&game.name)
            .color(name_color)
            .font(FontId::proportional(14.0))
            .strong(),
    );

    // Exe name
    if let Some(exe) = game.primary_exe() {
        let display = exe.rsplit('/').next()
            .or_else(|| exe.rsplit('\\').next())
            .unwrap_or(exe);
        text_ui.label(
            RichText::new(display)
                .color(TEXT_DIM)
                .font(FontId::proportional(10.5)),
        );
    }

    // ── Action area ───────────────────────────────────────────────────────────
    let action_rect = Rect::from_min_size(
        Pos2::new(rect.max.x - H_PAD - BTN_W, rect.min.y),
        Vec2::new(BTN_W + H_PAD, ROW_H),
    );

    let action_builder = egui::UiBuilder::new()
        .max_rect(action_rect)
        .layout(egui::Layout::right_to_left(egui::Align::Center));
    let mut action_ui = ui.new_child(action_builder);

    if is_active {
        // "Playing" pill with glow
        status_pill(&mut action_ui, "● Playing", SUCCESS);
    } else {
        if btn_primary(&mut action_ui, "▶ Play").clicked() {
            clicked = true;
        }
    }

    // Right edge accent line on hover
    if hovered {
        let edge = Rect::from_min_size(
            Pos2::new(rect.max.x - 2.0, rect.min.y),
            Vec2::new(2.0, rect.height()),
        );
        ui.painter().rect_filled(
            edge, 0.0,
            Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 80),
        );
        ui.ctx().request_repaint();
    }

    clicked
}
