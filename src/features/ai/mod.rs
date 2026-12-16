//! Asking a language model: a conversation with follow-up questions, and actions on the text selected
//! in the app in front (fix, translate, summarize, rewrite, explain). Models run in Ollama, on this
//! Mac; the provider is kept apart (`ollama`) so hosted ones can be added beside it.

pub mod ollama;
pub mod runner;
pub mod view;

use crate::text::matches;
use serde::{Deserialize, Serialize};

/// How the model is told to behave, before the conversation.
const SYSTEM: &str = "You are a helpful assistant inside Beamstream, a keyboard launcher for macOS. \
Answer in the language of the question. Be concise: short paragraphs, lists when they help, code in fenced blocks.";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    User,
    Assistant,
}

#[derive(Clone, PartialEq, Debug)]
pub struct Message {
    pub role: Role,
    pub text: String,
}

impl Message {
    pub fn user(text: impl Into<String>) -> Message {
        Message { role: Role::User, text: text.into() }
    }

    pub fn assistant(text: impl Into<String>) -> Message {
        Message { role: Role::Assistant, text: text.into() }
    }
}

/// Something to do with the selected text; the answer can replace the selection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Task {
    FixGrammar,
    Translate,
    Summarize,
    Rewrite,
    Explain,
}

pub const TASKS: [Task; 5] = [Task::FixGrammar, Task::Translate, Task::Summarize, Task::Rewrite, Task::Explain];

impl Task {
    pub fn title(self) -> &'static str {
        match self {
            Task::FixGrammar => "Fix Spelling and Grammar",
            Task::Translate => "Translate",
            Task::Summarize => "Summarize",
            Task::Rewrite => "Rewrite",
            Task::Explain => "Explain",
        }
    }

    /// Extra words that find the action, French ones included.
    fn keywords(self) -> &'static str {
        match self {
            Task::FixGrammar => "fix correct proofread spelling grammar corriger orthographe grammaire",
            Task::Translate => "translate english french traduire traduction anglais francais",
            Task::Summarize => "summarize summary tldr resumer resume",
            Task::Rewrite => "rewrite rephrase improve clearer reformuler ameliorer",
            Task::Explain => "explain what means expliquer",
        }
    }

    /// What the model is asked to do with the text.
    fn instruction(self) -> &'static str {
        match self {
            Task::FixGrammar => "Correct the spelling and grammar of the user's text. Keep its language, meaning, tone \
and formatting. Reply with the corrected text only, without quotes or comments.",
            Task::Translate => "Translate the user's text into English; if it is already in English, into French. Keep \
its tone and formatting. Reply with the translation only, without quotes or comments.",
            Task::Summarize => "Summarize the user's text in a few sentences, in its language. Reply with the summary only.",
            Task::Rewrite => "Rewrite the user's text to be clearer and more concise, in its language, keeping its \
meaning. Reply with the new text only, without quotes or comments.",
            Task::Explain => "Explain the user's text simply, in its language: what it means and anything worth knowing.",
        }
    }

    /// Whether the answer is meant to take the place of the selected text.
    pub fn replaces_selection(self) -> bool {
        matches!(self, Task::FixGrammar | Task::Translate | Task::Rewrite)
    }
}

/// The actions to offer for `query` when text is selected: all of them when nothing is typed.
pub fn root_tasks(query: &str) -> Vec<Task> {
    let q = query.trim();
    TASKS.into_iter().filter(|t| q.is_empty() || matches(q, &format!("ai ia {} {}", t.title(), t.keywords()))).collect()
}

/// The question after the "ai" (or "ia") keyword, as in "ai what is a closure".
pub fn keyword_question(query: &str) -> Option<&str> {
    let q = query.trim_start();
    let rest = q.strip_prefix("ai ").or_else(|| q.strip_prefix("ia ")).or_else(|| q.strip_prefix("AI "))?;
    Some(rest.trim()).filter(|r| !r.is_empty())
}

/// The system prompt for a conversation started by `task`, or by a question.
pub fn system_prompt(task: Option<Task>) -> String {
    match task {
        Some(t) => format!("{SYSTEM}\n\n{}", t.instruction()),
        None => SYSTEM.to_string(),
    }
}

/// Where a conversation is.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum State {
    #[default]
    Idle,
    /// Sent; nothing has come back yet.
    Waiting,
    /// The answer is arriving.
    Writing,
    Failed(String),
}

/// The conversation in the AI view: kept while Beamstream runs, replaced by the next new question.
#[derive(Clone, Debug, Default)]
pub struct Conversation {
    pub messages: Vec<Message>,
    /// The action that started it, if any.
    pub task: Option<Task>,
    pub model: String,
    pub state: State,
    /// Changes with each request, so a stopped or replaced answer's late words are dropped.
    pub generation: u64,
}

impl Conversation {
    /// Starts over with a first message. Returns the request's generation.
    pub fn start(&mut self, model: &str, task: Option<Task>, first: &str) -> u64 {
        self.messages = vec![Message::user(first)];
        self.task = task;
        self.model = model.to_string();
        self.send()
    }

    /// Adds a question to the conversation; None while an answer is still coming.
    pub fn follow_up(&mut self, question: &str) -> Option<u64> {
        if self.is_busy() || question.trim().is_empty() {
            return None;
        }
        self.messages.push(Message::user(question.trim()));
        Some(self.send())
    }

    fn send(&mut self) -> u64 {
        self.state = State::Waiting;
        self.generation += 1;
        self.generation
    }

