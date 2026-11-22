//! Beamstream Settings: the launcher hotkey and opening at login.

mod hotkey;
pub mod view;

pub use hotkey::Hotkey;

use crate::storage;
use serde::{Deserialize, Serialize};

const FILE: &str = "preferences.json";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub hotkey: Hotkey,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences { hotkey: Hotkey::command_space() }
    }
}

impl Preferences {
    pub fn load() -> Preferences {
        storage::dir().and_then(|d| storage::read(&d, FILE)).unwrap_or_default()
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

/// Rows of the settings list, in order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    Hotkey,
    LaunchAtLogin,
}

pub const CHOICES: [Choice; 2] = [Choice::Hotkey, Choice::LaunchAtLogin];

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
