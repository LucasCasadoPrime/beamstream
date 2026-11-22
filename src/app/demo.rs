//! Sample content for screenshot runs, kept in memory only.

use crate::features::clipboard::History;

pub const SELECTION: &str = "the quick brown fox";
pub const FRONT_APP: &str = "TextEdit";

/// Adds a few copies when the history is empty, so the clipboard view has something to show.
pub fn fill(history: &mut History) {
    if !history.entries.is_empty() {
        return;
    }
    for (text, app) in [
        ("Meeting notes: launch review moved to Thursday 10:00", "Notes"),
        ("https://example.com/docs/getting-started", "Safari"),
        ("fn main() {\n    println!(\"hello\");\n}", "Terminal"),
        ("The quick brown fox jumps over the lazy dog", "TextEdit"),
    ] {
        history.add(text.to_string(), Some(app.to_string()));
    }
}
