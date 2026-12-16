//! Sample content for screenshot runs, kept in memory only.

use super::shared::Shared;
use crate::features::ai::{Event, Model, Provider, Status};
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

/// Models from Ollama and Claude, no OpenAI key, and a finished conversation, for the AI view and Settings.
pub fn fill_ai(shared: &Shared) {
    {
        let mut models = shared.ai_models.lock().unwrap();
        models.ollama = Status::Ready(vec!["gemma3:4b".into(), "llama3.2:3b".into()]);
        models.anthropic = Status::Ready(vec!["claude-opus-5-5".into(), "claude-sonnet-5-5".into()]);
        models.openai = Status::NoKey;
    }
    let mut c = shared.ai.lock().unwrap();
    let model = Model { provider: Provider::Ollama, name: "gemma3:4b".into() };
    let generation = c.start(model, None, "How do I read a file line by line in Rust?");
    let answer = "Use a **BufReader** and its `lines()` method:\n\n```rust\nuse std::fs::File;\nuse std::io::{BufRead, BufReader};\n\nlet file = File::open(\"notes.txt\")?;\nfor line in BufReader::new(file).lines() {\n    println!(\"{}\", line?);\n}\n```\n\n- `lines()` yields each line without its newline.\n- Each line is a `Result`, since reading can fail.";
    c.receive(generation, Event::Text(answer.into()));
    c.receive(generation, Event::Done);
}
