//! The clipboard history: entry list on the left, the selected entry on the right.

use super::{details, section, Entry};
use crate::text::one_line;
use crate::ui::chrome::Shortcut;
use crate::ui::theme::{self, ACCENT, FAINT_RULE, SUBTEXT, TEXT};
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, pos2, vec2, Align, Align2, Color32, FontId, Layout, Rect, RichText, Stroke, UiBuilder};

pub const HINT: &str = "Type to filter entries...";
const PINNED_ICON: Icon = Icon::Glyph(ACCENT, "★");
const TEXT_ICON: Icon = Icon::Glyph(Color32::from_rgb(98, 98, 104), "T");

/// Draws the entries and the selected one's details. Returns the clicked row.
pub fn draw(ui: &mut egui::Ui, list: &mut ListState, items: &[Entry], filtering: bool) -> Option<usize> {
    let rect = ui.max_rect();
    if items.is_empty() {
        let msg = if filtering { "No matching entries" } else { "Nothing copied yet — copy some text in any app" };
        widgets::empty(ui, msg);
        return None;
    }
    let split = rect.min.x + (rect.width() * 0.40).round();
    let list_rect = Rect::from_min_max(rect.min, pos2(split, rect.max.y));
    let detail_rect = Rect::from_min_max(pos2(split + 1.0, rect.min.y), rect.max);
    ui.painter().vline(split, rect.y_range(), theme::separator());

    let mut clicked = None;
    let mut list_ui = ui.new_child(UiBuilder::new().max_rect(list_rect).layout(Layout::top_down(Align::Min)));
    egui::ScrollArea::vertical().id_salt("clips").auto_shrink([false, false]).show(&mut list_ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut last_section = "";
        for (i, e) in items.iter().enumerate() {
            let s = section(e);
            if s != last_section {
                widgets::section(ui, s);
                last_section = s;
            }
            let icon = if e.pinned { PINNED_ICON } else { TEXT_ICON };
            if widgets::row(ui, list, i, icon, &one_line(&e.text, 34), "", "").clicked() {
                clicked = Some(i);
            }
        }
    });

    if let Some(e) = items.get(list.selected) {
        draw_detail(ui, detail_rect, e);
    }
    clicked
}

/// The full text, scrollable, above the information rows.
fn draw_detail(ui: &mut egui::Ui, rect: Rect, e: &Entry) {
    let rows = details(e);
    let info_h = rows.len() as f32 * 26.0 + 40.0;
    let text_rect = Rect::from_min_max(rect.min + vec2(16.0, 12.0), pos2(rect.max.x - 16.0, rect.max.y - info_h));
    let mut text_ui = ui.new_child(UiBuilder::new().max_rect(text_rect).layout(Layout::top_down(Align::Min)));
    egui::ScrollArea::vertical().id_salt(("detail", e.id)).auto_shrink([false, false]).show(&mut text_ui, |ui| {
        ui.add(egui::Label::new(RichText::new(&e.text).font(FontId::monospace(12.5)).color(TEXT)).wrap());
    });
    let info_top = rect.max.y - info_h;
    let p = ui.painter();
    p.hline(rect.x_range(), info_top, theme::separator());
    p.text(
        pos2(rect.min.x + 16.0, info_top + 20.0),
        Align2::LEFT_CENTER,
        "Information",
        FontId::proportional(12.5),
        SUBTEXT,
    );
    for (k, (label, value)) in rows.iter().enumerate() {
        let y = info_top + 40.0 + k as f32 * 26.0 + 13.0;
        p.text(pos2(rect.min.x + 16.0, y), Align2::LEFT_CENTER, *label, FontId::proportional(12.5), SUBTEXT);
        p.text(pos2(rect.max.x - 16.0, y), Align2::RIGHT_CENTER, value, FontId::proportional(12.5), TEXT);
        if k + 1 < rows.len() {
            p.hline((rect.min.x + 16.0)..=(rect.max.x - 16.0), y + 13.0, Stroke::new(1.0_f32, FAINT_RULE));
        }
    }
}

/// The primary action (paste or copy, per the settings) comes first on ↩.
pub fn shortcuts(primary_paste: bool, target: &str) -> Vec<Shortcut> {
    let paste = format!("Paste to {target}");
    let copy = "Copy to Clipboard".to_string();
    let (first, second) = if primary_paste { (paste, copy) } else { (copy, paste) };
    vec![(first, "↩"), (second, "⌘↩"), ("Pin".into(), "⇧⌘P"), ("Delete".into(), "⌃X")]
}
