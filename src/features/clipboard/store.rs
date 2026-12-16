//! Saving the clipboard history and settings.

use super::history::Entry;
use super::settings::Settings;
use crate::storage;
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
        storage::dir().map(|dir| Store { dir })
    }

    /// The saved history, or an empty one if missing. An unreadable file is renamed rather than
    /// overwritten by the next copy; its new name comes back too.
    pub fn load_history(&self) -> (Saved, Option<String>) {
        let (saved, aside) = storage::read_or_set_aside(&self.dir, HISTORY_FILE);
        (saved.unwrap_or_default(), aside)
    }

    pub fn load_settings(&self) -> Settings {
        storage::read(&self.dir, SETTINGS_FILE).unwrap_or_default()
    }

    pub fn save_history(&self, entries: &[Entry], next_id: u64) {
        storage::write(&self.dir, HISTORY_FILE, &SavedRef { entries, next_id }, false);
    }

    pub fn save_settings(&self, settings: &Settings) {
        storage::write(&self.dir, SETTINGS_FILE, settings, true);
    }
}
