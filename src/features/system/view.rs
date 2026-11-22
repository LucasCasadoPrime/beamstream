//! A system command's row in the root list.

use super::Action;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

fn icon(action: Action) -> Icon {
    match action {
        Action::LockScreen => Icon::Glyph(Color32::from_rgb(90, 140, 230), "L"),
        Action::Sleep => Icon::Glyph(Color32::from_rgb(110, 100, 200), "Z"),
        Action::EmptyTrash => Icon::Glyph(Color32::from_rgb(130, 130, 138), "T"),
        Action::ToggleDarkMode => Icon::Glyph(Color32::from_rgb(70, 70, 90), "◐"),
        Action::ToggleMute => Icon::Glyph(Color32::from_rgb(240, 140, 60), "M"),
        Action::EjectDisks => Icon::Glyph(Color32::from_rgb(120, 170, 200), "⏏"),
    }
}

pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, action: Action) -> egui::Response {
    widgets::row(ui, list, index, icon(action), action.title(), action.subtitle(), "System")
}

pub fn shortcuts(action: Action) -> Vec<Shortcut> {
    vec![(action.title().into(), "↩")]
}
