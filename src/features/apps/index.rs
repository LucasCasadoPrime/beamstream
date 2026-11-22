//! Finds the installed applications on disk.

use super::catalog::App;
use crate::app::shared::Shared;
use eframe::egui;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

const ROOTS: [&str; 3] = ["/Applications", "/System/Applications", "/System/Library/CoreServices/Applications"];
/// Apps outside the roots that should still be found.
const EXTRA: [&str; 1] = ["/System/Library/CoreServices/Finder.app"];
/// How many folder levels below a root are searched, for /Applications/Utilities and vendor folders.
const SUBFOLDER_DEPTH: usize = 1;

static SCANNING: AtomicBool = AtomicBool::new(false);

/// Rescans in the background and replaces the catalog's app list; does nothing if a scan is running.
pub fn refresh(shared: Arc<Shared>, ctx: egui::Context) {
    if SCANNING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let mut roots: Vec<PathBuf> = ROOTS.iter().map(PathBuf::from).collect();
        roots.extend(dirs::home_dir().map(|h| h.join("Applications")));
        let extra: Vec<PathBuf> = EXTRA.iter().map(PathBuf::from).collect();
        let apps = scan(&roots, &extra, display_name);
        shared.apps.lock().unwrap().set_apps(apps);
        SCANNING.store(false, Ordering::SeqCst);
        ctx.request_repaint();
    });
}

fn display_name(path: &Path) -> Option<String> {
    #[cfg(target_os = "macos")]
    return crate::platform::apps::display_name(path);
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        None
    }
}

/// The .app bundles in `roots` (and their subfolders) plus the `extra` ones that exist, sorted by name.
pub fn scan(roots: &[PathBuf], extra: &[PathBuf], display_name: impl Fn(&Path) -> Option<String>) -> Vec<App> {
    let mut paths = Vec::new();
    for root in roots {
        walk(root, SUBFOLDER_DEPTH, &mut paths);
    }
    paths.extend(extra.iter().filter(|p| p.exists()).cloned());

    let mut seen = HashSet::new();
    let mut apps: Vec<App> = paths
        .into_iter()
        .filter(|p| seen.insert(p.clone()))
        .map(|path| {
            let file_name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let name = display_name(&path).unwrap_or_else(|| file_name.clone());
            App { name, file_name, path }
        })
        .collect();
    apps.sort_by_key(|a| a.name.to_lowercase());
    apps
}

/// Collects bundles without looking inside them; follows real folders only, never symlinks.
fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "app") {
            out.push(path);
        } else if depth > 0 && entry.file_type().is_ok_and(|t| t.is_dir()) {
            walk(&path, depth - 1, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_bundles_one_folder_deep() {
        let root = std::env::temp_dir().join(format!("beamstream-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for dir in ["Zed.app/Contents/Helper.app", "Utilities/Terminal.app", "Utilities/Deep/Hidden.app", "Notes"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        std::fs::write(root.join("readme.txt"), "").unwrap();

        let extra = [root.join("Utilities/Terminal.app"), root.join("Missing.app")];
        let apps = scan(&[root.clone()], &extra, |p| (p.ends_with("Zed.app")).then(|| "Zed Editor".to_string()));
        let found: Vec<(&str, &str)> = apps.iter().map(|a| (a.name.as_str(), a.file_name.as_str())).collect();
        assert_eq!(found, [("Terminal", "Terminal"), ("Zed Editor", "Zed")]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
