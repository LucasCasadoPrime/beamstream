//! Beamstream's own index of the files in the home folder, rebuilt in the background,
//! and the ranked search over it.
//!
//! Hidden files, ~/Library, dependency and build folders, and anything a .gitignore excludes
//! are left out; bundles such as .app or .photoslibrary are listed but not looked into.

use crate::app::shared::Shared;
use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, UNIX_EPOCH};

/// Folders never looked into, wherever they are.
const SKIPPED_DIRS: [&str; 8] =
    ["node_modules", "__pycache__", "DerivedData", "Pods", "bower_components", "site-packages", "venv", "target"];
/// Folders shown as one item, like Finder does, instead of being looked into.
const PACKAGES: [&str; 22] = [
    "app", "bundle", "framework", "plugin", "kext", "appex", "photoslibrary", "musiclibrary", "tvlibrary",
    "imovielibrary", "fcpbundle", "logicx", "band", "xcodeproj", "xcworkspace", "xcarchive", "playground",
    "sparsebundle", "rtfd", "pages", "numbers", "key",
];
/// iCloud Drive, inside ~/Library but searched too.
const ICLOUD_DRIVE: &str = "Library/Mobile Documents/com~apple~CloudDocs";
/// An index older than this is rebuilt the next time the launcher opens.
const REFRESH_AFTER: Duration = Duration::from_secs(10 * 60);
/// Stop listing after this many, to bound memory on huge disks.
const MAX_FILES: usize = 2_000_000;

static INDEXING: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug, PartialEq)]
pub struct File {
    pub name: String,
    lower: String,
    pub path: PathBuf,
    pub is_dir: bool,
    /// Last modification, in Unix seconds.
    pub modified: i64,
}

impl File {
    pub fn new(path: PathBuf, is_dir: bool, modified: i64) -> File {
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        File { lower: name.to_lowercase(), name, path, is_dir, modified }
    }

    pub fn is_package(&self) -> bool {
        self.is_dir && is_package(&self.path)
    }

    /// The folder it is in, with the home folder written "~".
    pub fn folder(&self) -> String {
        let parent = self.path.parent().unwrap_or(Path::new("/"));
        match dirs::home_dir().and_then(|h| parent.strip_prefix(h).ok().map(Path::to_path_buf)) {
            Some(rel) if rel.as_os_str().is_empty() => "~".into(),
            Some(rel) => format!("~/{}", rel.display()),
            None => parent.display().to_string(),
        }
    }
}

fn is_package(path: &Path) -> bool {
    path.extension().and_then(|e| e.to_str()).is_some_and(|e| PACKAGES.contains(&e.to_lowercase().as_str()))
}

#[derive(Default)]
pub struct Index {
    files: Vec<File>,
    indexed_at: Option<Instant>,
    /// The last search, as (query, limit, results): the list asks several times per frame.
    last: Option<(String, usize, Vec<File>)>,
}

impl Index {
    pub fn set_files(&mut self, files: Vec<File>) {
        self.files = files;
        self.indexed_at = Some(Instant::now());
        self.last = None;
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// True until the first index is ready.
    pub fn is_empty_and_indexing(&self) -> bool {
        self.files.is_empty() && INDEXING.load(Ordering::SeqCst)
    }

    /// The best matches for `query`, or the most recently changed files when it is empty.
    pub fn search(&mut self, query: &str, limit: usize) -> Vec<File> {
        let q = query.trim().to_lowercase();
        if let Some((last_q, last_limit, results)) = &self.last {
            if *last_q == q && *last_limit == limit {
                return results.clone();
            }
        }
        let results = if q.is_empty() { self.recent(limit) } else { self.ranked(&q, limit) };
        self.last = Some((q, limit, results.clone()));
        results
    }

    fn recent(&self, limit: usize) -> Vec<File> {
        let mut found: Vec<&File> = self.files.iter().filter(|f| !f.is_dir || f.is_package()).collect();
        let by_recency = |a: &&File, b: &&File| b.modified.cmp(&a.modified);
        if found.len() > limit {
            found.select_nth_unstable_by(limit, by_recency);
            found.truncate(limit);
        }
        found.sort_by(by_recency);
        found.into_iter().cloned().collect()
    }

    /// Ranked by how the name matches, then most recently changed, then shortest path.
    fn ranked(&self, q: &str, limit: usize) -> Vec<File> {
        let words: Vec<&str> = q.split_whitespace().collect();
        let mut found: Vec<(u8, &File)> = self.files.iter().filter_map(|f| Some((score(f, q, &words)?, f))).collect();
        found.sort_by(|a, b| {
            a.0.cmp(&b.0)
                .then(b.1.modified.cmp(&a.1.modified))
                .then(a.1.path.as_os_str().len().cmp(&b.1.path.as_os_str().len()))
        });
        found.into_iter().take(limit).map(|(_, f)| f.clone()).collect()
    }
}

/// How well the file matches the lowercase query, lower is better; None when it does not.
/// Several words can also match the folders: "beam readme" finds README.md in beamstream/.
fn score(file: &File, q: &str, words: &[&str]) -> Option<u8> {
    if let Some(s) = score_name(&file.lower, q) {
        return Some(s);
    }
    if words.len() < 2 {
        return None;
    }
    let best = words.iter().filter_map(|w| score_name(&file.lower, w)).min()?;
    let path = file.path.to_string_lossy().to_lowercase();
    words.iter().all(|w| path.contains(w)).then_some(4 + best)
}

fn score_name(name: &str, q: &str) -> Option<u8> {
    // Every match below contains the query; this cheap test rules out almost every file.
    if !name.contains(q) {
        return None;
    }
    let stem = name.rsplit_once('.').map_or(name, |(s, _)| s);
    if name == q || stem == q {
        Some(0)
    } else if name.starts_with(q) {
        Some(1)
    } else if name.split(|c: char| !c.is_alphanumeric()).any(|w| w.starts_with(q)) {
        Some(2)
    } else if q.chars().count() >= 2 && name.contains(q) {
        Some(3)
    } else {
        None
    }
}

/// Rebuilds the index in the background when it is missing or old; does nothing while one is being built.
pub fn refresh(shared: Arc<Shared>, ctx: egui::Context) {
    let fresh = shared.files.lock().unwrap().indexed_at.is_some_and(|t| t.elapsed() < REFRESH_AFTER);
    if fresh || INDEXING.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        if let Some(home) = dirs::home_dir() {
            let files = scan(&home);
            shared.files.lock().unwrap().set_files(files);
        }
        INDEXING.store(false, Ordering::SeqCst);
        ctx.request_repaint();
    });
}

