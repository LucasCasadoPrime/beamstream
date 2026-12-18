//! extension.json: what an extension is called, how it is triggered and the command it runs.

use serde::Deserialize;
use std::path::{Path, PathBuf};

pub const MANIFEST: &str = "extension.json";

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Manifest {
    pub name: String,
    #[serde(default)]
    pub description: String,
    /// Typed first in the root search to get the extension's results right there: "time paris".
    #[serde(default)]
    pub keyword: Option<String>,
    /// An emoji or a short text drawn as the extension's icon.
    #[serde(default)]
    pub icon: Option<String>,
    /// Run by /bin/sh in the extension's folder, with the query as its first argument.
    pub command: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Extension {
    /// The folder's name, unique among the installed extensions.
    pub id: String,
    pub dir: PathBuf,
    pub manifest: Manifest,
}

/// The extensions in the folders of `root`, sorted by name, and a message for each folder whose
/// extension.json can't be used.
pub fn load_all(root: &Path) -> (Vec<Extension>, Vec<String>) {
    let (mut found, mut problems) = (Vec::new(), Vec::new());
    let Ok(entries) = std::fs::read_dir(root) else { return (found, problems) };
    for entry in entries.flatten() {
        let dir = entry.path();
        let id = entry.file_name().to_string_lossy().into_owned();
        if !dir.is_dir() || id.starts_with('.') {
            continue;
        }
        match load(&dir) {
            Ok(manifest) => found.push(Extension { id, dir, manifest }),
            Err(e) => problems.push(format!("{id}: {e}")),
        }
    }
    found.sort_by_key(|e| e.manifest.name.to_lowercase());
    (found, problems)
}

/// The extension.json in `dir`, checked.
pub fn load(dir: &Path) -> Result<Manifest, String> {
    let text = std::fs::read_to_string(dir.join(MANIFEST)).map_err(|_| format!("no {MANIFEST}"))?;
    let manifest: Manifest = serde_json::from_str(&text).map_err(|e| format!("{MANIFEST}: {e}"))?;
    if manifest.name.trim().is_empty() || manifest.command.trim().is_empty() {
        return Err(format!("{MANIFEST} needs a name and a command"));
    }
    if manifest.keyword.as_deref().is_some_and(|k| k.is_empty() || k.contains(char::is_whitespace)) {
        return Err("the keyword must be one word".into());
    }
    Ok(manifest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_valid_folders_and_reports_the_others() {
        let root = std::env::temp_dir().join(format!("beamstream-ext-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (dir, manifest) in [
            ("clock", r#"{"name": "World Clock", "keyword": "time", "command": "./clock.sh"}"#),
            ("hello", r#"{"name": "Hello", "command": "echo []"}"#),
            ("broken", r#"{"name": "Broken"}"#),
            ("spaced", r#"{"name": "Spaced", "keyword": "two words", "command": "x"}"#),
        ] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
            std::fs::write(root.join(dir).join(MANIFEST), manifest).unwrap();
        }
        std::fs::create_dir_all(root.join("empty")).unwrap();

        let (found, mut problems) = load_all(&root);
        let names: Vec<&str> = found.iter().map(|e| e.manifest.name.as_str()).collect();
        assert_eq!(names, ["Hello", "World Clock"]);
        assert_eq!(found[1].id, "clock");
        assert_eq!(found[1].manifest.keyword.as_deref(), Some("time"));
        problems.sort();
        assert_eq!(problems.len(), 3);
        assert!(problems[0].starts_with("broken:"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
