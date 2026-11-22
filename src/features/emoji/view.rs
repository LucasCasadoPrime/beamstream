//! Emoji and symbol rows, in the root list and in the Emoji & Symbols view.

use super::Glyph;
use crate::features::apps::icons::Icons;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const HINT: &str = "Search emoji and symbols...";
pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(250, 190, 40), "☺");
const SYMBOL_BACKGROUND: Color32 = Color32::from_rgb(70, 70, 76);

/// Emoji are drawn in color by the system; symbols as text on a gray tile.
fn icon(ui: &egui::Ui, icons: &mut Icons, glyph: &Glyph) -> Icon {
    if !glyph.is_emoji {
        return Icon::Glyph(SYMBOL_BACKGROUND, glyph.text);
    }
    icons.get_text(ui.ctx(), glyph.text).map(Icon::Image).unwrap_or(Icon::Glyph(Color32::TRANSPARENT, glyph.text))
}

pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, glyph: &Glyph, icons: &mut Icons) -> egui::Response {
    let icon = icon(ui, icons, glyph);
    // Composed emoji show as empty boxes in the interface font, so emoji show their shortcode instead.
    let (subtitle, kind) = match glyph.shortcode {
        _ if !glyph.is_emoji => (glyph.text.to_string(), "Symbol"),
        Some(code) => (format!(":{code}:"), "Emoji"),
        None => (String::new(), "Emoji"),
    };
    widgets::row(ui, list, index, icon, glyph.name, &subtitle, kind)
}

pub fn draw(ui: &mut egui::Ui, list: &mut ListState, glyphs: &[Glyph], icons: &mut Icons) -> Option<usize> {
    if glyphs.is_empty() {
        widgets::empty(ui, "No emoji or symbol found");
        return None;
    }
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("emoji").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        widgets::section(ui, "Emoji & Symbols");
        for (i, glyph) in glyphs.iter().enumerate() {
            if row(ui, list, i, glyph, icons).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn shortcuts(target: &str) -> Vec<Shortcut> {
    vec![(format!("Paste to {target}"), "↩"), ("Copy".into(), "⌘↩")]
}
