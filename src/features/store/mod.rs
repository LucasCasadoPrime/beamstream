//! Extension Store: extensions listed in a catalog on GitHub, installed with one key.
//!
//! The catalog is `index.json` in github.com/getbeamstream/extensions; an extension gets in through
//! a reviewed pull request there. Each listing names a GitHub repository (and optionally a folder in
//! it and a commit), and installing downloads that repository's archive into the extensions folder.

pub mod install;
pub mod view;

use crate::app::shared::Shared;
use crate::text::matches;
use eframe::egui;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::Arc;

/// Where the catalog is read from.
pub const CATALOG_URL: &str = "https://raw.githubusercontent.com/getbeamstream/extensions/main/index.json";
/// The catalog is read again when the store opens after this long.
const REFRESH_AFTER_SECS: i64 = 10 * 60;
const TIMEOUT_SECS: &str = "15";

/// An extension in the catalog.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Listing {
    /// The folder it is installed in, which is also how an installed extension is recognized.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub author: String,
    /// "owner/name" on GitHub.
    pub repo: String,
    /// The extension's folder inside the repository, when it is not at its root.
    #[serde(default)]
    pub path: Option<String>,
    /// The commit or tag to install; the default branch when missing. A commit pins the code that
    /// was reviewed for the catalog.
    #[serde(rename = "ref", default)]
    pub git_ref: Option<String>,
}

impl Listing {
    pub fn page_url(&self) -> String {
        match &self.path {
            Some(path) => format!("https://github.com/{}/tree/{}/{path}", self.repo, self.git_ref.as_deref().unwrap_or("HEAD")),
            None => format!("https://github.com/{}", self.repo),
        }
    }

    /// The repository as a .tar.gz, from GitHub's archive server.
    pub fn archive_url(&self) -> String {
        format!("https://codeload.github.com/{}/tar.gz/{}", self.repo, self.git_ref.as_deref().unwrap_or("HEAD"))
    }

    /// Whether every field that ends up in a path or a URL is plain enough to be used there.
    fn is_safe(&self) -> bool {
        let word = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
        let id_ok = word(&self.id) && !self.id.starts_with('.');
        let repo_ok = self.repo.split_once('/').is_some_and(|(owner, name)| word(owner) && word(name) && name != "..");
        let path_ok = self.path.as_deref().is_none_or(|p| p.split('/').all(|part| word(part) && part != ".."));
        let ref_ok = self.git_ref.as_deref().is_none_or(word);
        id_ok && repo_ok && path_ok && ref_ok && !self.name.trim().is_empty()
    }
}

#[derive(Deserialize)]
struct Catalog {
    extensions: Vec<Listing>,
}

/// The listings in a catalog file, sorted by name, without the ones whose fields are unsafe.
pub fn parse(json: &str) -> Result<Vec<Listing>, String> {
    let catalog: Catalog = serde_json::from_str(json).map_err(|e| format!("unreadable catalog: {e}"))?;
    let mut listings: Vec<Listing> = catalog.extensions.into_iter().filter(Listing::is_safe).collect();
    listings.sort_by_key(|l| l.name.to_lowercase());
    Ok(listings)
}

/// The listings whose name, description or author hold every word of `query`.
pub fn search<'a>(listings: &'a [Listing], query: &str) -> Vec<&'a Listing> {
    let q = query.trim();
    listings
        .iter()
        .filter(|l| q.is_empty() || matches(q, &format!("{} {} {}", l.name, l.description, l.author)))
        .collect()
}

/// Where a listing stands on this Mac.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Available,
    Installed,
    Installing,
}

/// A row of the store: a listing and its state.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub listing: Listing,
    pub state: State,
}

/// The listings matching `query`, each with its state given the folders in `installed`.
pub fn rows(store: &Store, installed: &[&str], query: &str) -> Vec<Row> {
    search(&store.listings, query)
        .into_iter()
        .map(|l| {
            let state = if store.installing.contains(&l.id) {
                State::Installing
            } else if installed.contains(&l.id.as_str()) {
                State::Installed
            } else {
                State::Available
            };
            Row { listing: l.clone(), state }
        })
        .collect()
}

/// What the store knows: the catalog, and the installs in progress.
#[derive(Default)]
pub struct Store {
    pub listings: Vec<Listing>,
    pub loading: bool,
    pub error: Option<String>,
    fetched_at: i64,
    /// Ids being downloaded.
    pub installing: HashSet<String>,
    /// Set when an install finished, so the app reads the extensions folder again.
    pub changed: bool,
}

