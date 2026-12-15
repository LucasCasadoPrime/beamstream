//! The calculator's row in the root list.

use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(80, 190, 120), "=");

pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, answer: &str, expression: &str) -> egui::Response {
    widgets::row(ui, list, index, ICON, &format!("= {answer}"), expression, "Calculator")
}

/// ↩ copies the answer, ⌘↩ pastes it.
pub fn shortcuts(target: &str) -> Vec<Shortcut> {
    vec![("Copy Answer".into(), "↩"), (format!("Paste to {target}"), "⌘↩")]
}
