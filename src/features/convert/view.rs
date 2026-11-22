//! A conversion's row in the root list.

use super::Conversion;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

const ICON: Icon = Icon::Glyph(Color32::from_rgb(60, 170, 200), "⇄");

pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, c: &Conversion) -> egui::Response {
    let accessory = match &c.rates_date {
        Some(date) => format!("ECB rates of {date}"),
        None => "Conversion".to_string(),
    };
    widgets::row(ui, list, index, ICON, &format!("= {} {}", c.answer, c.unit), &c.input, &accessory)
}
