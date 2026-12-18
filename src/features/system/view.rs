//! A system command's row in the root list, the durations list of Disable Keyboard and Keep Awake,
//! and the screen shown while the keyboard is off.

use super::durations::{choices, countdown};
use super::Action;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32, RichText};
use std::time::Duration;

fn icon(action: Action) -> Icon {
    match action {
        Action::LockScreen => Icon::Glyph(Color32::from_rgb(90, 140, 230), "L"),
        Action::Sleep => Icon::Glyph(Color32::from_rgb(110, 100, 200), "Z"),
        Action::EmptyTrash => Icon::Glyph(Color32::from_rgb(130, 130, 138), "T"),
        Action::ToggleDarkMode => Icon::Glyph(Color32::from_rgb(70, 70, 90), "◐"),
        Action::ToggleMute => Icon::Glyph(Color32::from_rgb(240, 140, 60), "M"),
        Action::EjectDisks => Icon::Glyph(Color32::from_rgb(120, 170, 200), "⏏"),
        Action::DisableKeyboard => Icon::Glyph(Color32::from_rgb(200, 90, 90), "K"),
        Action::KeepAwake => Icon::Glyph(Color32::from_rgb(230, 170, 50), "A"),
    }
}

pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, action: Action) -> egui::Response {
    widgets::row(ui, list, index, icon(action), action.title(), action.subtitle(), "System")
}

pub const STOP_AWAKE: &str = "Stop Keeping Awake";

/// The row that ends Keep Awake, with until when it runs.
pub fn stop_awake_row(ui: &mut egui::Ui, list: &mut ListState, index: usize, until: &str) -> egui::Response {
    widgets::row(ui, list, index, icon(Action::KeepAwake), STOP_AWAKE, until, "System")
}

pub fn shortcuts(action: Action) -> Vec<Shortcut> {
    vec![(action.title().into(), "↩")]
}

/// The durations to choose from for `action`. Returns the clicked row.
pub fn draw_durations(ui: &mut egui::Ui, list: &mut ListState, action: Action) -> Option<usize> {
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("durations").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        widgets::section(ui, "How long?");
        for (i, c) in choices(action).iter().enumerate() {
            if widgets::row(ui, list, i, icon(action), c.label, "", action.title()).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// While the keyboard is off: the time left and a button to turn it back on, which returns `Some(0)`.
pub fn draw_keyboard_off(ui: &mut egui::Ui, left: Duration) -> Option<usize> {
    let mut clicked = None;
    ui.vertical_centered(|ui| {
        ui.add_space(ui.available_height() * 0.18);
        ui.label(RichText::new("Keyboard off for cleaning").size(20.0).strong());
        ui.add_space(10.0);
        ui.label(RichText::new(countdown(left)).size(56.0).monospace());
        ui.add_space(14.0);
        let button = egui::Button::new(RichText::new("Turn Back On").size(16.0)).min_size(egui::vec2(160.0, 36.0));
        if ui.add(button).clicked() {
            clicked = Some(0);
        }
        ui.add_space(10.0);
        ui.label(RichText::new("Mouse and trackpad still work").weak());
    });
    clicked
}
