//! Settings drawer shown when the user clicks the ⚙ button.

use eframe::egui::{self, RichText, Ui};
use crate::settings::Settings;
use crate::ui::theme::*;
use crate::ui::widgets::{btn_ghost, btn_primary, subtle_separator};

/// Renders the settings panel inside a side panel or modal area.
/// Returns true when the user clicks "Save & Close".
pub fn show(ui: &mut Ui, settings: &mut Settings, cache_age_secs: Option<u64>) -> bool {
    let mut close = false;

    ui.add_space(8.0);
    ui.label(
        RichText::new("Settings")
            .font(font_title())
            .color(TEXT)
            .strong(),
    );
    ui.add_space(12.0);
    subtle_separator(ui);
    ui.add_space(10.0);

    // ── General ──────────────────────────────────────────────────────────────
    section_label(ui, "GENERAL");
    ui.add_space(6.0);

    toggle_row(
        ui,
        "Launch on Windows startup",
        "Register fgm-launcher in the Windows startup registry.",
        &mut settings.launch_on_startup,
    );
    toggle_row(
        ui,
        "Minimize to tray",
        "Close button hides the window instead of quitting.",
        &mut settings.minimize_to_tray,
    );

    ui.add_space(10.0);

    // ── Display ───────────────────────────────────────────────────────────────
    section_label(ui, "DISPLAY");
    ui.add_space(6.0);

    toggle_row(
        ui,
        "Show elapsed time",
        "Show how long the current fake session has been running.",
        &mut settings.show_elapsed,
    );
    toggle_row(
        ui,
        "Show executable hint",
        "Show the .exe name under each game title.",
        &mut settings.show_exe_hint,
    );

    ui.add_space(10.0);
    subtle_separator(ui);
    ui.add_space(8.0);

    // ── Cache info ────────────────────────────────────────────────────────────
    section_label(ui, "GAME LIST CACHE");
    ui.add_space(6.0);
    if let Some(age) = cache_age_secs {
        let age_str = if age < 60 {
            format!("{age}s ago")
        } else if age < 3600 {
            format!("{}m ago", age / 60)
        } else {
            format!("{}h ago", age / 3600)
        };
        ui.label(
            RichText::new(format!("Last refreshed: {age_str}"))
                .color(TEXT_MUTED)
                .font(font_small()),
        );
    } else {
        ui.label(
            RichText::new("No local cache yet")
                .color(TEXT_MUTED)
                .font(font_small()),
        );
    }

    ui.add_space(10.0);
    subtle_separator(ui);
    ui.add_space(12.0);

    // ── Buttons ───────────────────────────────────────────────────────────────
    ui.horizontal(|ui| {
        if btn_primary(ui, "Save & Close").clicked() {
            close = true;
        }
        ui.add_space(8.0);
        if btn_ghost(ui, "Cancel").clicked() {
            close = true;
        }
    });

    ui.add_space(8.0);

    close
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn section_label(ui: &mut Ui, label: &str) {
    ui.label(
        RichText::new(label)
            .color(TEXT_DIM)
            .font(FontId::proportional(10.5))
            .strong(),
    );
}

fn toggle_row(ui: &mut Ui, label: &str, tip: &str, value: &mut bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new(label).color(TEXT).font(font_body()));
            ui.label(RichText::new(tip).color(TEXT_MUTED).font(font_small()));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(egui::Checkbox::without_text(value));
        });
    });
    ui.add_space(6.0);
}

use eframe::egui::FontId;
