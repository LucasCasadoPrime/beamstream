//! Extension rows: the extensions themselves in the root list, and the results they print,
//! in the root list after their keyword or in an extension's own view.

use super::{Extension, Item};
use crate::features::apps::icons::Icons;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

/// Drawn for an extension or result without an icon of its own.
const DEFAULT_ICON: &str = "🧩";
pub const FOLDER_ICON: Icon = Icon::Glyph(Color32::from_rgb(150, 100, 230), "+");

/// An emoji or short text, drawn by the system; a blank tile while it renders.
pub fn icon(ui: &egui::Ui, icons: &mut Icons, text: Option<&str>) -> Icon {
    let text = text.filter(|t| !t.trim().is_empty()).unwrap_or(DEFAULT_ICON);
    icons.get_text(ui.ctx(), text).map(Icon::Image).unwrap_or(Icon::Glyph(Color32::TRANSPARENT, ""))
}

/// An installed extension in the root list; ↩ opens its view.
pub fn extension_row(ui: &mut egui::Ui, list: &mut ListState, index: usize, ext: &Extension, icons: &mut Icons) -> egui::Response {
    let icon = icon(ui, icons, ext.manifest.icon.as_deref());
    let accessory = ext.manifest.keyword.as_deref().unwrap_or("Extension");
    widgets::row(ui, list, index, icon, &ext.manifest.name, &ext.manifest.description, accessory)
}

pub fn item_row(ui: &mut egui::Ui, list: &mut ListState, index: usize, item: &Item, icons: &mut Icons) -> egui::Response {
    let icon = icon(ui, icons, item.icon.as_deref());
    widgets::row(ui, list, index, icon, &item.title, &item.subtitle, &item.accessory)
}

/// What an extension's own view shows.
pub struct Results<'a> {
    pub items: &'a [Item],
    pub error: Option<&'a str>,
    pub running: bool,
}

pub fn draw(ui: &mut egui::Ui, list: &mut ListState, ext: &Extension, results: &Results, icons: &mut Icons) -> Option<usize> {
    if let Some(error) = results.error {
        widgets::empty(ui, &format!("{} failed: {error}", ext.manifest.name));
        return None;
    }
    if results.items.is_empty() {
        widgets::empty(ui, if results.running { "Loading…" } else { "No results" });
        return None;
    }
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt(("extension", &ext.id)).auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        widgets::section(ui, &ext.manifest.name);
        for (i, item) in results.items.iter().enumerate() {
            if item_row(ui, list, i, item, icons).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// The result's actions, as the extension named them.
pub fn item_shortcuts(item: Option<&Item>) -> Vec<Shortcut> {
    let Some(item) = item else { return vec![] };
    let mut keys = Vec::new();
    if let Some(action) = &item.action {
        keys.push((action.label(), "↩"));
    }
    if let Some(alt) = &item.alt {
        keys.push((alt.label(), "⌘↩"));
    }
    keys
}
