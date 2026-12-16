//! Text typed in the search field for something other than searching: a search keyword, a snippet's name.

use super::App;
use crate::features::ai::Provider;
use crate::features::preferences as prefs;

/// What the search field is asking for.
#[derive(Clone, Debug, PartialEq)]
pub enum Prompt {
    /// A new keyword for the search engine at this index.
    Keyword(usize),
    /// A name for a new snippet with this text.
    SnippetName(String),
    /// An API key for this provider; the search field hides what is typed.
    ApiKey(Provider),
}

impl App {
    /// Empties the search field to take the answer; the list stays as it is meanwhile.
    pub(super) fn start_prompt(&mut self, prompt: Prompt) {
        self.query.clear();
        self.last_query.clear();
        self.prompt = Some(prompt);
    }

    pub(super) fn cancel_prompt(&mut self) {
        if self.prompt.take().is_some() {
            self.query.clear();
            self.last_query.clear();
        }
    }

    /// Takes what was typed. A refused answer keeps the prompt open, with the reason in the footer.
    pub(super) fn commit_prompt(&mut self) {
        let answer = self.query.trim().to_string();
        let done = match self.prompt.clone() {
            Some(Prompt::Keyword(n)) => self.save_keyword(n, &answer),
            Some(Prompt::SnippetName(text)) => self.save_snippet(&answer, &text),
            Some(Prompt::ApiKey(provider)) => self.save_api_key(provider, &answer),
            None => false,
        };
        if done {
            self.cancel_prompt();
        }
    }

    /// The search field's hint while a prompt is open.
    pub(super) fn prompt_hint(&self) -> Option<String> {
        Some(match self.prompt.as_ref()? {
            Prompt::Keyword(n) => prefs::view::keyword_hint(&self.prefs, *n),
            Prompt::SnippetName(_) => "Name of the new snippet".to_string(),
            Prompt::ApiKey(p) => format!("Paste your {} API key (from {})", p.name(), p.key_page()),
        })
    }

    /// The footer's reminder while a prompt is open.
    pub(super) fn prompt_status(&self) -> Option<&'static str> {
        Some(match self.prompt.as_ref()? {
            Prompt::Keyword(_) => "Type the new keyword, ↩ to save, esc to cancel",
            Prompt::SnippetName(_) => "Type a name for the snippet, ↩ to save, esc to cancel",
            Prompt::ApiKey(_) => "Paste the key, ↩ to save (empty removes it), esc to cancel",
        })
    }

    /// What the lists filter on: nothing while the search field holds a prompt's answer.
    pub(super) fn filter(&self) -> &str {
        if self.prompt.is_some() {
            ""
        } else {
            &self.query
        }
    }
}
