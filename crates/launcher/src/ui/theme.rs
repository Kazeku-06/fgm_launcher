//! Colour palette and global egui theme.

use eframe::egui::{self, Color32, FontId, Rounding, Stroke};

// ── Palette ───────────────────────────────────────────────────────────────────

pub const BG: Color32          = Color32::from_rgb(15, 15, 20);
pub const SURFACE: Color32     = Color32::from_rgb(24, 24, 34);
pub const SURFACE2: Color32    = Color32::from_rgb(32, 32, 46);
pub const SURFACE3: Color32    = Color32::from_rgb(42, 42, 60);
pub const ACCENT: Color32      = Color32::from_rgb(88, 101, 242);   // blurple
pub const ACCENT_DIM: Color32  = Color32::from_rgb(66,  76, 182);
pub const ACCENT_GLOW: Color32 = Color32::from_rgb(110, 124, 255);
pub const TEXT: Color32        = Color32::from_rgb(220, 221, 222);
pub const TEXT_MUTED: Color32  = Color32::from_rgb(110, 112, 130);
pub const TEXT_DIM: Color32    = Color32::from_rgb(72,  74,  90);
pub const SUCCESS: Color32     = Color32::from_rgb(59, 165, 93);
pub const SUCCESS_DIM: Color32 = Color32::from_rgb(40, 120, 65);
pub const DANGER: Color32      = Color32::from_rgb(237, 66, 69);
pub const WARN: Color32        = Color32::from_rgb(250, 166, 26);

// ── Font IDs ──────────────────────────────────────────────────────────────────

pub fn font_title() -> FontId   { FontId::proportional(22.0) }
pub fn font_body() -> FontId    { FontId::proportional(14.0) }
pub fn font_small() -> FontId   { FontId::proportional(11.5) }
pub fn font_button() -> FontId  { FontId::proportional(13.5) }
pub fn font_mono() -> FontId    { FontId::monospace(12.0) }

// ── Apply ─────────────────────────────────────────────────────────────────────

pub fn apply(ctx: &egui::Context) {
    // Text styles
    let mut style = (*ctx.style()).clone();
    use egui::TextStyle::*;
    style.text_styles.insert(Body,    FontId::proportional(14.0));
    style.text_styles.insert(Button,  FontId::proportional(13.5));
    style.text_styles.insert(Heading, FontId::proportional(20.0));
    style.text_styles.insert(Small,   FontId::proportional(11.5));
    style.text_styles.insert(Monospace, FontId::monospace(12.0));
    // Comfortable spacing
    style.spacing.item_spacing   = egui::Vec2::new(8.0, 6.0);
    style.spacing.button_padding = egui::Vec2::new(12.0, 6.0);
    style.spacing.scroll.bar_width = 6.0;
    ctx.set_style(style);

    // Visuals
    let mut v = egui::Visuals::dark();
    v.window_fill   = BG;
    v.panel_fill    = BG;
    v.faint_bg_color = SURFACE;

    v.widgets.noninteractive.bg_fill  = SURFACE;
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.noninteractive.rounding  = Rounding::same(4.0);

    v.widgets.inactive.bg_fill   = SURFACE2;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.inactive.rounding  = Rounding::same(5.0);

    v.widgets.hovered.bg_fill   = SURFACE3;
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.hovered.rounding  = Rounding::same(5.0);
    v.widgets.hovered.expansion = 1.0;

    v.widgets.active.bg_fill   = ACCENT_DIM;
    v.widgets.active.fg_stroke = Stroke::new(1.5, Color32::WHITE);
    v.widgets.active.rounding  = Rounding::same(5.0);

    v.selection.bg_fill   = ACCENT;
    v.selection.stroke    = Stroke::new(1.0, ACCENT_GLOW);
    v.hyperlink_color     = ACCENT_GLOW;
    v.override_text_color = Some(TEXT);

    v.window_rounding  = Rounding::same(10.0);
    v.window_stroke    = Stroke::new(1.0, SURFACE3);
    v.window_shadow    = egui::Shadow {
        offset: egui::Vec2::new(0.0, 4.0),
        blur: 20.0,
        spread: 0.0,
        color: Color32::from_black_alpha(80),
    };

    // Thin scrollbar
    v.extreme_bg_color = BG;
    v.code_bg_color    = SURFACE2;

    ctx.set_visuals(v);
}
