//! Colour palette and egui theme — mirrors the web landing page exactly.

use eframe::egui::{self, Color32, CornerRadius, FontId, Stroke};

// ── Palette — same CSS vars as the web ───────────────────────────────────────

pub const BG:          Color32 = Color32::from_rgb(8,   8,   8);
pub const SURFACE:     Color32 = Color32::from_rgb(17,  17,  17);
pub const SURFACE2:    Color32 = Color32::from_rgb(26,  26,  26);
pub const SURFACE3:    Color32 = Color32::from_rgb(46,  46,  46);
pub const BORDER:      Color32 = Color32::from_rgb(34,  34,  34);
pub const BORDER2:     Color32 = Color32::from_rgb(46,  46,  46);
pub const TEXT:        Color32 = Color32::from_rgb(232, 232, 232);
pub const TEXT_MUTED:  Color32 = Color32::from_rgb(136, 136, 136);
pub const TEXT_DIM:    Color32 = Color32::from_rgb(68,  68,  68);
pub const WHITE:       Color32 = Color32::from_rgb(255, 255, 255);
pub const SUCCESS:     Color32 = Color32::from_rgb(59,  165, 93);
pub const SUCCESS_DIM: Color32 = Color32::from_rgb(40,  110, 65);
pub const DANGER:      Color32 = Color32::from_rgb(237, 66,  69);

// Keep these for compat with other modules that import them
pub const ACCENT:      Color32 = Color32::from_rgb(232, 232, 232);
pub const ACCENT_DIM:  Color32 = Color32::from_rgb(180, 180, 180);

// ── Font helpers ──────────────────────────────────────────────────────────────

pub fn font_title()  -> FontId { FontId::proportional(20.0) }
pub fn font_body()   -> FontId { FontId::proportional(14.0) }
pub fn font_small()  -> FontId { FontId::proportional(11.5) }
pub fn font_button() -> FontId { FontId::proportional(13.5) }
#[allow(dead_code)]
pub fn font_mono()   -> FontId { FontId::monospace(12.0) }

pub fn cr(r: u8) -> CornerRadius { CornerRadius::same(r) }

// ── Apply ─────────────────────────────────────────────────────────────────────

pub fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    use egui::TextStyle::*;
    style.text_styles.insert(Body,      FontId::proportional(14.0));
    style.text_styles.insert(Button,    FontId::proportional(13.5));
    style.text_styles.insert(Heading,   FontId::proportional(20.0));
    style.text_styles.insert(Small,     FontId::proportional(11.5));
    style.text_styles.insert(Monospace, FontId::monospace(12.0));

    style.spacing.item_spacing      = egui::Vec2::new(8.0, 5.0);
    style.spacing.button_padding    = egui::Vec2::new(14.0, 7.0);
    style.spacing.window_margin     = egui::Margin::same(0);
    style.spacing.scroll.bar_width  = 4.0;
    style.spacing.scroll.bar_inner_margin = 2.0;
    style.spacing.indent            = 0.0;
    ctx.set_style(style);

    let mut v = egui::Visuals::dark();
    v.panel_fill        = BG;
    v.window_fill       = BG;
    v.faint_bg_color    = SURFACE;
    v.extreme_bg_color  = BG;
    v.code_bg_color     = SURFACE2;
    v.override_text_color = Some(TEXT);

    // Widgets
    v.widgets.noninteractive.bg_fill      = SURFACE;
    v.widgets.noninteractive.weak_bg_fill = SURFACE;
    v.widgets.noninteractive.bg_stroke    = Stroke::new(1.0_f32, BORDER);
    v.widgets.noninteractive.fg_stroke    = Stroke::new(1.0_f32, TEXT_MUTED);
    v.widgets.noninteractive.corner_radius = cr(6);

    v.widgets.inactive.bg_fill      = SURFACE2;
    v.widgets.inactive.weak_bg_fill = SURFACE2;
    v.widgets.inactive.bg_stroke    = Stroke::new(1.0_f32, BORDER2);
    v.widgets.inactive.fg_stroke    = Stroke::new(1.0_f32, TEXT);
    v.widgets.inactive.corner_radius = cr(6);

    v.widgets.hovered.bg_fill      = SURFACE3;
    v.widgets.hovered.weak_bg_fill = SURFACE3;
    v.widgets.hovered.bg_stroke    = Stroke::new(1.0_f32, BORDER2);
    v.widgets.hovered.fg_stroke    = Stroke::new(1.0_f32, WHITE);
    v.widgets.hovered.corner_radius = cr(6);
    v.widgets.hovered.expansion     = 0.0;

    v.widgets.active.bg_fill      = SURFACE3;
    v.widgets.active.weak_bg_fill = SURFACE3;
    v.widgets.active.bg_stroke    = Stroke::new(1.0_f32, TEXT_MUTED);
    v.widgets.active.fg_stroke    = Stroke::new(1.5_f32, WHITE);
    v.widgets.active.corner_radius = cr(6);

    v.widgets.open.bg_fill      = SURFACE2;
    v.widgets.open.bg_stroke    = Stroke::new(1.0_f32, BORDER2);
    v.widgets.open.corner_radius = cr(6);

    v.selection.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 30);
    v.selection.stroke  = Stroke::new(1.0_f32, TEXT_MUTED);
    v.hyperlink_color   = TEXT;

    v.window_corner_radius = cr(10);
    v.window_stroke        = Stroke::new(1.0_f32, BORDER);
    v.window_shadow = egui::Shadow {
        offset: [0, 4],
        blur:   24,
        spread: 0,
        color:  Color32::from_black_alpha(120),
    };

    // Thin scrollbar
    v.extreme_bg_color = BG;

    ctx.set_visuals(v);
}
