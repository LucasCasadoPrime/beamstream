//! JSON files in ~/Library/Application Support/Beamstream/, shared by the features that save data.

use serde::de::DeserializeOwned;
use serde::Serialize;
use std::io::Write;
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

/// The file parsed, or None. A file that exists but can't be parsed is renamed to
/// "<file>.broken-<date>", so the next save can't overwrite what it held. Returns the new name too.
pub fn read_or_set_aside<T: DeserializeOwned>(dir: &Path, file: &str) -> (Option<T>, Option<String>) {
    let path = dir.join(file);
    let Ok(bytes) = std::fs::read(&path) else { return (None, None) };
    match serde_json::from_slice(&bytes) {
        Ok(value) => (Some(value), None),
        Err(_) => {
            let aside = format!("{file}.broken-{}", chrono::Local::now().format("%Y%m%d-%H%M%S"));
            let moved = std::fs::rename(&path, dir.join(&aside)).is_ok();
            (None, moved.then_some(aside))
        }
    }
}

/// Writes to a temporary file first, flushed to disk, so a crash never leaves a half-written file.
pub fn write<T: Serialize + ?Sized>(dir: &Path, file: &str, value: &T, pretty: bool) {
    let bytes = if pretty { serde_json::to_vec_pretty(value) } else { serde_json::to_vec(value) };
    let Ok(bytes) = bytes else { return };
    let _ = std::fs::create_dir_all(dir);
    let tmp = dir.join(format!("{file}.tmp"));
    let written = std::fs::File::create(&tmp).and_then(|mut f| {
        f.write_all(&bytes)?;
        f.sync_all()
    });
    if written.is_ok() {
        let _ = std::fs::rename(tmp, dir.join(file));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_broken_file_is_set_aside_not_lost() {
        let dir = std::env::temp_dir().join(format!("beamstream-storage-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("history.json"), "{ not json").unwrap();
        let (value, aside) = read_or_set_aside::<Vec<u8>>(&dir, "history.json");
        assert!(value.is_none());
        let aside = aside.unwrap();
        assert_eq!(std::fs::read_to_string(dir.join(&aside)).unwrap(), "{ not json");
        assert!(!dir.join("history.json").exists());
        write(&dir, "history.json", &vec![1u8, 2], false);
        assert_eq!(read_or_set_aside::<Vec<u8>>(&dir, "history.json"), (Some(vec![1, 2]), None));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
