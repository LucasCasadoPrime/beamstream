//! Snippets: saved texts (an address, a signature, a stock reply) pasted in two keys.
//! The text can hold {date}, {time}, {datetime} and {clipboard}, filled in when it is pasted.
//! They are kept in snippets.json, which can also be edited by hand.

pub mod view;

use crate::storage;
use crate::text::matches;
use chrono::{DateTime, Local};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const FILE: &str = "snippets.json";
/// Snippets among the root search's results.
pub const ROOT_LIMIT: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snippet {
    pub name: String,
    pub text: String,
}

pub struct Snippets {
    pub items: Vec<Snippet>,
    /// None keeps them in memory only (screenshot runs, tests).
    dir: Option<PathBuf>,
}

impl Snippets {
    pub fn load(persist: bool) -> Snippets {
        let dir = if persist { storage::dir() } else { None };
        let items = dir.as_deref().and_then(|d| storage::read(d, FILE)).unwrap_or_default();
        Snippets { items, dir }
    }

    #[cfg(test)]
    pub fn with(items: Vec<Snippet>) -> Snippets {
        Snippets { items, dir: None }
    }

    /// Rereads snippets.json, for edits made by hand. A file that can't be read is left alone.
    pub fn reload(&mut self) -> Result<(), String> {
        let Some(dir) = &self.dir else { return Ok(()) };
        if !dir.join(FILE).exists() {
            return Ok(());
        }
        match storage::read(dir, FILE) {
            Some(items) => {
                self.items = items;
                Ok(())
            }
            None => Err("snippets.json has a mistake; the previous snippets are kept".into()),
        }
    }

    pub fn path(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join(FILE))
    }

    /// Adds a snippet at the top, replacing one with the same name.
    pub fn add(&mut self, name: &str, text: &str) {
        self.items.retain(|s| !s.name.eq_ignore_ascii_case(name));
        self.items.insert(0, Snippet { name: name.to_string(), text: text.to_string() });
        self.save();
    }

    pub fn delete(&mut self, snippet: &Snippet) {
        if let Some(i) = self.items.iter().position(|s| s == snippet) {
            self.items.remove(i);
            self.save();
        }
    }

    /// The snippets whose name or text holds every word of `query`, names first.
    pub fn search(&self, query: &str) -> Vec<Snippet> {
        let q = query.trim();
        let (mut by_name, mut by_text): (Vec<&Snippet>, Vec<&Snippet>) = (Vec::new(), Vec::new());
        for s in &self.items {
            if q.is_empty() || matches(q, &s.name) {
                by_name.push(s);
            } else if matches(q, &s.text) {
                by_text.push(s);
            }
        }
        by_name.into_iter().chain(by_text).cloned().collect()
    }

    /// Writes the file if there is none yet, so it can be opened in a text editor.
    pub fn ensure_file(&self) {
        if self.path().is_some_and(|p| !p.exists()) {
            self.save();
        }
    }

    fn save(&self) {
        if let Some(dir) = &self.dir {
            storage::write(dir, FILE, &self.items, true);
        }
    }
}

/// The text with its variables filled in.
pub fn expand(text: &str, now: DateTime<Local>, clipboard: Option<&str>) -> String {
    text.replace("{datetime}", &now.format("%Y-%m-%d %H:%M").to_string())
        .replace("{date}", &now.format("%Y-%m-%d").to_string())
        .replace("{time}", &now.format("%H:%M").to_string())
        .replace("{clipboard}", clipboard.unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn snippet(name: &str, text: &str) -> Snippet {
        Snippet { name: name.into(), text: text.into() }
    }

    #[test]
    fn search_names_first() {
        let mut s = Snippets::with(vec![snippet("Address", "12 rue de la Paix"), snippet("Signature", "Camille, address below")]);
        assert_eq!(s.search("addr").iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Address", "Signature"]);
        assert_eq!(s.search("paix").len(), 1);
        assert_eq!(s.search("").len(), 2);
        s.add("signature", "New");
        assert_eq!(s.items[0], snippet("signature", "New"));
        assert_eq!(s.items.len(), 2);
        s.delete(&snippet("Address", "12 rue de la Paix"));
        assert_eq!(s.items.len(), 1);
    }

    #[test]
    fn variables() {
        let now = Local.with_ymd_and_hms(2026, 11, 22, 9, 5, 0).unwrap();
        assert_eq!(expand("{date} at {time}", now, None), "2026-11-22 at 09:05");
        assert_eq!(expand("{datetime}: {clipboard}", now, Some("hi")), "2026-11-22 09:05: hi");
        assert_eq!(expand("no {variables}", now, None), "no {variables}");
    }
}
