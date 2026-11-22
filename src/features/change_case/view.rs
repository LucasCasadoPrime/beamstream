//! The Change Case list, and its rows in the root search.

use super::{preview, Case, SAMPLE};
use crate::text::one_line;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(88, 150, 255), "Aa");
pub const HINT: &str = "Search case styles...";

/// Draws the case styles with a preview of the selected text. Returns the clicked row.
pub fn draw(ui: &mut egui::Ui, list: &mut ListState, items: &[Case], selection: Option<&str>) -> Option<usize> {
    if items.is_empty() {
        widgets::empty(ui, "No matching case style");
        return None;
    }
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("cases").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        match selection {
            Some(s) => widgets::section(ui, &format!("Selected text: {}", one_line(s, 70))),
            None => widgets::section(ui, "The text selected in the app in front is read when you press ↩"),
        }
        for (i, c) in items.iter().enumerate() {
            let shown = preview(*c, selection.unwrap_or(SAMPLE), 48);
            if widgets::row(ui, list, i, ICON, c.name(), "", &shown).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// A case style in the root search results.
pub fn root_row(
    ui: &mut egui::Ui,
    list: &mut ListState,
    index: usize,
    case: Case,
    selection: Option<&str>,
) -> egui::Response {
    let shown = selection.map(|s| preview(case, s, 40)).unwrap_or_default();
    widgets::row(ui, list, index, ICON, case.name(), &shown, "Change Case")
}

pub fn shortcuts(target: &str) -> Vec<Shortcut> {
    vec![(format!("Paste to {target}"), "↩"), ("Copy".into(), "⌘↩")]
}

/// In the root search, a case pastes into the app in front.
pub fn root_shortcuts() -> Vec<Shortcut> {
    vec![("Paste".into(), "↩"), ("Copy".into(), "⌘↩")]
}
