//! Beamstream Settings: the launcher hotkey and opening at login.

mod hotkey;
pub mod view;

pub use hotkey::Hotkey;

use super::web::{self, Engine};
use crate::storage;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

const FILE: &str = "preferences.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub hotkey: Hotkey,
    /// The welcome tour was finished or skipped.
    pub welcomed: bool,
    /// ⌃⌥ arrows and letters arrange the window in front.
    pub window_shortcuts: bool,
    /// Searched by typing their keyword first; added or removed by editing preferences.json.
    pub search_engines: Vec<Engine>,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            hotkey: Hotkey::command_space(),
            welcomed: false,
            window_shortcuts: true,
            search_engines: web::default_engines(),
        }
    }
}

impl Preferences {
    pub fn load() -> Preferences {
        Preferences::read().unwrap_or_default()
    }

    /// The saved preferences; None when there are none yet or the file can't be parsed.
    pub fn read() -> Option<Preferences> {
        storage::dir().and_then(|d| storage::read(&d, FILE))
    }

    /// The saved file, opened in a text editor to add or remove search engines.
    pub fn path() -> Option<PathBuf> {
        storage::dir().map(|d| d.join(FILE))
    }

    pub fn save(&self) {
        if let Some(dir) = storage::dir() {
            storage::write(&dir, FILE, self, true);
        }
    }

    /// The shortcuts to register. ⌘Space is Spotlight's by default, so it comes with ⌥Space as a backup.
    pub fn launcher_hotkeys(&self) -> Vec<Hotkey> {
        if self.hotkey == Hotkey::command_space() {
            vec![self.hotkey.clone(), Hotkey::option_space()]
        } else {
            vec![self.hotkey.clone()]
        }
    }
}

/// Whether Beamstream opens at login, as the settings list shows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LaunchAtLogin {
    On,
    Off,
    NeedsApproval,
    /// Only Beamstream.app can be a login item.
    Unavailable,
}

/// Rows of the settings list.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Hotkey,
    LaunchAtLogin,
    WindowShortcuts,
    /// The search engine at this index: changes its keyword.
    Engine(usize),
    /// Opens preferences.json to add or remove engines.
    EditEngines,
}

/// The settings rows, in order.
pub fn choices(prefs: &Preferences) -> Vec<Choice> {
    let mut rows = vec![Choice::Hotkey, Choice::LaunchAtLogin, Choice::WindowShortcuts];
    rows.extend((0..prefs.search_engines.len()).map(Choice::Engine));
    rows.push(Choice::EditEngines);
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_hotkey_only_for_command_space() {
        let mut p = Preferences::default();
        assert_eq!(p.launcher_hotkeys(), [Hotkey::command_space(), Hotkey::option_space()]);
        p.hotkey = Hotkey { command: false, option: true, control: false, shift: false, key: "K".into() };
        assert_eq!(p.launcher_hotkeys(), [p.hotkey.clone()]);
    }
}
