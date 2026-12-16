//! Asking a language model: a conversation with follow-up questions, and actions on the text selected
//! in the app in front (fix, translate, summarize, rewrite, explain). Models run in Ollama on this
//! Mac, or at Anthropic and OpenAI with the user's API key (`provider`).

pub mod anthropic;
pub mod http;
pub mod ollama;
pub mod openai;
pub mod provider;
pub mod runner;
pub mod view;

pub use provider::{Model, Provider, KEYED, PROVIDERS};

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

/// One piece of a streamed answer, whichever the provider.
#[derive(Debug, PartialEq)]
pub enum Event {
    /// More of the answer.
    Text(String),
    Done,
    Failed(String),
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
    /// The model answering; None before the first question.
    pub model: Option<Model>,
    pub state: State,
    /// Changes with each request, so a stopped or replaced answer's late words are dropped.
    pub generation: u64,
}

impl Conversation {
    /// Starts over with a first message. Returns the request's generation.
    pub fn start(&mut self, model: Model, task: Option<Task>, first: &str) -> u64 {
        self.messages = vec![Message::user(first)];
        self.task = task;
        self.model = Some(model);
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
    pub fn receive(&mut self, generation: u64, event: Event) -> bool {
        if generation != self.generation {
            return false;
        }
        match event {
            Event::Text(text) => {
                if self.messages.last().map(|m| m.role) != Some(Role::Assistant) {
                    self.messages.push(Message::assistant(""));
                }
                if let Some(last) = self.messages.last_mut() {
                    last.text.push_str(&text);
                }
                self.state = State::Writing;
            }
            Event::Done => self.state = State::Idle,
            Event::Failed(e) => self.state = State::Failed(e),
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

/// A provider's models, as last checked.
#[derive(Clone, PartialEq, Debug, Default)]
pub enum Status {
    #[default]
    Unknown,
    /// Nothing answers at the Ollama address.
    NotRunning,
    /// No API key saved for this provider.
    NoKey,
    Failed(String),
    Ready(Vec<String>),
}

impl Status {
    pub fn list(&self) -> &[String] {
        match self {
            Status::Ready(list) => list,
            _ => &[],
        }
    }
}

/// Every provider's models.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Models {
    pub ollama: Status,
    pub anthropic: Status,
    pub openai: Status,
}

impl Models {
    pub fn status(&self, provider: Provider) -> &Status {
        match provider {
            Provider::Ollama => &self.ollama,
            Provider::Anthropic => &self.anthropic,
            Provider::OpenAi => &self.openai,
        }
    }

    pub fn set(&mut self, provider: Provider, status: Status) {
        match provider {
            Provider::Ollama => self.ollama = status,
            Provider::Anthropic => self.anthropic = status,
            Provider::OpenAi => self.openai = status,
        }
    }

    /// All the models that can answer: Ollama's first, then Claude's, then OpenAI's.
    pub fn all(&self) -> Vec<Model> {
        PROVIDERS
            .into_iter()
            .flat_map(|p| self.status(p).list().iter().map(move |name| Model { provider: p, name: name.clone() }))
            .collect()
    }
}

/// The model to use: the saved one when it can answer, else the first that can.
pub fn choose_model(saved: &Settings, models: &Models) -> Option<Model> {
    let all = models.all();
    let same = |m: &&Model| {
        m.provider == saved.provider && (m.name == saved.model || m.name.strip_suffix(":latest") == Some(&saved.model))
    };
    all.iter().find(|m| !saved.model.is_empty() && same(m)).or_else(|| all.first()).cloned()
}

/// The AI part of the preferences.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Where Ollama listens.
    pub ollama_url: String,
    /// Who runs the chosen model.
    pub provider: Provider,
    /// The chosen model; empty for the first that can answer.
    pub model: String,
}

impl Default for Settings {
    fn default() -> Self {
        Settings { ollama_url: ollama::DEFAULT_URL.to_string(), provider: Provider::Ollama, model: String::new() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gemma() -> Model {
        Model { provider: Provider::Ollama, name: "gemma3:4b".into() }
    }

    #[test]
    fn a_conversation_takes_its_answer_and_follow_ups() {
        let mut c = Conversation::default();
        let first = c.start(gemma(), None, "What is Rust?");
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
        let old = c.start(gemma(), None, "a");
        let new = c.start(gemma(), None, "b");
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
    fn chooses_the_saved_model_when_it_can_answer() {
        let models = Models {
            ollama: Status::Ready(vec!["gemma3:4b".into(), "llama3.2:latest".into()]),
            anthropic: Status::Ready(vec!["claude-sonnet-5-5".into()]),
            openai: Status::NoKey,
        };
        let saved = |provider, model: &str| Settings { provider, model: model.into(), ..Settings::default() };
        let chosen = |s: Settings| choose_model(&s, &models).map(|m| (m.provider, m.name));
        assert_eq!(chosen(saved(Provider::Ollama, "llama3.2")), Some((Provider::Ollama, "llama3.2:latest".into())));
        assert_eq!(chosen(saved(Provider::Anthropic, "claude-sonnet-5-5")), Some((Provider::Anthropic, "claude-sonnet-5-5".into())));
        assert_eq!(chosen(saved(Provider::Ollama, "gone")), Some((Provider::Ollama, "gemma3:4b".into())));
        assert_eq!(chosen(saved(Provider::OpenAi, "gpt-5")), Some((Provider::Ollama, "gemma3:4b".into())));
        assert_eq!(choose_model(&Settings::default(), &Models::default()), None);
        assert_eq!(models.all().len(), 3);
    }
}
