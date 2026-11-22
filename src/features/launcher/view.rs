//! The root list, grouped into Calculator, Commands (or Results) and Change Case.

use super::{Command, RootItem};
use crate::features::{calculator, change_case};
use crate::ui::chrome::Shortcut;
use crate::ui::theme::{ACCENT, GRAY_ICON};
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const HINT: &str = "Search for commands...";

fn icon(c: Command) -> Icon {
    match c {
        Command::ClipboardHistory => (ACCENT, "C"),
        Command::ChangeCase => change_case::view::ICON,
        Command::ClipboardSettings => (GRAY_ICON, "S"),
        Command::HotkeySetup => (Color32::from_rgb(170, 110, 255), "K"),
        Command::Accessibility => (Color32::from_rgb(255, 176, 50), "!"),
        Command::Quit => (Color32::from_rgb(90, 90, 96), "Q"),
    }
}

/// Draws the root items. `answer` is the calculator's result for `query`, if any.
/// Returns the clicked row.
pub fn draw(
    ui: &mut egui::Ui,
    list: &mut ListState,
    items: &[RootItem],
    query: &str,
    answer: Option<&str>,
    selection: Option<&str>,
) -> Option<usize> {
    if items.is_empty() {
        widgets::empty(ui, "No results");
        return None;
    }
    let expression = query.trim();
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("root").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut last_section = "";
        for (i, item) in items.iter().enumerate() {
            let section = match item {
                RootItem::Calc => "Calculator",
                RootItem::Command(_) if expression.is_empty() => "Commands",
                RootItem::Command(_) => "Results",
                RootItem::Case(_) => "Change Case",
            };
            if section != last_section {
                widgets::section(ui, section);
                last_section = section;
            }
            let resp = match *item {
                RootItem::Calc => calculator::view::row(ui, list, i, answer.unwrap_or_default(), expression),
                RootItem::Command(c) => widgets::row(ui, list, i, icon(c), c.title(), c.subtitle(), "Command"),
                RootItem::Case(c) => change_case::view::root_row(ui, list, i, c, selection),
            };
            if resp.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn shortcuts(item: Option<&RootItem>, target: &str) -> Vec<Shortcut> {
    match item {
        Some(RootItem::Calc) => calculator::view::shortcuts(target),
        Some(RootItem::Case(_)) => change_case::view::root_shortcuts(),
        Some(RootItem::Command(_)) => vec![("Open Command".into(), "↩")],
        None => vec![],
    }
}
