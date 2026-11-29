//! Global theme management for UniCraft.

use crate::configuration::{AppearanceConfig, ThemeMode};
use egui::{Color32, Context, Visuals};

pub fn apply_theme(ctx: &Context, config: &AppearanceConfig) {
    let mut visuals = match config.theme_mode {
        ThemeMode::Dark | ThemeMode::System => Visuals::dark(),
        ThemeMode::Light => Visuals::light(),
    };

    let accent = Color32::from_rgb(
        config.primary_accent[0],
        config.primary_accent[1],
        config.primary_accent[2],
    );

    visuals.selection.bg_fill = accent;
    visuals.hyperlink_color = accent;

    ctx.set_visuals(visuals);
}
