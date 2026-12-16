//! Beamstream Settings: the launcher hotkey, opening at login, window shortcuts, search keywords and the AI model.

mod hotkey;
pub mod view;

pub use hotkey::Hotkey;

use super::ai::{self, Models, Provider, KEYED};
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
    /// Where Ollama listens and which model answers.
    pub ai: ai::Settings,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            hotkey: Hotkey::command_space(),
            welcomed: false,
            window_shortcuts: true,
            search_engines: web::default_engines(),
            ai: ai::Settings::default(),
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
    /// The model at this index of `Models::all`: answers AI questions from now on.
    AiModel(usize),
    /// No model to choose yet: opens Ollama, or explains how to get a model.
    AiSetup,
    /// The provider's API key, typed in the search field and kept in the keychain.
    ApiKey(Provider),
}

/// The settings rows, in order; `models` gives one row per AI model that can answer.
pub fn choices(prefs: &Preferences, models: &Models) -> Vec<Choice> {
    let mut rows = vec![Choice::Hotkey, Choice::LaunchAtLogin, Choice::WindowShortcuts];
    match models.all().len() {
        0 => rows.push(Choice::AiSetup),
        n => rows.extend((0..n).map(Choice::AiModel)),
    }
    rows.extend(KEYED.map(Choice::ApiKey));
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

    #[test]
    fn one_row_per_model_or_a_setup_row() {
        let p = Preferences::default();
        let models = Models { ollama: ai::Status::Ready(vec!["gemma3:4b".into(), "llama3.2".into()]), ..Models::default() };
        let rows = choices(&p, &models);
        assert_eq!(rows[3..7], [Choice::AiModel(0), Choice::AiModel(1), Choice::ApiKey(Provider::Anthropic), Choice::ApiKey(Provider::OpenAi)]);
        assert_eq!(choices(&p, &Models::default())[3], Choice::AiSetup);
    }
}
