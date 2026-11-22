//! Clipboard History: records what you copy and puts it back on demand.

pub mod history;
pub mod settings;
pub mod settings_view;
mod store;
pub mod view;
pub mod watcher;

pub use history::{Entry, History};
pub use settings::PrimaryAction;

use crate::text::matches;
use chrono::TimeZone;

/// The entries matching the search, pinned ones first.
pub fn items(history: &History, query: &str) -> Vec<Entry> {
    let q = query.trim();
    let (mut pinned, rest): (Vec<Entry>, Vec<Entry>) =
        history.entries.iter().filter(|e| q.is_empty() || matches(q, &e.text)).cloned().partition(|e| e.pinned);
    pinned.extend(rest);
    pinned
}

/// The list section an entry belongs to.
pub fn section(entry: &Entry) -> &'static str {
    if entry.pinned {
        return "Pinned";
    }
    let today = chrono::Local::now().date_naive();
    match chrono::Local.timestamp_opt(entry.last_copied, 0).single().map(|d| d.date_naive()) {
        Some(d) if d == today => "Today",
        Some(d) if Some(d) == today.pred_opt() => "Yesterday",
        _ => "Earlier",
    }
}

/// The "Information" rows shown beside the selected entry.
pub fn details(entry: &Entry) -> [(&'static str, String); 5] {
    [
        ("Application", entry.source_app.clone().unwrap_or_else(|| "—".into())),
        ("Content type", "Text".to_string()),
        ("Characters", entry.text.chars().count().to_string()),
        ("Words", entry.text.split_whitespace().count().to_string()),
        ("Last copied", format_time(entry.last_copied)),
    ]
}

fn format_time(ts: i64) -> String {
    match chrono::Local.timestamp_opt(ts, 0).single() {
        Some(d) => d.format("%-d %b %Y at %H:%M").to_string(),
        None => "—".into(),
    }
}
