//! The clipboard settings list: one choice per row, the current ones checked.

use super::settings::{Settings, KEEP_OPTIONS, PRIMARY_ACTIONS};
use crate::ui::chrome::Shortcut;
use crate::ui::theme::{ACCENT, GRAY_ICON};
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui;

pub const HINT: &str = "Clipboard settings";
const KEEP_ICON: Icon = Icon::Glyph(GRAY_ICON, "⏱");
const ACTION_ICON: Icon = Icon::Glyph(ACCENT, "↩");
const CHECKED: &str = "✓ Selected";

/// Draws the choices; row indices match `settings::choose`. Returns the clicked row.
pub fn draw(ui: &mut egui::Ui, list: &mut ListState, settings: &Settings) -> Option<usize> {
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("settings").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        widgets::section(ui, "Keep History For");
        for (i, k) in KEEP_OPTIONS.iter().enumerate() {
            let mark = if settings.keep_history == *k { CHECKED } else { "" };
            if widgets::row(ui, list, i, KEEP_ICON, k.label(), "", mark).clicked() {
                clicked = Some(i);
            }
        }
        widgets::section(ui, "Primary Action");
        for (j, a) in PRIMARY_ACTIONS.iter().enumerate() {
            let i = KEEP_OPTIONS.len() + j;
            let mark = if settings.primary_action == *a { CHECKED } else { "" };
            if widgets::row(ui, list, i, ACTION_ICON, a.label(), "", mark).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn shortcuts() -> Vec<Shortcut> {
    vec![("Choose".into(), "↩")]
}
