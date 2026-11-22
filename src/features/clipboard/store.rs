//! Saving the clipboard history and settings as JSON in ~/Library/Application Support/Beamstream/.

use super::history::Entry;
use super::settings::Settings;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const HISTORY_FILE: &str = "history.json";
const SETTINGS_FILE: &str = "settings.json";

#[derive(Default, Deserialize)]
pub struct Saved {
    pub entries: Vec<Entry>,
    pub next_id: u64,
}

/// Same layout as `Saved`, borrowed so saving does not copy every entry.
#[derive(Serialize)]
struct SavedRef<'a> {
    entries: &'a [Entry],
    next_id: u64,
}

pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn open() -> Option<Store> {
        dirs::data_dir().map(|d| Store { dir: d.join("Beamstream") })
    }

    /// The saved history, or an empty one if missing or unreadable.
    pub fn load_history(&self) -> Saved {
        self.read(HISTORY_FILE).unwrap_or_default()
    }

    pub fn load_settings(&self) -> Settings {
        self.read(SETTINGS_FILE).unwrap_or_default()
    }

    /// Writes to a temporary file first so a crash never leaves a half-written history.
    pub fn save_history(&self, entries: &[Entry], next_id: u64) {
        let Ok(bytes) = serde_json::to_vec(&SavedRef { entries, next_id }) else { return };
        let _ = std::fs::create_dir_all(&self.dir);
        let tmp = self.dir.join("history.json.tmp");
        if std::fs::write(&tmp, bytes).is_ok() {
            let _ = std::fs::rename(tmp, self.dir.join(HISTORY_FILE));
        }
    }

    pub fn save_settings(&self, settings: &Settings) {
        let Ok(bytes) = serde_json::to_vec_pretty(settings) else { return };
        let _ = std::fs::create_dir_all(&self.dir);
        let _ = std::fs::write(self.dir.join(SETTINGS_FILE), bytes);
    }

    fn read<T: for<'de> Deserialize<'de>>(&self, file: &str) -> Option<T> {
        let bytes = std::fs::read(self.dir.join(file)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }
}
