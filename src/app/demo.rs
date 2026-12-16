//! Sample content for screenshot runs, kept in memory only.

use crate::features::clipboard::History;
use crate::features::files::{self, File};
use crate::features::snippets::Snippets;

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

/// A few files under the home folder, instead of indexing the real one.
pub fn fill_files(index: &mut files::Index) {
    let home = dirs::home_dir().unwrap_or_default();
    let files = [
        ("Documents/Projets/beamstream", true, 50),
        ("Documents/Projets/beamstream/README.md", false, 40),
        ("Documents/Quarterly Report.pdf", false, 30),
        ("Downloads/report-draft.docx", false, 20),
        ("Desktop/Screenshot 2026-11-20.png", false, 10),
    ];
    index.set_files(files.into_iter().map(|(p, dir, m)| File::new(home.join(p), dir, m)).collect());
}

pub fn fill_snippets(snippets: &mut Snippets) {
    if snippets.items.is_empty() {
        snippets.add("Thanks", "Thanks for your message, I'll get back to you by {date}.");
        snippets.add("Address", "12 rue de la Paix\n75002 Paris");
        snippets.add("Signature", "Best regards,\nCamille Martin");
    }
}
