//! Extension Store rows: each extension in the catalog, and whether it is installed.

use super::{Row, State};
use crate::features::apps::icons::Icons;
use crate::features::extensions::view::icon;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const HINT: &str = "Search extensions...";
pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(150, 100, 230), "E");

/// What the store shows besides its rows.
pub struct Status<'a> {
    pub loading: bool,
    pub error: Option<&'a str>,
    pub searching: bool,
}

pub fn draw(ui: &mut egui::Ui, list: &mut ListState, rows: &[Row], status: &Status, icons: &mut Icons) -> Option<usize> {
    if rows.is_empty() {
        let message = match (status.error, status.loading, status.searching) {
            (_, true, _) => "Loading the catalog…".to_string(),
            (Some(e), _, false) => format!("Could not read the catalog: {e}"),
            (_, _, true) => "No matching extension".to_string(),
            _ => "No extensions in the catalog yet".to_string(),
        };
        widgets::empty(ui, &message);
        return None;
    }
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("store").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        widgets::section(ui, "Extensions on GitHub");
        for (i, row) in rows.iter().enumerate() {
            let l = &row.listing;
            let accessory = match row.state {
                State::Installing => "Installing…",
                State::Installed => "Installed",
                State::Available => l.author.as_str(),
            };
            let tile = icon(ui, icons, l.icon.as_deref());
            if widgets::row(ui, list, i, tile, &l.name, &l.description, accessory).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn shortcuts(row: Option<&Row>) -> Vec<Shortcut> {
    let Some(row) = row else { return vec![] };
    let mut keys = match row.state {
        State::Available => vec![("Install".into(), "↩")],
        State::Installed => vec![("Update".into(), "↩"), ("Uninstall".into(), "⌃X")],
        State::Installing => vec![],
    };
    keys.push(("View on GitHub".into(), "⌘↩"));
    keys
}
