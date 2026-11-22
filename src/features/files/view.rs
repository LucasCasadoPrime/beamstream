//! File rows, in the root list and in the Search Files view.

use super::File;
use crate::features::apps::icons::Icons;
use crate::ui::chrome::Shortcut;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const HINT: &str = "Search files and folders...";
pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(70, 150, 230), "F");
const LOADING_ICON: Icon = Icon::Glyph(Color32::TRANSPARENT, "");

/// Folders, and files of one type, share an icon; bundles have their own.
fn icon(ui: &egui::Ui, icons: &mut Icons, file: &File) -> Icon {
    let key = match file.path.extension().and_then(|e| e.to_str()) {
        _ if file.is_package() => file.path.to_string_lossy().into_owned(),
        _ if file.is_dir => "folder".to_string(),
        Some(ext) => format!("type:{}", ext.to_lowercase()),
        None => "type:".to_string(),
    };
    icons.get_shared(ui.ctx(), &key, &file.path).map(Icon::Image).unwrap_or(LOADING_ICON)
}

pub fn row(ui: &mut egui::Ui, list: &mut ListState, index: usize, file: &File, icons: &mut Icons) -> egui::Response {
    let icon = icon(ui, icons, file);
    let kind = if file.is_dir && !file.is_package() { "Folder" } else { "File" };
    widgets::row(ui, list, index, icon, &file.name, &file.folder(), kind)
}

/// The Search Files view: the matches, or the recent files before anything is typed.
pub fn draw(ui: &mut egui::Ui, list: &mut ListState, files: &[File], searching: bool, indexing: bool, icons: &mut Icons) -> Option<usize> {
    if files.is_empty() {
        widgets::empty(ui, if indexing { "Indexing your files…" } else { "No files found" });
        return None;
    }
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("files").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        widgets::section(ui, if searching { "Files" } else { "Recent Files" });
        for (i, file) in files.iter().enumerate() {
            if row(ui, list, i, file, icons).clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn shortcuts(file: Option<&File>) -> Vec<Shortcut> {
    match file {
        Some(_) => vec![("Open".into(), "↩"), ("Show in Finder".into(), "⌘↩")],
        None => vec![],
    }
}
