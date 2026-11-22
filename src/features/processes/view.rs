//! Process rows, in the root list and in the Running Processes view.

use super::Process;
use crate::features::apps::icons::Icons;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const HINT: &str = "Search running apps and processes...";
pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(220, 80, 80), "×");
const PROCESS_ICON: Icon = Icon::Glyph(Color32::from_rgb(90, 90, 96), "P");

pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, process: &Process, icons: &mut Icons) -> egui::Response {
    let icon = match &process.app {
        Some(bundle) => icons.get(ui.ctx(), bundle).map(Icon::Image).unwrap_or(PROCESS_ICON),
        None => PROCESS_ICON,
    };
    widgets::row(ui, list, index, icon, &process.name, &process.usage(), &format!("PID {}", process.pid))
}

/// The view: apps first, then the other processes, the busiest first.
pub fn draw(ui: &mut egui::Ui, list: &mut ListState, processes: &[Process], icons: &mut Icons) -> Option<usize> {
    if processes.is_empty() {
        widgets::empty(ui, "No matching process");
        return None;
    }
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("processes").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut last_section = "";
        for (i, process) in processes.iter().enumerate() {
            let section = if process.app.is_some() { "Applications" } else { "Processes" };
            if section != last_section {
                widgets::section(ui, section);
                last_section = section;
            }
            if row(ui, list, i, process, icons).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn shortcuts(selected: bool) -> Vec<Shortcut> {
    if selected {
        vec![("Quit".into(), "↩"), ("Force Quit".into(), "⌘↩")]
    } else {
        vec![]
    }
}
