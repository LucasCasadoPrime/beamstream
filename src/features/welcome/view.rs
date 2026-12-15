//! The welcome tour's pages, drawn over the search header and list. Returns what was clicked.

use super::{Step, EXAMPLES, STEPS};
use crate::features::{calculator, emoji, extensions, files, snippets, windows};
use crate::ui::chrome::Shortcut;
use crate::ui::theme::{ACCENT, BUTTON, KEYCAP, SELECTED, SUBTEXT, TEXT};
use crate::ui::widgets::{self, Icon};
use eframe::egui::{self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, Sense, Stroke};

const CLIPBOARD_ICON: Icon = Icon::Glyph(ACCENT, "C");
const APPS_ICON: Icon = Icon::Glyph(Color32::from_rgb(110, 110, 230), "A");
const GOOD: Color32 = Color32::from_rgb(80, 190, 120);
/// The surface of cards and notes, a little lighter than the window.
const CARD: Color32 = Color32::from_rgb(38, 38, 42);
const MARGIN: f32 = 44.0;

/// What the pages show besides the step.
pub struct State {
    pub step: usize,
    /// The launcher hotkey, as "⌘ Space".
    pub hotkey: String,
    /// Waiting for the new hotkey to be typed.
    pub recording: bool,
    /// ⌘Space is still Spotlight's, so ⌥Space opens Beamstream meanwhile.
    pub spotlight_conflict: bool,
    pub accessibility: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Click {
    Next,
    Back,
    Step(usize),
    ChangeHotkey,
    SpotlightSettings,
    AllowAccessibility,
    Finish,
}

pub fn draw(ui: &mut egui::Ui, rect: Rect, state: &State) -> Option<Click> {
    let mut clicked = None;
    let content = Rect::from_min_max(pos2(rect.min.x + MARGIN, rect.min.y + 34.0), pos2(rect.max.x - MARGIN, rect.max.y));
    match STEPS[state.step] {
        Step::Hello => hello(ui, content, &mut clicked),
        Step::Setup => setup(ui, content, state, &mut clicked),
        Step::Tour => tour(ui, content, &mut clicked),
    }
    dots(ui, rect, state.step, &mut clicked);
    clicked
}

fn hello(ui: &mut egui::Ui, r: Rect, clicked: &mut Option<Click>) {
    let p = ui.painter().clone();
    let logo = Rect::from_center_size(pos2(r.center().x, r.min.y + 26.0), vec2(52.0, 52.0));
    p.rect_filled(logo, CornerRadius::same(13), ACCENT);
    p.text(logo.center(), Align2::CENTER_CENTER, "B", FontId::proportional(28.0), Color32::WHITE);
    let mut y = title(&p, r, logo.max.y + 18.0, "Welcome to Beamstream");
    y = paragraph(
        &p,
        r,
        y + 10.0,
        "One search field for your whole Mac. Open apps and files, find what you copied, paste snippets, \
         calculate, arrange windows, and add your own extensions, all without leaving the keyboard.",
    );

    let chips: [(Icon, &str); 8] = [
        (APPS_ICON, "Apps"),
        (files::view::ICON, "Files"),
        (CLIPBOARD_ICON, "Clipboard"),
        (snippets::view::ICON, "Snippets"),
        (calculator::view::ICON, "Calculator"),
        (windows::view::ICON, "Windows"),
        (emoji::view::ICON, "Emoji"),
        (extensions::view::FOLDER_ICON, "Extensions"),
    ];
    let (cols, chip_w, chip_h, gap) = (4, 128.0, 36.0, 10.0);
    let row_w = cols as f32 * chip_w + (cols - 1) as f32 * gap;
    for (i, (icon, label)) in chips.iter().enumerate() {
        let (col, row) = ((i % cols) as f32, (i / cols) as f32);
        let min = pos2(r.center().x - row_w / 2.0 + col * (chip_w + gap), y + 24.0 + row * (chip_h + gap));
        let chip = Rect::from_min_size(min, vec2(chip_w, chip_h));
        p.rect_filled(chip, CornerRadius::same(8), CARD);
        widgets::paint_icon(&p, Rect::from_center_size(pos2(chip.min.x + 20.0, chip.center().y), vec2(20.0, 20.0)), *icon);
        p.text(pos2(chip.min.x + 38.0, chip.center().y), Align2::LEFT_CENTER, *label, FontId::proportional(13.5), TEXT);
    }
    let button_y = y + 24.0 + 2.0 * chip_h + gap + 26.0;
    if button(ui, Rect::from_center_size(pos2(r.center().x, button_y + 17.0), vec2(180.0, 34.0)), "Get Started", true) {
        *clicked = Some(Click::Next);
    }
}

fn setup(ui: &mut egui::Ui, r: Rect, state: &State, clicked: &mut Option<Click>) {
    let p = ui.painter().clone();
    let mut y = title(&p, r, r.min.y + 4.0, "Open it from any app");
    y = paragraph(&p, r, y + 8.0, "Press the hotkey anywhere to open Beamstream, and again or esc to hide it.");

    // The hotkey as big keys, or a prompt while a new one is typed.
    let keys: Vec<String> = if state.recording { vec!["Type a shortcut…".into()] } else { split_keys(&state.hotkey) };
    let font = FontId::proportional(22.0);
    let widths: Vec<f32> = keys.iter().map(|k| p.layout_no_wrap(k.clone(), font.clone(), TEXT).size().x.max(26.0) + 28.0).collect();
    let total = widths.iter().sum::<f32>() + 10.0 * (keys.len() as f32 - 1.0);
    let mut x = r.center().x - total / 2.0;
    let key_y = y + 20.0;
    for (k, w) in keys.iter().zip(&widths) {
        let cap = Rect::from_min_size(pos2(x, key_y), vec2(*w, 52.0));
        p.rect_filled(cap, CornerRadius::same(10), KEYCAP);
        p.rect_stroke(cap, CornerRadius::same(10), Stroke::new(1.0_f32, SELECTED), egui::StrokeKind::Inside);
        let color = if state.recording { ACCENT } else { TEXT };
        p.text(cap.center(), Align2::CENTER_CENTER, k, font.clone(), color);
        x += w + 10.0;
    }
    let change = Rect::from_center_size(pos2(r.center().x, key_y + 52.0 + 26.0), vec2(170.0, 30.0));
    if !state.recording && button(ui, change, "Change Shortcut", false) {
        *clicked = Some(Click::ChangeHotkey);
    }

    // Notes: Spotlight's hotkey, then Accessibility.
    let mut note_y = change.max.y + 18.0;
    if state.spotlight_conflict {
        let text = "⌘ Space opens Spotlight until its shortcut is turned off. Meanwhile, ⌥ Space opens Beamstream.";
        if note(ui, r, note_y, ACCENT, text, Some("Turn Off in Settings")) {
            *clicked = Some(Click::SpotlightSettings);
        }
        note_y += 58.0;
    }
    if state.accessibility {
        note(ui, r, note_y, GOOD, "Accessibility is allowed: Beamstream can paste, read selected text and arrange windows.", None);
    } else if note(
        ui,
        r,
        note_y,
        ACCENT,
        "Allow Accessibility so Beamstream can paste, read the selected text and arrange windows.",
        Some("Allow Access"),
    ) {
        *clicked = Some(Click::AllowAccessibility);
    }
}

fn tour(ui: &mut egui::Ui, r: Rect, clicked: &mut Option<Click>) {
    let p = ui.painter().clone();
    let mut y = title(&p, r, r.min.y + 4.0, "Try a few things");
    y = paragraph(&p, r, y + 8.0, "Open Beamstream and type. A few to start with:");

    let icons = [calculator::view::ICON, CLIPBOARD_ICON, windows::view::ICON];
    let (gap, card_h) = (14.0, 168.0);
    let card_w = (r.width() - 2.0 * gap) / 3.0;
    for (i, (example, icon)) in EXAMPLES.iter().zip(icons).enumerate() {
        let card = Rect::from_min_size(pos2(r.min.x + i as f32 * (card_w + gap), y + 22.0), vec2(card_w, card_h));
        p.rect_filled(card, CornerRadius::same(10), CARD);
        widgets::paint_icon(&p, Rect::from_min_size(card.min + vec2(16.0, 16.0), vec2(28.0, 28.0)), icon);
        p.text(card.min + vec2(16.0, 58.0), Align2::LEFT_TOP, example.title, FontId::proportional(15.0), TEXT);
        let mut kx = card.min.x + 16.0;
        for key in example.keys {
            let g = p.layout_no_wrap(key.to_string(), FontId::monospace(12.5), TEXT);
            let cap = Rect::from_min_size(pos2(kx, card.min.y + 86.0), vec2(g.size().x + 14.0, 24.0));
            p.rect_filled(cap, CornerRadius::same(5), KEYCAP);
            p.galley(pos2(cap.min.x + 7.0, cap.center().y - g.size().y / 2.0), g, TEXT);
            kx = cap.max.x + 6.0;
        }
        let g = p.layout(example.result.to_string(), FontId::proportional(12.5), SUBTEXT, card_w - 32.0);
        p.galley(card.min + vec2(16.0, 122.0), g, SUBTEXT);
    }
    let start = Rect::from_center_size(pos2(r.center().x, y + 22.0 + card_h + 38.0), vec2(220.0, 34.0));
    if button(ui, start, "Start Using Beamstream", true) {
        *clicked = Some(Click::Finish);
    }
}

/// One dot per step at the bottom; the current one filled. Clicking a dot goes there.
fn dots(ui: &mut egui::Ui, rect: Rect, step: usize, clicked: &mut Option<Click>) {
    let y = rect.max.y - 16.0;
    for i in 0..STEPS.len() {
        let center = pos2(rect.center().x + (i as f32 - 1.0) * 16.0, y);
        let resp = ui.interact(Rect::from_center_size(center, vec2(14.0, 14.0)), ui.id().with(("dot", i)), Sense::click());
        let color = if i == step { TEXT } else { SELECTED };
        ui.painter().circle_filled(center, 3.5, color);
        if resp.clicked() {
            *clicked = Some(Click::Step(i));
        }
    }
}

fn title(p: &egui::Painter, r: Rect, y: f32, text: &str) -> f32 {
    let g = p.layout_no_wrap(text.to_string(), FontId::proportional(26.0), TEXT);
    let h = g.size().y;
    p.galley(pos2(r.center().x - g.size().x / 2.0, y), g, TEXT);
    y + h
}

/// Centered, wrapped dimmer text. Returns the y below it.
fn paragraph(p: &egui::Painter, r: Rect, y: f32, text: &str) -> f32 {
    let width = r.width().min(560.0);
    let mut job = egui::text::LayoutJob::simple(text.to_string(), FontId::proportional(14.5), SUBTEXT, width);
    job.halign = egui::Align::Center;
    let g = p.layout_job(job);
    let h = g.size().y;
    p.galley(pos2(r.center().x, y), g, SUBTEXT);
    y + h
}

/// A rounded box with a colored edge, a text and an optional button on its right. Returns true when
/// the button was clicked.
fn note(ui: &mut egui::Ui, r: Rect, y: f32, accent: Color32, text: &str, action: Option<&str>) -> bool {
    let p = ui.painter().clone();
    let width = r.width().min(600.0);
    let bx = Rect::from_min_size(pos2(r.center().x - width / 2.0, y), vec2(width, 48.0));
    p.rect_filled(bx, CornerRadius::same(8), CARD);
    p.rect_filled(Rect::from_min_size(bx.min, vec2(4.0, bx.height())), CornerRadius { nw: 8, sw: 8, ne: 0, se: 0 }, accent);
    let button_w = if action.is_some() { 160.0 } else { 0.0 };
    let g = p.layout(text.to_string(), FontId::proportional(12.5), TEXT, bx.width() - 32.0 - button_w);
    p.galley(pos2(bx.min.x + 16.0, bx.center().y - g.size().y / 2.0), g, TEXT);
    match action {
        Some(label) => {
            let b = Rect::from_center_size(pos2(bx.max.x - 12.0 - 70.0, bx.center().y), vec2(140.0, 28.0));
            button(ui, b, label, false)
        }
        None => false,
    }
}

fn button(ui: &mut egui::Ui, rect: Rect, label: &str, primary: bool) -> bool {
    let resp = ui.interact(rect, ui.id().with(("button", label)), Sense::click());
    let fill = match (primary, resp.hovered()) {
        (true, false) => ACCENT,
        (true, true) => ACCENT.gamma_multiply(0.85),
        (false, false) => BUTTON,
        (false, true) => SELECTED,
    };
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), fill);
    p.text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.5), if primary { Color32::WHITE } else { TEXT });
    resp.clicked()
}

/// "⌃⌥ K" as ["⌃", "⌥", "K"]: one key per modifier, then the key.
fn split_keys(label: &str) -> Vec<String> {
    let (mods, key) = label.split_once(' ').unwrap_or(("", label));
    mods.chars().map(String::from).chain(std::iter::once(key.to_string())).collect()
}

pub fn shortcuts(step: usize, recording: bool) -> Vec<Shortcut> {
    if recording {
        return vec![("Cancel".into(), "esc")];
    }
    let mut keys = vec![(if step + 1 == STEPS.len() { "Start" } else { "Continue" }.to_string(), "↩")];
    if step == 1 {
        keys.push(("Change Shortcut".into(), "⌘K"));
    }
    if step > 0 {
        keys.push(("Back".into(), "←"));
    }
    keys.push(("Skip".into(), "esc"));
    keys
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkey_as_keys() {
        assert_eq!(split_keys("⌘ Space"), ["⌘", "Space"]);
        assert_eq!(split_keys("⌃⌥⇧ K"), ["⌃", "⌥", "⇧", "K"]);
    }
}
