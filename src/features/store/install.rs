//! Installing a listing: download its repository's archive, unpack it beside the installed
//! extensions, check its extension.json, then put it in place of the version installed before.
//!
//! The download is unpacked in a folder whose name starts with a dot, which the extensions loader
//! skips, so a half-finished install is never loaded; the swap at the end is two renames.

use super::Listing;
use crate::app::shared::Shared;
use crate::features::extensions::manifest;
use eframe::egui;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

const TIMEOUT_SECS: &str = "120";
/// Bigger archives are refused: an extension is a few scripts.
const MAX_ARCHIVE_BYTES: &str = "50000000";

/// Installs in the background, then tells the app to read the extensions folder again.
pub fn start(shared: Arc<Shared>, ctx: egui::Context, listing: Listing, root: PathBuf) {
    if !shared.store.lock().unwrap().installing.insert(listing.id.clone()) {
        return;
    }
    std::thread::spawn(move || {
        let message = match install(&listing, &root) {
            Ok(()) => format!("Installed {}", listing.name),
            Err(e) => format!("Could not install {}: {e}", listing.name),
        };
        {
            let mut store = shared.store.lock().unwrap();
            store.installing.remove(&listing.id);
            store.changed = true;
        }
        shared.notify(message);
        ctx.request_repaint();
    });
}

/// Downloads and unpacks the listing into `root/<id>`, replacing what was there.
pub fn install(listing: &Listing, root: &Path) -> Result<(), String> {
    let work = Work::new(root.join(format!(".download-{}", listing.id)))?;
    let archive = work.0.join("archive.tar.gz");
    let download = Command::new("curl")
        .args(["-fsSL", "--max-time", TIMEOUT_SECS, "--max-filesize", MAX_ARCHIVE_BYTES, "-o"])
        .arg(&archive)
        .arg(listing.archive_url())
        .output()
        .map_err(|e| e.to_string())?;
    if !download.status.success() {
        let problem = first_line(&download.stderr, "the download failed");
        return Err(if problem.ends_with("error: 404") { "not found on GitHub".into() } else { problem });
    }

    let unpacked = work.0.join("unpacked");
    fs::create_dir(&unpacked).map_err(|e| e.to_string())?;
    // macOS's tar refuses absolute paths and ".." in an archive unless told otherwise.
    let unpack = Command::new("tar").arg("-xzf").arg(&archive).arg("-C").arg(&unpacked).output().map_err(|e| e.to_string())?;
    if !unpack.status.success() {
        return Err(first_line(&unpack.stderr, "the archive could not be unpacked"));
    }
    // GitHub's archives hold one folder, named after the repository and the commit.
    let top = only_folder(&unpacked).ok_or("the archive is not a GitHub repository")?;
    let source = match &listing.path {
        Some(path) => top.join(path),
        None => top,
    };
    manifest::load(&source)?;

    let dest = root.join(&listing.id);
    let previous = root.join(format!(".previous-{}", listing.id));
    let _ = fs::remove_dir_all(&previous);
    let had_previous = dest.exists();
    if had_previous {
        fs::rename(&dest, &previous).map_err(|e| e.to_string())?;
    }
    if let Err(e) = fs::rename(&source, &dest) {
        if had_previous {
            let _ = fs::rename(&previous, &dest);
        }
        return Err(e.to_string());
    }
    let _ = fs::remove_dir_all(&previous);
    Ok(())
}

/// The download folder, removed however the install ends.
struct Work(PathBuf);

impl Work {
    fn new(path: PathBuf) -> Result<Work, String> {
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).map_err(|e| e.to_string())?;
        Ok(Work(path))
    }
}

impl Drop for Work {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn only_folder(dir: &Path) -> Option<PathBuf> {
    let mut entries = fs::read_dir(dir).ok()?.flatten().filter(|e| !e.file_name().to_string_lossy().starts_with('.'));
    let first = entries.next()?.path();
    (entries.next().is_none() && first.is_dir()).then_some(first)
}

/// The first line a command printed on standard error, without curl's "curl: (22)" prefix.
fn first_line(stderr: &[u8], fallback: &str) -> String {
    let text = String::from_utf8_lossy(stderr);
    let line = text.lines().next().unwrap_or("").trim();
    let line = line.trim_start_matches("curl: ").trim_start_matches(|c: char| c == '(' || c.is_ascii_digit() || c == ')').trim();
    if line.is_empty() { fallback.to_string() } else { line.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_archive_folder_and_cleans_errors() {
        let dir = std::env::temp_dir().join(format!("beamstream-store-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("repo-abc123")).unwrap();
        fs::write(dir.join(".DS_Store"), "").unwrap();
        assert_eq!(only_folder(&dir), Some(dir.join("repo-abc123")));
        fs::create_dir_all(dir.join("other")).unwrap();
        assert_eq!(only_folder(&dir), None);
        let _ = fs::remove_dir_all(&dir);

        assert_eq!(first_line(b"curl: (22) The requested URL returned error: 404\n", "x"), "The requested URL returned error: 404");
        assert_eq!(first_line(b"", "the download failed"), "the download failed");
    }
}
