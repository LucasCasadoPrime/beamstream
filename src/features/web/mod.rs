//! Web searches and quick links: "g rust egui" searches Google, "gh beamstream" GitHub.
//! The engines and their keywords are part of the preferences.

pub mod view;

use serde::{Deserialize, Serialize};

/// Where the search terms go in an engine's address.
const TERMS: &str = "{query}";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Engine {
    /// Typed first in the search field: "g", "yt".
    pub keyword: String,
    pub name: String,
    /// The address to open, with "{query}" replaced by the search terms. Without it, a quick link.
    pub url: String,
}

impl Engine {
    fn new(keyword: &str, name: &str, url: &str) -> Engine {
        Engine { keyword: keyword.into(), name: name.into(), url: url.into() }
    }

    /// The site's address without a search ("https://github.com"), opened when no terms are typed.
    pub fn home(&self) -> &str {
        let after_scheme = self.url.find("://").map_or(0, |i| i + 3);
        let end = self.url[after_scheme..].find('/').map_or(self.url.len(), |i| after_scheme + i);
        &self.url[..end]
    }

    /// The site's name as shown: "google.com".
    pub fn site(&self) -> &str {
        let home = self.home();
        let host = home.find("://").map_or(home, |i| &home[i + 3..]);
        host.strip_prefix("www.").unwrap_or(host)
    }

    pub fn takes_terms(&self) -> bool {
        self.url.contains(TERMS)
    }
}

pub fn default_engines() -> Vec<Engine> {
    vec![
        Engine::new("g", "Google", "https://www.google.com/search?q={query}"),
        Engine::new("gh", "GitHub", "https://github.com/search?q={query}"),
        Engine::new("yt", "YouTube", "https://www.youtube.com/results?search_query={query}"),
        Engine::new("w", "Wikipedia", "https://en.wikipedia.org/w/index.php?search={query}"),
        Engine::new("ddg", "DuckDuckGo", "https://duckduckgo.com/?q={query}"),
        Engine::new("maps", "Google Maps", "https://www.google.com/maps/search/{query}"),
    ]
}

#[derive(Clone, Debug, PartialEq)]
pub struct Search {
    pub engine: Engine,
    pub terms: String,
}

impl Search {
    pub fn url(&self) -> String {
        if !self.engine.takes_terms() {
            return self.engine.url.clone();
        }
        if self.terms.is_empty() {
            return self.engine.home().to_string();
        }
        self.engine.url.replace(TERMS, &encode(&self.terms))
    }

    /// The row's title: "Search Google for “rust egui”", or "Open Google" before anything is typed.
    pub fn title(&self) -> String {
        if !self.engine.takes_terms() || self.terms.is_empty() {
            format!("Open {}", self.engine.name)
        } else {
            format!("Search {} for “{}”", self.engine.name, self.terms)
        }
    }
}

/// The search `query` asks for when its first word is an engine's keyword ("g rust egui").
pub fn parse(query: &str, engines: &[Engine]) -> Option<Search> {
    let q = query.trim_start();
    let (keyword, terms) = q.split_once(char::is_whitespace).unwrap_or((q, ""));
    let engine = engines.iter().find(|e| !e.keyword.is_empty() && e.keyword.eq_ignore_ascii_case(keyword))?;
    Some(Search { engine: engine.clone(), terms: terms.trim().to_string() })
}

/// The whole query searched with the first engine, offered after the other results.
pub fn fallback(query: &str, engines: &[Engine]) -> Option<Search> {
    let terms = query.trim();
    let engine = engines.iter().find(|e| e.takes_terms())?;
    (!terms.is_empty()).then(|| Search { engine: engine.clone(), terms: terms.to_string() })
}

/// Why `keyword` can't be given to the engine at `index`, if it can't.
pub fn keyword_problem(keyword: &str, engines: &[Engine], index: usize) -> Option<String> {
    if keyword.is_empty() || keyword.contains(char::is_whitespace) {
        return Some("A keyword is one word, without spaces".into());
    }
    engines
        .iter()
        .enumerate()
        .find(|(i, e)| *i != index && e.keyword.eq_ignore_ascii_case(keyword))
        .map(|(_, e)| format!("“{keyword}” is already the keyword for {}", e.name))
}

/// Percent-encodes everything but unreserved characters, as search addresses expect.
fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_searches() {
        let engines = default_engines();
        let s = parse("g rust  egui", &engines).unwrap();
        assert_eq!(s.engine.name, "Google");
        assert_eq!(s.url(), "https://www.google.com/search?q=rust%20%20egui");
        assert_eq!(s.title(), "Search Google for “rust  egui”");
        let home = parse("GH", &engines).unwrap();
        assert_eq!(home.url(), "https://github.com");
        assert_eq!(home.title(), "Open GitHub");
        assert_eq!((s.engine.site(), home.engine.site()), ("google.com", "github.com"));
        assert_eq!(parse("yt café", &engines).unwrap().url(), "https://www.youtube.com/results?search_query=caf%C3%A9");
        assert!(parse("gx rust", &engines).is_none());
        assert!(parse("google", &engines).is_none());
    }

    #[test]
    fn fallback_and_keywords() {
        let engines = default_engines();
        assert_eq!(fallback(" notes app ", &engines).unwrap().terms, "notes app");
        assert!(fallback("  ", &engines).is_none());
        assert!(keyword_problem("y t", &engines, 0).is_some());
        assert!(keyword_problem("gh", &engines, 0).is_some());
        assert!(keyword_problem("gh", &engines, 1).is_none());
        assert!(keyword_problem("goo", &engines, 0).is_none());
    }
}
