//! The Beamstream Settings list.

use super::{Choice, LaunchAtLogin, Preferences, CHOICES};
use crate::ui::chrome::Shortcut;
use crate::ui::theme::GRAY_ICON;
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, Color32};

pub const HINT: &str = "Beamstream settings";
pub const ICON: Icon = Icon::Glyph(GRAY_ICON, "⚙");
const HOTKEY_ICON: Icon = Icon::Glyph(Color32::from_rgb(170, 110, 255), "K");
const LOGIN_ICON: Icon = Icon::Glyph(Color32::from_rgb(80, 190, 120), "↑");

/// What the rows show besides the saved preferences.
pub struct State {
    pub launch_at_login: LaunchAtLogin,
    /// Waiting for the new hotkey to be typed.
    pub recording: bool,
}

/// Draws the settings; row indices match `CHOICES`. Returns the clicked row.
pub fn draw(ui: &mut egui::Ui, list: &mut ListState, prefs: &Preferences, state: &State) -> Option<usize> {
    let mut clicked = None;
    egui::ScrollArea::vertical().id_salt("preferences").auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, choice) in CHOICES.iter().enumerate() {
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
            };
            if resp.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

pub fn shortcuts(choice: Option<Choice>, recording: bool) -> Vec<Shortcut> {
    match choice {
        _ if recording => vec![("Cancel".into(), "esc")],
        Some(Choice::Hotkey) => vec![("Change Hotkey".into(), "↩")],
        Some(Choice::LaunchAtLogin) => vec![("Turn On or Off".into(), "↩")],
        None => vec![],
    }
}
