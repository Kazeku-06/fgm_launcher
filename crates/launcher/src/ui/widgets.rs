//! Reusable widget helpers.

use eframe::egui::{self, Color32, FontId, Response, RichText, Stroke, Ui, Vec2};
use crate::ui::theme::*;

// ── Buttons ───────────────────────────────────────────────────────────────────

/// White-fill primary button — mirrors web .btn-primary
pub fn btn_primary(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(label).color(BG).font(font_button()).strong(),
        )
        .fill(WHITE)
        .min_size(Vec2::new(64.0, 28.0))
        .corner_radius(cr(6)),
    )
}

/// Red danger button
pub fn btn_danger(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(
            RichText::new(label).color(Color32::WHITE).font(font_button()).strong(),
        )
        .fill(DANGER)
        .min_size(Vec2::new(56.0, 26.0))
        .corner_radius(cr(6)),
    )
}

/// Transparent ghost button with border
pub fn btn_ghost(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).color(TEXT_MUTED).font(font_button()))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::new(1.0_f32, BORDER2))
            .min_size(Vec2::new(64.0, 28.0))
            .corner_radius(cr(6)),
    )
}

// ── Cover placeholder ─────────────────────────────────────────────────────────

pub fn cover_placeholder(ui: &mut Ui, game_name: &str, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_filled(rect, cr(5), SURFACE2);
    let letter = game_name.chars().next().unwrap_or('?').to_uppercase().to_string();
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter,
        FontId::proportional(size.y * 0.45),
        TEXT_DIM,
    );
}

// ── Subtle separator ──────────────────────────────────────────────────────────

pub fn separator(ui: &mut Ui) {
    let rect = ui.available_rect_before_wrap();
    ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0_f32, BORDER));
    ui.add_space(1.0);
}

// ── Status pill ───────────────────────────────────────────────────────────────

#[allow(dead_code)]
pub fn status_pill(ui: &mut Ui, label: &str, color: Color32) {
    let padding = Vec2::new(7.0, 3.0);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font_small(), color);
    let size = galley.size() + padding * 2.0;
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_filled(
        rect, cr(10),
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 25),
    );
    ui.painter().rect_stroke(
        rect, cr(10),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 80)),
        egui::StrokeKind::Outside,
    );
    ui.painter().galley(rect.min + padding, galley, color);
}

// ── Tooltip ───────────────────────────────────────────────────────────────────

#[allow(dead_code)]
pub fn with_tooltip(ui: &mut Ui, tip: &str, f: impl FnOnce(&mut Ui) -> Response) {
    let r = f(ui);
    if r.hovered() {
        egui::show_tooltip_at_pointer(ui.ctx(), ui.layer_id(), egui::Id::new(tip), |ui| {
            ui.label(RichText::new(tip).color(TEXT_MUTED).font(font_small()));
        });
    }
}
