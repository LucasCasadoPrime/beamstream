//! List building blocks shared by every view: section titles, rows and empty states.

use super::theme::{HOVERED, ROW_H, SELECTED, SUBTEXT, TEXT};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Sense};

#[derive(Clone, Copy)]
pub enum Icon {
    /// A colored square with a glyph on it.
    Glyph(Color32, &'static str),
    /// A picture, such as an app icon.
    Image(egui::TextureId),
}

/// Which row of the current list is selected, and whether to scroll it into view.
#[derive(Default)]
pub struct ListState {
    pub selected: usize,
    pub scroll_to_selected: bool,
}

impl ListState {
    /// Back at the first row, scrolled into view.
    pub fn top() -> ListState {
        ListState { selected: 0, scroll_to_selected: true }
    }

    pub fn select_previous(&mut self, count: usize) {
        if count > 0 {
            self.selected = if self.selected == 0 { count - 1 } else { self.selected - 1 };
            self.scroll_to_selected = true;
        }
    }

    pub fn select_next(&mut self, count: usize) {
        if count > 0 {
            self.selected = (self.selected + 1) % count;
            self.scroll_to_selected = true;
        }
    }

    pub fn clamp(&mut self, count: usize) {
        self.selected = self.selected.min(count.saturating_sub(1));
    }
}

pub fn section(ui: &mut egui::Ui, title: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    ui.painter().text(
        pos2(rect.min.x + 16.0, rect.max.y - 8.0),
        Align2::LEFT_BOTTOM,
        title,
        FontId::proportional(12.0),
        SUBTEXT,
    );
}

/// One list row: icon, title, a dimmer subtitle after it and an accessory on the right.
/// Hovering with a moving pointer selects it.
pub fn row(
    ui: &mut egui::Ui,
    list: &mut ListState,
    index: usize,
    icon: Icon,
    title: &str,
    subtitle: &str,
    accessory: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    let selected = index == list.selected;
    let p = ui.painter();
    let inner = rect.shrink2(vec2(8.0, 1.0));
    if selected {
        p.rect_filled(inner, CornerRadius::same(8), SELECTED);
    } else if resp.hovered() {
        p.rect_filled(inner, CornerRadius::same(8), HOVERED);
    }
    let icon_center = pos2(inner.min.x + 20.0, inner.center().y);
    let icon_rect = Rect::from_center_size(icon_center, vec2(20.0, 20.0));
    paint_icon(p, icon_rect, icon);

    let accessory_w = if accessory.is_empty() {
        0.0
    } else {
        let g = p.layout_no_wrap(accessory.to_string(), FontId::proportional(12.5), SUBTEXT);
        let w = g.size().x;
        p.galley(pos2(inner.max.x - 12.0 - w, inner.center().y - g.size().y / 2.0), g, SUBTEXT);
        w + 24.0
    };
    let text_x = icon_rect.max.x + 12.0;
    let clip = Rect::from_min_max(pos2(text_x, inner.min.y), pos2(inner.max.x - accessory_w, inner.max.y));
    let cp = p.with_clip_rect(clip);
    let tg = cp.layout_no_wrap(title.to_string(), FontId::proportional(14.0), TEXT);
    let tw = tg.size().x;
    cp.galley(pos2(text_x, inner.center().y - tg.size().y / 2.0), tg, TEXT);
    if !subtitle.is_empty() {
        let sg = cp.layout_no_wrap(subtitle.to_string(), FontId::proportional(13.0), SUBTEXT);
        cp.galley(pos2(text_x + tw + 10.0, inner.center().y - sg.size().y / 2.0), sg, SUBTEXT);
    }
    if selected && list.scroll_to_selected {
        resp.scroll_to_me(None);
    }
    if resp.hovered() && ui.input(|i| i.pointer.delta().length() > 0.0) {
        list.selected = index;
    }
    resp
}

/// Draws an icon filling `rect`: a rounded tile with its glyph, or a picture.
pub fn paint_icon(p: &egui::Painter, rect: Rect, icon: Icon) {
    match icon {
        Icon::Glyph(color, glyph) => {
            p.rect_filled(rect, CornerRadius::same((rect.width() / 4.0) as u8), color);
            let font = FontId::proportional(rect.height() * 0.525);
            p.text(rect.center(), Align2::CENTER_CENTER, glyph, font, Color32::WHITE);
        }
        Icon::Image(texture) => {
            // App icons carry their own margin, so they are drawn a little larger.
            let image_rect = Rect::from_center_size(rect.center(), rect.size() * 1.2);
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            p.image(texture, image_rect, uv, Color32::WHITE);
        }
    }
}

/// A centered message when a list has nothing to show.
pub fn empty(ui: &mut egui::Ui, text: &str) {
    let rect = ui.max_rect();
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(14.0), SUBTEXT);
}
