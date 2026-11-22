//! Window size, layout metrics and colors.

use eframe::egui::{self, Color32, CornerRadius, Stroke};

pub const WINDOW_W: f32 = 750.0;
pub const WINDOW_H: f32 = 475.0;
pub const HEADER_H: f32 = 56.0;
pub const FOOTER_H: f32 = 40.0;
pub const ROW_H: f32 = 40.0;

pub const BG: Color32 = Color32::from_rgba_premultiplied(28, 28, 30, 250);
pub const BORDER: Color32 = Color32::from_rgba_premultiplied(70, 70, 74, 255);
pub const SEPARATOR: Color32 = Color32::from_rgba_premultiplied(52, 52, 56, 255);
pub const TEXT: Color32 = Color32::from_rgb(236, 236, 238);
pub const SUBTEXT: Color32 = Color32::from_rgb(142, 142, 147);
pub const SELECTED: Color32 = Color32::from_rgba_premultiplied(56, 56, 60, 255);
pub const HOVERED: Color32 = Color32::from_rgba_premultiplied(40, 40, 44, 255);
pub const BUTTON: Color32 = Color32::from_rgb(44, 44, 48);
pub const KEYCAP: Color32 = Color32::from_rgb(52, 52, 56);
pub const FAINT_RULE: Color32 = Color32::from_rgb(42, 42, 46);
pub const FOOTER_BG: Color32 = Color32::from_rgba_premultiplied(34, 34, 37, 255);
pub const ACCENT: Color32 = Color32::from_rgb(255, 99, 99);
/// Icon color for settings-like rows.
pub const GRAY_ICON: Color32 = Color32::from_rgb(120, 120, 128);

pub fn apply(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.selection.bg_fill = Color32::from_rgb(64, 110, 200);
    visuals.text_cursor.stroke = Stroke::new(2.0_f32, ACCENT);
    ctx.set_visuals(visuals);
}

/// The rounded, bordered panel that fills the window.
pub fn window_frame() -> egui::Frame {
    egui::Frame::new().fill(BG).corner_radius(CornerRadius::same(12)).stroke(Stroke::new(1.0_f32, BORDER))
}

pub fn separator() -> Stroke {
    Stroke::new(1.0_f32, SEPARATOR)
}
