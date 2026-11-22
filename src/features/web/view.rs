//! A web search's row in the root list.

use super::Search;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(64, 130, 240), "↗");

pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, search: &Search) -> egui::Response {
    widgets::row(ui, list, index, ICON, &search.title(), search.engine.site(), &search.engine.keyword)
}

pub fn shortcuts() -> Vec<Shortcut> {
    vec![("Open in Browser".into(), "↩")]
}
