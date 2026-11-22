//! Snippets: the list on the left, the selected one's text on the right; and their root rows.

use super::Snippet;
use crate::text::one_line;
use crate::ui::chrome::Shortcut;
use crate::ui::theme::{self, TEXT};
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, pos2, vec2, Align, Color32, FontId, Layout, Rect, RichText, UiBuilder};

pub const HINT: &str = "Search snippets...";
pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(230, 160, 60), "¶");

pub fn root_row(ui: &mut egui::Ui, list: &mut ListState, index: usize, snippet: &Snippet) -> egui::Response {
    widgets::row(ui, list, index, ICON, &snippet.name, &one_line(&snippet.text, 60), "Snippet")
}

/// Draws the snippets and the selected one's text. Returns the clicked row.
pub fn draw(ui: &mut egui::Ui, list: &mut ListState, items: &[Snippet], filtering: bool) -> Option<usize> {
    let rect = ui.max_rect();
    if items.is_empty() {
        let msg = if filtering {
            "No matching snippets"
        } else {
            "No snippets yet — ⌘N saves the clipboard as one, ⌘S saves a clipboard history entry"
        };
        widgets::empty(ui, msg);
        return None;
    }
    let split = rect.min.x + (rect.width() * 0.40).round();
    let list_rect = Rect::from_min_max(rect.min, pos2(split, rect.max.y));
    let text_rect = Rect::from_min_max(pos2(split + 17.0, rect.min.y + 12.0), rect.max - vec2(16.0, 12.0));
    ui.painter().vline(split, rect.y_range(), theme::separator());

    let mut clicked = None;
    let mut list_ui = ui.new_child(UiBuilder::new().max_rect(list_rect).layout(Layout::top_down(Align::Min)));
    egui::ScrollArea::vertical().id_salt("snippets").auto_shrink([false, false]).show(&mut list_ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        widgets::section(ui, "Snippets");
        for (i, s) in items.iter().enumerate() {
            if widgets::row(ui, list, i, ICON, &one_line(&s.name, 30), "", "").clicked() {
                clicked = Some(i);
            }
        }
    });

    if let Some(s) = items.get(list.selected) {
        let mut text_ui = ui.new_child(UiBuilder::new().max_rect(text_rect).layout(Layout::top_down(Align::Min)));
        egui::ScrollArea::vertical().id_salt(("snippet", list.selected)).auto_shrink([false, false]).show(&mut text_ui, |ui| {
            ui.add(egui::Label::new(RichText::new(&s.text).font(FontId::monospace(12.5)).color(TEXT)).wrap());
        });
    }
    clicked
}

pub fn shortcuts(target: &str, has_selection: bool) -> Vec<Shortcut> {
    let mut keys = Vec::new();
    if has_selection {
        keys.push((format!("Paste to {target}"), "↩"));
        keys.push(("Copy".into(), "⌘↩"));
    }
    keys.push(("New from Clipboard".into(), "⌘N"));
    keys.push(("Edit File".into(), "⌘E"));
    if has_selection {
        keys.push(("Delete".into(), "⌃X"));
    }
    keys
}

/// For a snippet in the root list.
pub fn root_shortcuts(target: &str) -> Vec<Shortcut> {
    vec![(format!("Paste to {target}"), "↩"), ("Copy".into(), "⌘↩")]
}
