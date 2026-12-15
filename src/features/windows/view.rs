//! A window layout's row in the root list, with its global shortcut.

use super::Action;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(90, 120, 200), "▣");

/// `shortcuts_on` shows the global shortcut on the right, when window shortcuts are turned on.
pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, action: Action, shortcuts_on: bool) -> egui::Response {
    let accessory = if shortcuts_on { action.hotkey().label() } else { "Window".to_string() };
    widgets::row(ui, list, index, ICON, action.title(), "Window in front", &accessory)
}

pub fn shortcuts() -> Vec<Shortcut> {
    vec![("Arrange Window".into(), "↩")]
}
