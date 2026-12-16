//! Snippet actions: pasting one with its variables filled in, saving new ones, editing the file.

use super::prompt::Prompt;
use super::App;
use crate::features::snippets::{self, Snippet};

impl App {
    pub(super) fn snippet_items(&self) -> Vec<Snippet> {
        self.snippets.search(self.filter())
    }

    /// Pastes the snippet into the app in front, or with `copy` only copies it.
    pub(super) fn use_snippet(&mut self, snippet: &Snippet, copy: bool) {
        let text = snippets::expand(&snippet.text, chrono::Local::now(), clipboard_text().as_deref());
        if copy {
            self.put_text(&text, false);
        } else {
            self.paste_text(&text);
        }
    }

    /// ⌘N: asks a name for a snippet holding the clipboard's text.
    pub(super) fn new_snippet_from_clipboard(&mut self) {
        match clipboard_text().filter(|t| !t.trim().is_empty()) {
            Some(text) => self.start_prompt(Prompt::SnippetName(text)),
            None => self.say("Copy the snippet's text first, then press ⌘N"),
        }
    }

    /// ⌘S in the clipboard history: asks a name for a snippet holding the selected entry.
    pub(super) fn save_entry_as_snippet(&mut self) {
        if let Some(entry) = self.shown_clipboard().get(self.list.selected) {
            let text = entry.text.clone();
            self.start_prompt(Prompt::SnippetName(text));
        }
    }

    /// Answers the snippet name prompt. Returns false, with the reason in the footer, for an empty name.
    pub(super) fn save_snippet(&mut self, name: &str, text: &str) -> bool {
        if name.is_empty() {
            self.say("Type a name for the snippet");
            return false;
        }
        self.snippets.add(name, text);
        self.say(format!("Saved snippet “{name}”"));
        true
    }

    pub(super) fn delete_snippet(&mut self) {
        if let Some(snippet) = self.snippet_items().get(self.list.selected) {
            self.snippets.delete(snippet);
            self.say("Snippet deleted");
        }
    }

    /// Opens snippets.json in the default text editor; changes are picked up when Beamstream next opens.
    pub(super) fn edit_snippets_file(&mut self) {
        self.snippets.ensure_file();
        #[cfg(target_os = "macos")]
        if let Some(path) = self.snippets.path() {
            let _ = std::process::Command::new("open").arg("-t").arg(path).spawn();
            self.hide();
        }
    }

    /// Takes in edits made to snippets.json while Beamstream was hidden.
    pub(super) fn reload_snippets(&mut self) {
        if let Err(problem) = self.snippets.reload() {
            self.say(problem);
        }
    }
}

fn clipboard_text() -> Option<String> {
    #[cfg(target_os = "macos")]
    return crate::platform::read_clipboard().text;
    #[cfg(not(target_os = "macos"))]
    None
}