    /// Takes part of the answer to request `generation`. Returns false when that request is no
    /// longer the current one, so the caller stops reading it.
    pub fn receive(&mut self, generation: u64, event: ollama::Event) -> bool {
        if generation != self.generation {
            return false;
        }
        match event {
            ollama::Event::Text(text) => {
                if self.messages.last().map(|m| m.role) != Some(Role::Assistant) {
                    self.messages.push(Message::assistant(""));
                }
                if let Some(last) = self.messages.last_mut() {
                    last.text.push_str(&text);
                }
                self.state = State::Writing;
            }
            ollama::Event::Done => self.state = State::Idle,
            ollama::Event::Failed(e) => self.state = State::Failed(e),
        }
        true
    }

    /// Ends request `generation` with a problem, unless another request replaced it.
    pub fn fail(&mut self, generation: u64, problem: String) {
        if generation == self.generation {
            self.state = State::Failed(problem);
        }
    }

    /// Stops the answer being written; what arrived so far stays.
    pub fn stop(&mut self) {
        if self.is_busy() {
            self.generation += 1;
            self.state = State::Idle;
        }
    }

    pub fn is_busy(&self) -> bool {
        matches!(self.state, State::Waiting | State::Writing)
    }

    /// The latest answer, without the model's private reasoning.
    pub fn answer(&self) -> Option<String> {
        let last = self.messages.last().filter(|m| m.role == Role::Assistant)?;
        Some(visible(&last.text).0.trim().to_string()).filter(|t| !t.is_empty())
    }
}

/// An answer without the reasoning some models write between <think> tags, and whether they are
/// still in the middle of it.
pub fn visible(text: &str) -> (String, bool) {
    let mut shown = String::new();
    let mut rest = text;
    loop {
        match rest.find("<think>") {
            Some(start) => {
                shown.push_str(&rest[..start]);
                match rest[start..].find("</think>") {
                    Some(end) => rest = &rest[start + end + "</think>".len()..],
                    None => return (shown, true),
                }
            }
            None => {
                shown.push_str(rest);
                return (shown, false);
            }
        }
    }
}

/// The installed models, as last checked.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Models {
    #[default]
    Unknown,
    /// Nothing answers at the Ollama address.
    NotRunning,
    Failed(String),
    Ready(Vec<String>),
}

impl Models {
    pub fn list(&self) -> &[String] {
        match self {
            Models::Ready(list) => list,
            _ => &[],
        }
    }
}

/// The model to use: the saved one when it is installed, else the first installed.
pub fn choose_model(saved: &str, installed: &[String]) -> Option<String> {
    let same = |name: &String| name == saved || name.strip_suffix(":latest") == Some(saved);
    installed.iter().find(|n| !saved.is_empty() && same(n)).or_else(|| installed.first()).cloned()
}

/// The AI part of the preferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Where Ollama listens.
    pub ollama_url: String,
    /// The chosen model; empty for the first installed.
    pub model: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { ollama_url: ollama::DEFAULT_URL.to_string(), model: String::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ollama::Event;

    #[test]
    fn a_conversation_takes_its_answer_and_follow_ups() {
        let mut c = Conversation::default();
        let first = c.start("gemma3:4b", None, "What is Rust?");
        assert_eq!(c.state, State::Waiting);
        assert!(c.follow_up("more").is_none(), "no follow-up while answering");
        assert!(c.receive(first, Event::Text("A ".into())));
        assert!(c.receive(first, Event::Text("language.".into())));
        assert_eq!(c.state, State::Writing);
        assert!(c.receive(first, Event::Done));
        assert_eq!(c.answer().as_deref(), Some("A language."));
        let second = c.follow_up("Who made it?").unwrap();
        assert_eq!(c.messages.len(), 3);
        assert!(!c.receive(first, Event::Text("late".into())), "an old request is dropped");
        c.stop();
        assert_eq!(c.state, State::Idle);
        assert!(!c.receive(second, Event::Text("after stop".into())));
        assert_eq!(c.answer(), None, "the last message is the question");
    }

    #[test]
    fn failures_belong_to_their_request() {
        let mut c = Conversation::default();
        let old = c.start("m", None, "a");
        let new = c.start("m", None, "b");
        c.fail(old, "gone".into());
        assert_eq!(c.state, State::Waiting);
        c.fail(new, "Ollama isn't running".into());
        assert_eq!(c.state, State::Failed("Ollama isn't running".into()));
    }

    #[test]
    fn hides_reasoning() {
        assert_eq!(visible("<think>hmm</think>Paris."), ("Paris.".into(), false));
        assert_eq!(visible("<think>still thinking"), (String::new(), true));
        assert_eq!(visible("plain"), ("plain".into(), false));
    }

    #[test]
    fn finds_actions_and_questions() {
        assert_eq!(root_tasks(""), TASKS);
        assert_eq!(root_tasks("tradu"), [Task::Translate]);
        assert_eq!(root_tasks("corriger"), [Task::FixGrammar]);
        assert_eq!(root_tasks("résumer"), [Task::Summarize]);
        assert_eq!(keyword_question("ai what is a closure"), Some("what is a closure"));
        assert_eq!(keyword_question("ia c'est quoi"), Some("c'est quoi"));
        assert_eq!(keyword_question("ai "), None);
        assert_eq!(keyword_question("airdrop"), None);
    }

    #[test]
    fn chooses_the_saved_model_when_installed() {
        let installed = vec!["gemma3:4b".to_string(), "llama3.2:latest".to_string()];
        assert_eq!(choose_model("llama3.2", &installed).as_deref(), Some("llama3.2:latest"));
        assert_eq!(choose_model("gone", &installed).as_deref(), Some("gemma3:4b"));
        assert_eq!(choose_model("", &installed).as_deref(), Some("gemma3:4b"));
        assert_eq!(choose_model("x", &[]), None);
    }
}
