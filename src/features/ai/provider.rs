//! Who runs the model: Ollama on this Mac, or Anthropic and OpenAI with the user's API key. Each
//! knows its addresses, headers and formats; the rest of the AI feature only deals with `Provider`.

use super::{anthropic, ollama, openai, Event, Message};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    #[default]
    Ollama,
    Anthropic,
    #[serde(rename = "openai")]
    OpenAi,
}

/// In the order models are listed.
pub const PROVIDERS: [Provider; 3] = [Provider::Ollama, Provider::Anthropic, Provider::OpenAi];

/// The providers that need an API key, in the order Settings shows them.
pub const KEYED: [Provider; 2] = [Provider::Anthropic, Provider::OpenAi];

/// Listing models is quick; a longer wait means the server isn't there.
const LIST_TIMEOUT_SECS: u32 = 5;
/// The longest an answer may take, from the first word to the last.
pub const ANSWER_TIMEOUT_SECS: u32 = 600;

impl Provider {
    pub fn name(self) -> &'static str {
        match self {
            Provider::Ollama => "Ollama",
            Provider::Anthropic => "Claude",
            Provider::OpenAi => "OpenAI",
        }
    }

    /// Where questions go, for the privacy note in the AI view.
    pub fn company(self) -> &'static str {
        match self {
            Provider::Ollama => "this Mac",
            Provider::Anthropic => "Anthropic",
            Provider::OpenAi => "OpenAI",
        }
    }

    /// The keychain account of its API key; None for Ollama, which needs none.
    pub fn key_account(self) -> Option<&'static str> {
        match self {
            Provider::Ollama => None,
            Provider::Anthropic => Some("anthropic"),
            Provider::OpenAi => Some("openai"),
        }
    }

    /// Where to create an API key.
    pub fn key_page(self) -> &'static str {
        match self {
            Provider::Ollama => "ollama.com",
            Provider::Anthropic => "console.anthropic.com",
            Provider::OpenAi => "platform.openai.com",
        }
    }

    /// The start every key of this provider has, to catch something else pasted by mistake.
    pub fn key_prefix(self) -> &'static str {
        match self {
            Provider::Ollama => "",
            Provider::Anthropic => "sk-ant-",
            Provider::OpenAi => "sk-",
        }
    }

    pub fn headers(self, key: Option<&str>) -> Vec<(&'static str, String)> {
        match (self, key) {
            (Provider::Anthropic, Some(key)) => anthropic::headers(key),
            (Provider::OpenAi, Some(key)) => openai::headers(key),
            _ => Vec::new(),
        }
    }

    pub fn models_url(self, ollama_url: &str) -> String {
        match self {
            Provider::Ollama => format!("{}/api/tags", ollama_url.trim_end_matches('/')),
            Provider::Anthropic => format!("{}/models?limit=100", anthropic::API),
            Provider::OpenAi => format!("{}/models", openai::API),
        }
    }

    pub fn chat_url(self, ollama_url: &str) -> String {
        match self {
            Provider::Ollama => format!("{}/api/chat", ollama_url.trim_end_matches('/')),
            Provider::Anthropic => format!("{}/messages", anthropic::API),
            Provider::OpenAi => format!("{}/chat/completions", openai::API),
        }
    }

    pub fn list_timeout(self) -> u32 {
        LIST_TIMEOUT_SECS
    }

    pub fn request_body(self, model: &str, system: &str, messages: &[Message]) -> String {
        match self {
            Provider::Ollama => ollama::request_body(model, system, messages),
            Provider::Anthropic => anthropic::request_body(model, system, messages),
            Provider::OpenAi => openai::request_body(model, system, messages),
        }
    }

    pub fn parse_line(self, line: &str) -> Option<Event> {
        match self {
            Provider::Ollama => ollama::parse_line(line),
            Provider::Anthropic => anthropic::parse_line(line),
            Provider::OpenAi => openai::parse_line(line),
        }
    }

    pub fn parse_models(self, json: &str) -> Option<Vec<String>> {
        match self {
            Provider::Ollama => ollama::parse_models(json),
            Provider::Anthropic => anthropic::parse_models(json),
            Provider::OpenAi => openai::parse_models(json),
        }
    }

    pub fn parse_error(self, body: &str) -> Option<String> {
        match self {
            Provider::Ollama => ollama::parse_error(body),
            Provider::Anthropic => anthropic::parse_error(body),
            Provider::OpenAi => openai::parse_error(body),
        }
    }
}

/// A model and who runs it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Model {
    pub provider: Provider,
    pub name: String,
}
