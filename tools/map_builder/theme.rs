use bevy_yoleck::bevy_egui::egui::{self, Color32};

pub const CREAM: Color32 = Color32::from_rgb(230, 212, 173);
pub const GILT: Color32 = Color32::from_rgb(199, 156, 71);
pub const WARN: Color32 = Color32::from_rgb(220, 160, 70);

pub fn world_maker_visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = Color32::from_rgb(24, 16, 13);
    visuals.panel_fill = Color32::from_rgb(16, 11, 9);
    visuals.override_text_color = Some(CREAM);
    visuals.window_stroke = egui::Stroke::new(1.0, Color32::from_rgb(120, 86, 36));
    visuals.selection.bg_fill = Color32::from_rgb(92, 64, 24);
    visuals.selection.stroke = egui::Stroke::new(1.0, GILT);
    visuals.hyperlink_color = GILT;
    visuals.warn_fg_color = WARN;
    visuals.widgets.inactive.fg_stroke.color = CREAM;
    visuals.widgets.hovered.fg_stroke.color = Color32::from_rgb(245, 230, 190);
    visuals.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(190, 170, 130);
    visuals
}
