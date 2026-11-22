//! JSON files in ~/Library/Application Support/Beamstream/, shared by the features that save data.

use serde::de::DeserializeOwned;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Where Beamstream keeps its files.
pub fn dir() -> Option<PathBuf> {
    dirs::data_dir().map(|d| d.join("Beamstream"))
}

/// The file parsed, or None if missing or unreadable.
pub fn read<T: DeserializeOwned>(dir: &Path, file: &str) -> Option<T> {
    let bytes = std::fs::read(dir.join(file)).ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// Writes to a temporary file first so a crash never leaves a half-written file.
pub fn write<T: Serialize + ?Sized>(dir: &Path, file: &str, value: &T, pretty: bool) {
    let bytes = if pretty { serde_json::to_vec_pretty(value) } else { serde_json::to_vec(value) };
    let Ok(bytes) = bytes else { return };
    let _ = std::fs::create_dir_all(dir);
    let tmp = dir.join(format!("{file}.tmp"));
    if std::fs::write(&tmp, bytes).is_ok() {
        let _ = std::fs::rename(tmp, dir.join(file));
    }
}