impl Store {
    /// A catalog that is never fetched, for screenshots.
    pub fn sample() -> Store {
        let listing = |id: &str, name: &str, description: &str, icon: &str, repo: &str| Listing {
            id: id.into(),
            name: name.into(),
            description: description.into(),
            icon: Some(icon.into()),
            author: "getbeamstream".into(),
            repo: repo.into(),
            path: None,
            git_ref: None,
        };
        Store {
            listings: vec![
                listing("hello-world", "Hello World", "The smallest extension: says hello to what you type", "👋", "getbeamstream/beamstream"),
                listing("spotify", "Spotify", "Play, pause, skip and set the volume of the Spotify app", "🎵", "getbeamstream/beamstream-spotify"),
                listing("uuid", "UUID Generator", "New random UUIDs, pasted or copied", "🎲", "getbeamstream/beamstream"),
                listing("world-clock", "World Clock", "The time in cities around the world", "🕐", "getbeamstream/beamstream"),
            ],
            fetched_at: i64::MAX,
            ..Store::default()
        }
    }
}

/// Reads the catalog again in the background, unless it was read in the last few minutes.
pub fn refresh(shared: Arc<Shared>, ctx: egui::Context) {
    let now = chrono::Utc::now().timestamp();
    {
        let mut store = shared.store.lock().unwrap();
        if store.loading || now - store.fetched_at < REFRESH_AFTER_SECS {
            return;
        }
        store.loading = true;
    }
    std::thread::spawn(move || {
        let fetched = fetch();
        let mut store = shared.store.lock().unwrap();
        store.loading = false;
        match fetched {
            Ok(listings) => {
                store.listings = listings;
                store.error = None;
                store.fetched_at = chrono::Utc::now().timestamp();
            }
            Err(e) => store.error = Some(e),
        }
        drop(store);
        ctx.request_repaint();
    });
}

fn fetch() -> Result<Vec<Listing>, String> {
    let out = std::process::Command::new("curl")
        .args(["-fsSL", "--max-time", TIMEOUT_SECS, CATALOG_URL])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        let message = String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("curl: ").to_string();
        return Err(if message.is_empty() { "no answer from GitHub".into() } else { message });
    }
    parse(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_drops_unsafe_listings() {
        let json = r#"{"extensions": [
            {"id": "world-clock", "name": "World Clock", "repo": "getbeamstream/beamstream", "path": "extensions/world-clock"},
            {"id": "spotify", "name": "Spotify", "repo": "getbeamstream/beamstream-spotify", "ref": "5e1c0a2"},
            {"id": "../escape", "name": "Escape", "repo": "a/b"},
            {"id": "deep", "name": "Deep", "repo": "a/b", "path": "../.."},
            {"id": "shell", "name": "Shell", "repo": "a/b;rm"},
            {"id": "noname", "name": " ", "repo": "a/b"}
        ]}"#;
        let listings = parse(json).unwrap();
        let ids: Vec<&str> = listings.iter().map(|l| l.id.as_str()).collect();
        assert_eq!(ids, ["spotify", "world-clock"]);
        assert_eq!(listings[0].archive_url(), "https://codeload.github.com/getbeamstream/beamstream-spotify/tar.gz/5e1c0a2");
        assert_eq!(listings[1].archive_url(), "https://codeload.github.com/getbeamstream/beamstream/tar.gz/HEAD");
        assert_eq!(listings[1].page_url(), "https://github.com/getbeamstream/beamstream/tree/HEAD/extensions/world-clock");
        assert!(parse("[]").is_err());
    }

    #[test]
    fn searches_name_description_and_author() {
        let store = Store::sample();
        assert_eq!(search(&store.listings, "").len(), 4);
        assert_eq!(search(&store.listings, "volume").len(), 1);
        assert_eq!(search(&store.listings, "getbeamstream uuid").len(), 1);
    }

    #[test]
    fn rows_know_what_is_installed() {
        let mut store = Store::sample();
        store.installing.insert("uuid".into());
        let states: Vec<(String, State)> =
            rows(&store, &["spotify", "uuid"], "").into_iter().map(|r| (r.listing.id, r.state)).collect();
        assert_eq!(
            states,
            [
                ("hello-world".into(), State::Available),
                ("spotify".into(), State::Installed),
                ("uuid".into(), State::Installing),
                ("world-clock".into(), State::Available),
            ]
        );
    }
}
