//! The installed applications and how often each was opened, searched by name.

use crate::storage;
use crate::text::matches;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const USAGE_FILE: &str = "apps.json";

#[derive(Clone, Debug, PartialEq)]
pub struct App {
    /// The name Finder shows, possibly localized.
    pub name: String,
    /// The bundle's file name without ".app", searched too (often the English name).
    pub file_name: String,
    pub path: PathBuf,
}

#[derive(Default, Serialize, Deserialize)]
struct Usage {
    /// Launch count by bundle path.
    launches: HashMap<String, u32>,
}

pub struct Catalog {
    apps: Vec<App>,
    usage: Usage,
    /// None keeps launch counts in memory only (screenshot runs, tests).
    dir: Option<PathBuf>,
}

impl Catalog {
    /// Reads the saved launch counts; the app list is filled in by `set_apps` after a scan.
    pub fn load(persist: bool) -> Catalog {
        let dir = storage::dir();
        let usage = dir.as_deref().and_then(|d| storage::read(d, USAGE_FILE)).unwrap_or_default();
        Catalog { apps: Vec::new(), usage, dir: if persist { dir } else { None } }
    }

    #[cfg(test)]
    pub fn with_apps(apps: Vec<App>) -> Catalog {
        Catalog { apps, usage: Usage::default(), dir: None }
    }

    pub fn set_apps(&mut self, apps: Vec<App>) {
        self.apps = apps;
    }

    pub fn record_launch(&mut self, path: &Path) {
        *self.usage.launches.entry(path.to_string_lossy().into_owned()).or_default() += 1;
        if let Some(dir) = &self.dir {
            storage::write(dir, USAGE_FILE, &self.usage, true);
        }
    }

    fn launches(&self, app: &App) -> u32 {
        self.usage.launches.get(app.path.to_string_lossy().as_ref()).copied().unwrap_or(0)
    }

    /// The best matches for `query`: closest name match first, then most opened, then by name.
    pub fn search(&self, query: &str, limit: usize) -> Vec<App> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }
        let mut found: Vec<(u8, u32, &App)> =
            self.apps.iter().filter_map(|a| Some((score(a, &q)?, self.launches(a), a))).collect();
        found.sort_by(|a, b| {
            a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then_with(|| a.2.name.to_lowercase().cmp(&b.2.name.to_lowercase()))
        });
        found.into_iter().take(limit).map(|(_, _, a)| a.clone()).collect()
    }
}

/// How well the lowercase `query` matches the app, lower is better; None when it does not match.
fn score(app: &App, query: &str) -> Option<u8> {
    [&app.name, &app.file_name].into_iter().filter_map(|n| score_name(&n.to_lowercase(), query)).min()
}

fn score_name(name: &str, q: &str) -> Option<u8> {
    let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let initials: String = words.iter().filter_map(|w| w.chars().next()).collect();
    let len = q.chars().count();
    if name == q {
        Some(0)
    } else if name.starts_with(q) {
        Some(1)
    } else if words.iter().any(|w| w.starts_with(q)) {
        Some(2)
    } else if len >= 2 && initials.starts_with(q) {
        Some(3)
    } else if len >= 3 && name.contains(q) {
        Some(4)
    } else if q.contains(' ') && matches(q, name) {
        Some(5)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, file_name: &str) -> App {
        App { name: name.into(), file_name: file_name.into(), path: format!("/Applications/{file_name}.app").into() }
    }

    fn names(apps: Vec<App>) -> Vec<String> {
        apps.into_iter().map(|a| a.name).collect()
    }

    fn catalog() -> Catalog {
        Catalog::with_apps(vec![
            app("Visual Studio Code", "Visual Studio Code"),
            app("Xcode", "Xcode"),
            app("Calculette", "Calculator"),
            app("Notes", "Notes"),
            app("Notion", "Notion"),
        ])
    }

    #[test]
    fn ranking() {
        let c = catalog();
        assert_eq!(names(c.search("code", 10)), ["Visual Studio Code", "Xcode"]);
        assert_eq!(names(c.search("vsc", 10)), ["Visual Studio Code"]);
        assert_eq!(names(c.search("calculator", 10)), ["Calculette"]);
        assert_eq!(names(c.search("NOTES", 10)), ["Notes"]);
        assert_eq!(names(c.search("no", 10)), ["Notes", "Notion"]);
        assert_eq!(names(c.search("visual code", 10)), ["Visual Studio Code"]);
        assert!(c.search("", 10).is_empty());
        assert!(c.search("od", 10).is_empty());
    }

    #[test]
    fn most_opened_first_among_equal_matches() {
        let mut c = catalog();
        c.record_launch(Path::new("/Applications/Notion.app"));
        assert_eq!(names(c.search("no", 10)), ["Notion", "Notes"]);
        assert_eq!(names(c.search("no", 1)), ["Notion"]);
    }
}
