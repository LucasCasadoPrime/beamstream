//! The Beamstream Settings list.

use super::{choices, Choice, LaunchAtLogin, Preferences};
use crate::features::web;
use crate::ui::chrome::Shortcut;
use crate::ui::theme::GRAY_ICON;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const HINT: &str = "Beamstream settings";
pub const ICON: Icon = Icon::Glyph(GRAY_ICON, "⚙");
const HOTKEY_ICON: Icon = Icon::Glyph(Color32::from_rgb(170, 110, 255), "K");
const LOGIN_ICON: Icon = Icon::Glyph(Color32::from_rgb(80, 190, 120), "↑");
const WINDOWS_ICON: Icon = Icon::Glyph(Color32::from_rgb(90, 120, 200), "▣");

/// What the rows show besides the saved preferences.
pub struct State<'a> {
    pub launch_at_login: LaunchAtLogin,
    /// Waiting for the new hotkey to be typed.
    pub recording: bool,
    /// The engine whose new keyword is being typed in the search field, and what was typed so far.
    pub editing_keyword: Option<(usize, &'a str)>,
}

/// The search field's hint while a keyword is being typed.
pub fn keyword_hint(prefs: &Preferences, index: usize) -> String {
    let name = prefs.search_engines.get(index).map_or("", |e| e.name.as_str());
    format!("New keyword for {name}")
}

/// Draws the settings; row indices match `choices`. Returns the clicked row.
pub fn draw(ui: &mut egui::Ui, list: &mut ListState, prefs: &Preferences, state: &State) -> Option<usize> {
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("preferences").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, choice) in choices(prefs).into_iter().enumerate() {
            let resp = match choice {
                Choice::Hotkey => {
                    widgets::section(ui, "Hotkey");
                    let current = if state.recording { "Type the new shortcut…".to_string() } else { prefs.hotkey.label() };
                    widgets::row(ui, list, i, HOTKEY_ICON, "Launcher Hotkey", "Opens Beamstream from any app", &current)
                }
                Choice::LaunchAtLogin => {
                    widgets::section(ui, "Startup");
                    let status = match state.launch_at_login {
                        LaunchAtLogin::On => "On",
                        LaunchAtLogin::Off => "Off",
                        LaunchAtLogin::NeedsApproval => "Waiting for approval",
                        LaunchAtLogin::Unavailable => "Needs Beamstream.app",
                    };
                    widgets::row(ui, list, i, LOGIN_ICON, "Launch at Login", "Start Beamstream when you log in", status)
                }
                Choice::WindowShortcuts => {
                    widgets::section(ui, "Windows");
                    let status = if prefs.window_shortcuts { "On" } else { "Off" };
                    let subtitle = "⌃⌥ arrows for halves, U I J K for quarters, ↩ to maximize, C to center";
                    widgets::row(ui, list, i, WINDOWS_ICON, "Window Shortcuts", subtitle, status)
                }
                Choice::Engine(n) => {
                    if n == 0 {
                        widgets::section(ui, "Web Search  ·  type the keyword, then what to search");
                    }
                    let engine = &prefs.search_engines[n];
                    let keyword = match state.editing_keyword {
                        Some((editing, typed)) if editing == n => format!("{typed}…"),
                        _ => engine.keyword.clone(),
                    };
                    widgets::row(ui, list, i, web::view::ICON, &engine.name, engine.site(), &keyword)
                }
                Choice::EditEngines => {
                    widgets::row(ui, list, i, ICON, "Add or Remove Search Engines", "Edit preferences.json", "")
                }
            };
            if resp.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn shortcuts(choice: Option<Choice>, recording: bool, editing_keyword: bool) -> Vec<Shortcut> {
    match choice {
        _ if recording => vec![("Cancel".into(), "esc")],
        _ if editing_keyword => vec![("Save Keyword".into(), "↩"), ("Cancel".into(), "esc")],
        Some(Choice::Hotkey) => vec![("Change Hotkey".into(), "↩")],
        Some(Choice::LaunchAtLogin | Choice::WindowShortcuts) => vec![("Turn On or Off".into(), "↩")],
        Some(Choice::Engine(_)) => vec![("Change Keyword".into(), "↩")],
        Some(Choice::EditEngines) => vec![("Open in Text Editor".into(), "↩")],
        None => vec![],
    }
}
