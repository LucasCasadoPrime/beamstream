//! Uses the system's own fonts when present (with symbol coverage for ⌘ ⌥ ⇧ ↩).

use eframe::egui::{self, FontFamily};
use std::sync::Arc;

pub fn setup(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates = [
        ("system", "/System/Library/Fonts/SFNS.ttf", true),
        ("symbols", "/System/Library/Fonts/Apple Symbols.ttf", false),
        ("unicode", "/System/Library/Fonts/Supplemental/Arial Unicode.ttf", false),
    ];
    let mut front = 0;
    for (name, path, primary) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
            let fam = fonts.families.entry(FontFamily::Proportional).or_default();
            if primary {
                fam.insert(front, name.to_owned());
                front += 1;
            } else {
                fam.push(name.to_owned());
            }
            fonts.families.entry(FontFamily::Monospace).or_default().push(name.to_owned());
        }
    }
    ctx.set_fonts(fonts);
}
