//! The window's fixed parts around a view: the search header and the footer bar.

use super::theme::{self, ACCENT, BUTTON, FOOTER_BG, FOOTER_H, HEADER_H, KEYCAP, SELECTED, SUBTEXT, TEXT};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, CornerRadius, FontId, Layout, Rect, RichText, Sense, UiBuilder,
};

/// A footer action: its label and the keys that run it.
pub type Shortcut = (String, &'static str);

/// What the left of the footer shows.
pub enum Status {
    /// Needs attention (a confirmation, a problem).
    Alert(String),
    /// A passing message.
    Message(String),
    /// Where we are.
    Info(String),
}

/// Splits the window into header, body and footer.
pub fn layout(full: Rect) -> (Rect, Rect, Rect) {
    let header = Rect::from_min_size(full.min, vec2(full.width(), HEADER_H));
    let footer = Rect::from_min_max(pos2(full.min.x, full.max.y - FOOTER_H), full.max);
    let body = Rect::from_min_max(pos2(full.min.x, header.max.y + 1.0), pos2(full.max.x, footer.min.y));
    (header, body, footer)
}

/// Draws the back button (when `back`) and the search field, its text hidden when `secret`.
/// Returns true when back was clicked.
pub fn header(ui: &mut egui::Ui, rect: Rect, back: bool, query: &mut String, hint: &str, focus: bool, secret: bool) -> bool {
    let mut x = rect.min.x + 18.0;
    let mut back_clicked = false;
    if back {
        let button = Rect::from_center_size(pos2(x + 12.0, rect.center().y), vec2(26.0, 26.0));
        let resp = ui.interact(button, ui.id().with("back"), Sense::click());
        let fill = if resp.hovered() { SELECTED } else { BUTTON };
        ui.painter().rect_filled(button, CornerRadius::same(6), fill);
        ui.painter().text(button.center(), Align2::CENTER_CENTER, "←", FontId::proportional(14.0), TEXT);
        back_clicked = resp.clicked();
        x += 36.0;
    }
    let field = Rect::from_min_max(pos2(x, rect.min.y + 14.0), pos2(rect.max.x - 18.0, rect.max.y - 14.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(field).layout(Layout::left_to_right(Align::Center)));
    let edit = egui::TextEdit::singleline(query)
        .frame(false)
        .font(FontId::proportional(18.0))
        .text_color(TEXT)
        .hint_text(RichText::new(hint).color(SUBTEXT).size(18.0))
        .password(secret)
        .desired_width(field.width());
    let resp = child.add(edit);
    if focus && !resp.has_focus() {
        resp.request_focus();
    }
    ui.painter().hline(rect.x_range(), rect.max.y, theme::separator());
    back_clicked
}

/// Draws the status on the left and the shortcuts on the right, the first one highlighted.
pub fn footer(ui: &mut egui::Ui, rect: Rect, status: &Status, shortcuts: &[Shortcut]) {
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius { nw: 0, ne: 0, sw: 12, se: 12 }, FOOTER_BG);
    p.hline(rect.x_range(), rect.min.y, theme::separator());

    let (text, color) = match status {
        Status::Alert(t) => (t, ACCENT),
        Status::Message(t) => (t, TEXT),
        Status::Info(t) => (t, SUBTEXT),
    };
    let logo = Rect::from_center_size(pos2(rect.min.x + 24.0, rect.center().y), vec2(16.0, 16.0));
    p.rect_filled(logo, CornerRadius::same(4), ACCENT);
    p.text(pos2(logo.max.x + 10.0, rect.center().y), Align2::LEFT_CENTER, text, FontId::proportional(12.5), color);

    let mut x = rect.max.x - 16.0;
    for (k, (label, keys)) in shortcuts.iter().enumerate().rev() {
        let kg = p.layout_no_wrap(keys.to_string(), FontId::proportional(11.5), SUBTEXT);
        let kw = kg.size().x + 10.0;
        let key_rect = Rect::from_min_size(pos2(x - kw, rect.center().y - 10.0), vec2(kw, 20.0));
        p.rect_filled(key_rect, CornerRadius::same(4), KEYCAP);
        p.galley(pos2(key_rect.min.x + 5.0, rect.center().y - kg.size().y / 2.0), kg, SUBTEXT);
        x = key_rect.min.x - 6.0;
        let color: Color32 = if k == 0 { TEXT } else { SUBTEXT };
        let lg = p.layout_no_wrap(label.clone(), FontId::proportional(12.5), color);
        x -= lg.size().x;
        p.galley(pos2(x, rect.center().y - lg.size().y / 2.0), lg, color);
        x -= 14.0;
        if k > 0 {
            p.vline(x + 7.0, (rect.center().y - 7.0)..=(rect.center().y + 7.0), theme::separator());
        }
    }
}