/// Lists the files and folders under `home`, plus iCloud Drive, using every core.
pub fn scan(home: &Path) -> Vec<File> {
    let library = home.join("Library");
    let mut builder = ignore::WalkBuilder::new(home);
    let icloud = home.join(ICLOUD_DRIVE);
    if icloud.is_dir() {
        builder.add(icloud);
    }
    builder.hidden(true).parents(false).follow_links(false).filter_entry(move |e| {
        let is_dir = e.file_type().is_some_and(|t| t.is_dir());
        !(e.path() == library.as_path() || is_dir && SKIPPED_DIRS.contains(&e.file_name().to_string_lossy().as_ref()))
    });

    let count = AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::channel();
    builder.build_parallel().run(|| {
        let (tx, count) = (tx.clone(), &count);
        Box::new(move |entry| {
            use ignore::WalkState;
            let Ok(entry) = entry else { return WalkState::Continue };
            if entry.depth() == 0 {
                return WalkState::Continue;
            }
            if count.fetch_add(1, Ordering::Relaxed) >= MAX_FILES {
                return WalkState::Quit;
            }
            let is_dir = entry.file_type().is_some_and(|t| t.is_dir());
            let modified = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map_or(0, |d| d.as_secs() as i64);
            let file = File::new(entry.into_path(), is_dir, modified);
            let package = file.is_package();
            let _ = tx.send(file);
            if package {
                WalkState::Skip
            } else {
                WalkState::Continue
            }
        })
    });
    drop(tx);
    rx.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(files: &[(&str, i64)]) -> Index {
        let mut index = Index::default();
        index.set_files(files.iter().map(|(p, m)| File::new(PathBuf::from(p), false, *m)).collect());
        index
    }

    fn paths(files: Vec<File>) -> Vec<String> {
        files.into_iter().map(|f| f.path.to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn ranking() {
        let mut i = index(&[
            ("/h/Projets/beamstream/README.md", 30),
            ("/h/Documents/readme-old.txt", 20),
            ("/h/Documents/Notes/my readme.txt", 10),
            ("/h/Downloads/thread.pdf", 40),
            ("/h/Projets/other/README.md", 50),
        ]);
        assert_eq!(
            paths(i.search("readme", 10)),
            [
                "/h/Projets/other/README.md",
                "/h/Projets/beamstream/README.md",
                "/h/Documents/readme-old.txt",
                "/h/Documents/Notes/my readme.txt",
            ]
        );
        assert_eq!(paths(i.search("beam readme", 10)), ["/h/Projets/beamstream/README.md"]);
        assert_eq!(paths(i.search("my readme", 10)), ["/h/Documents/Notes/my readme.txt"]);
        assert_eq!(paths(i.search("", 2)), ["/h/Projets/other/README.md", "/h/Downloads/thread.pdf"]);
        assert!(i.search("zzz", 10).is_empty());
    }

    #[test]
    fn scan_skips_hidden_library_and_package_contents() {
        let home = std::env::temp_dir().join(format!("beamstream-files-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        for dir in ["Documents/Report.app/Contents", "Library/Caches", ".config", "code/node_modules/x", "code/src"] {
            std::fs::create_dir_all(home.join(dir)).unwrap();
        }
        for file in ["Documents/notes.txt", ".config/secret", "Library/Caches/cache.db", "code/src/main.rs"] {
            std::fs::write(home.join(file), "").unwrap();
        }
        let mut found: Vec<String> = scan(&home)
            .into_iter()
            .map(|f| f.path.strip_prefix(&home).unwrap().to_string_lossy().into_owned())
            .collect();
        found.sort();
        assert_eq!(found, ["Documents", "Documents/Report.app", "Documents/notes.txt", "code", "code/src", "code/src/main.rs"]);
        let _ = std::fs::remove_dir_all(&home);
    }
}
