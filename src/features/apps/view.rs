//! An application's row in the root list.

use super::App;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32, TextureId};

/// Shown while the real icon is still being rendered.
const LOADING_ICON: Icon = Icon::Glyph(Color32::TRANSPARENT, "");

pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, app: &App, icon: Option<TextureId>) -> egui::Response {
    let icon = icon.map(Icon::Image).unwrap_or(LOADING_ICON);
    widgets::row(ui, list, index, icon, &app.name, "", "Application")
}

pub fn shortcuts() -> Vec<Shortcut> {
    vec![("Open Application".into(), "↩"), ("Show in Finder".into(), "⌘↩")]
}
