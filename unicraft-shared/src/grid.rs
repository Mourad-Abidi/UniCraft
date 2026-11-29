//! Viewport background and grid options.

use crate::configuration::BackgroundGridConfig;
use egui::Color32;

pub fn viewport_background_color(config: &BackgroundGridConfig, dark_theme: bool) -> Color32 {
    if config.use_custom_background {
        Color32::from_rgb(
            config.custom_background_color[0],
            config.custom_background_color[1],
            config.custom_background_color[2],
        )
    } else if dark_theme {
        Color32::from_rgb(24, 28, 36)
    } else {
        Color32::from_rgb(240, 242, 245)
    }
}
