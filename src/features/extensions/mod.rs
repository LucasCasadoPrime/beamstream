//! Extensions: anyone can add results and actions to Beamstream with a folder holding an
//! extension.json and a command in any language. The command gets the query and prints results
//! as JSON; docs/extensions.md describes the format, and extensions/ in the repository has examples.
//!
//! Installed extensions live in ~/Library/Application Support/Beamstream/extensions/, one folder each.

pub mod manifest;
pub mod protocol;
pub mod runner;
pub mod view;

pub use manifest::Extension;
pub use protocol::{Item, Kind};

use crate::storage;
use crate::text::matches;
use std::path::PathBuf;

/// Results of a keyword's extension among the root search's.
pub const ROOT_LIMIT: usize = 8;

/// Where installed extensions are looked for.
pub fn dir() -> Option<PathBuf> {
    storage::dir().map(|d| d.join("extensions"))
}

/// The extensions whose name or description holds every word of `query`; all of them when it is empty.
pub fn search<'a>(extensions: &'a [Extension], query: &str) -> Vec<&'a Extension> {
    let q = query.trim();
    extensions
        .iter()
        .filter(|e| q.is_empty() || matches(q, &format!("{} {} extension", e.manifest.name, e.manifest.description)))
        .collect()
}

/// The extension whose keyword starts `query`, followed by a space, and the rest: "time paris".
pub fn route<'a>(query: &'a str, extensions: &'a [Extension]) -> Option<(&'a Extension, &'a str)> {
    let q = query.trim_start();
    let (keyword, rest) = q.split_once(char::is_whitespace)?;
    let ext = extensions.iter().find(|e| e.manifest.keyword.as_deref().is_some_and(|k| k.eq_ignore_ascii_case(keyword)))?;
    Some((ext, rest.trim()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use manifest::Manifest;

    fn extension(name: &str, keyword: Option<&str>) -> Extension {
        let manifest = Manifest {
            name: name.into(),
            description: "Times around the world".into(),
            keyword: keyword.map(String::from),
            icon: None,
            command: "true".into(),
        };
        Extension { id: name.to_lowercase(), dir: PathBuf::new(), manifest }
    }

    #[test]
    fn keyword_routing_and_search() {
        let all = [extension("Clock", Some("time")), extension("Hello", None)];
        let (ext, rest) = route("time  new york ", &all).unwrap();
        assert_eq!((ext.id.as_str(), rest), ("clock", "new york"));
        assert_eq!(route("TIME ", &all).map(|(e, r)| (e.id.as_str(), r)), Some(("clock", "")));
        assert!(route("time", &all).is_none());
        assert!(route("timer 5", &all).is_none());
        assert_eq!(search(&all, "world").len(), 2);
        assert_eq!(search(&all, "hello").len(), 1);
        assert_eq!(search(&all, "").len(), 2);
    }
}
