//! Reusable widget helpers.

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Response, RichText, Stroke, Ui, Vec2,
};
use crate::ui::theme::*;

fn cr(r: u8) -> CornerRadius { CornerRadius::same(r) }

// ── Buttons ───────────────────────────────────────────────────────────────────

pub fn btn_primary(ui: &mut Ui, label: &str) -> Response {
    styled_btn(ui, label, ACCENT, Color32::WHITE, 72.0)
}

pub fn btn_danger(ui: &mut Ui, label: &str) -> Response {
    styled_btn(ui, label, DANGER, Color32::WHITE, 72.0)
}

pub fn btn_ghost(ui: &mut Ui, label: &str) -> Response {
    let btn = egui::Button::new(RichText::new(label).color(TEXT_MUTED).font(font_button()))
        .fill(Color32::TRANSPARENT)
        .stroke(Stroke::new(1.0_f32, SURFACE3))
        .min_size(Vec2::new(72.0, 28.0))
        .corner_radius(cr(6));
    ui.add(btn)
}

fn styled_btn(
    ui: &mut Ui,
    label: &str,
    fill: Color32,
    text_color: Color32,
    min_width: f32,
) -> Response {
    let btn = egui::Button::new(
        RichText::new(label)
            .color(text_color)
            .font(font_button())
            .strong(),
    )
    .fill(fill)
    .min_size(Vec2::new(min_width, 30.0))
    .corner_radius(cr(6));
    ui.add(btn)
}

// ── Separator ─────────────────────────────────────────────────────────────────

pub fn subtle_separator(ui: &mut Ui) {
    ui.add_space(4.0);
    let rect = ui.available_rect_before_wrap();
    let y = rect.top();
    ui.painter().hline(rect.x_range(), y, Stroke::new(1.0_f32, SURFACE2));
    ui.add_space(4.0);
}

// ── Status pill ───────────────────────────────────────────────────────────────

pub fn status_pill(ui: &mut Ui, label: &str, color: Color32) {
    let padding = Vec2::new(8.0, 3.0);
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font_small(), color);
    let size = galley.size() + padding * 2.0;
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        cr(10),
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 30),
    );
    ui.painter().rect_stroke(
        rect,
        cr(10),
        Stroke::new(1.0_f32, color),
        egui::StrokeKind::Outside,
    );
    ui.painter().galley(rect.min + padding, galley, color);
}

// ── Cover art placeholder ─────────────────────────────────────────────────────

pub fn cover_placeholder(ui: &mut Ui, game_name: &str, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().rect_filled(rect, cr(6), SURFACE2);
    let letter = game_name.chars().next().unwrap_or('?').to_uppercase().to_string();
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        letter,
        FontId::proportional(size.y * 0.5),
        TEXT_MUTED,
    );
}

// ── Tooltip helper ────────────────────────────────────────────────────────────

#[allow(dead_code)]
pub fn with_tooltip(ui: &mut Ui, tip: &str, add_contents: impl FnOnce(&mut Ui) -> Response) {
    let resp = add_contents(ui);
    if resp.hovered() {
        egui::show_tooltip_at_pointer(ui.ctx(), ui.layer_id(), egui::Id::new(tip), |ui| {
            ui.label(RichText::new(tip).color(TEXT_MUTED).font(font_small()));
        });
    }
}

// ── Active game banner ────────────────────────────────────────────────────────

/// Full-width banner shown while a fake game is running.
/// Returns true if Stop was clicked.
pub fn active_game_banner(ui: &mut Ui, game_name: &str, elapsed: &str) -> bool {
    let mut stopped = false;

    let frame = egui::Frame::default()
        .fill(Color32::from_rgba_unmultiplied(59, 165, 93, 18))
        .corner_radius(cr(8))
        .stroke(Stroke::new(1.0_f32, SUCCESS_DIM))
        .inner_margin(egui::Margin::symmetric(14, 10));

    frame.show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new("🎮").font(FontId::proportional(18.0)));
            ui.vertical(|ui| {
                ui.label(RichText::new(game_name).color(TEXT).strong().font(font_body()));
                if !elapsed.is_empty() {
                    ui.label(
                        RichText::new(format!("⏱  {elapsed}"))
                            .color(TEXT_MUTED)
                            .font(font_small()),
                    );
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if btn_danger(ui, "■  Stop").clicked() {
                    stopped = true;
                }
            });
        });
    });

    stopped
}
