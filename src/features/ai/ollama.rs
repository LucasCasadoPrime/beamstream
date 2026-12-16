//! Ollama's API (ollama.com), which runs models on this Mac: its chat stream and model list.

use super::{Event, Message, Role};
use serde::{Deserialize, Serialize};

/// Where Ollama listens unless the preferences say otherwise.
pub const DEFAULT_URL: &str = "http://localhost:11434";

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<WireMessage<'a>>,
    stream: bool,
}

#[derive(Serialize)]
pub(super) struct WireMessage<'a> {
    pub role: &'a str,
    pub content: &'a str,
}

/// The conversation as `role` and `content` pairs, which Ollama and OpenAI share.
pub(super) fn wire_messages<'a>(system: &'a str, messages: &'a [Message]) -> Vec<WireMessage<'a>> {
    let mut wire = vec![WireMessage { role: "system", content: system }];
    wire.extend(messages.iter().map(|m| WireMessage { role: role_name(m.role), content: &m.text }));
    wire
}

pub(super) fn role_name(role: Role) -> &'static str {
    match role {
        Role::User => "user",
        Role::Assistant => "assistant",
    }
}

/// The JSON body of a streamed chat request.
pub fn request_body(model: &str, system: &str, messages: &[Message]) -> String {
    let request = ChatRequest { model, messages: wire_messages(system, messages), stream: true };
    serde_json::to_string(&request).unwrap_or_default()
}

#[derive(Deserialize)]
struct Line {
    #[serde(default)]
    message: Option<LineMessage>,
    #[serde(default)]
    done: bool,
    #[serde(default)]
    error: Option<String>,
}

#[derive(Deserialize)]
struct LineMessage {
    #[serde(default)]
    content: String,
}

/// Reads one line of Ollama's answer stream (one JSON object per line); None for a line that says nothing.
pub fn parse_line(line: &str) -> Option<Event> {
    let line: Line = serde_json::from_str(line.trim()).ok()?;
    if let Some(error) = line.error {
        return Some(Event::Failed(error));
    }
    if line.done {
        return Some(Event::Done);
    }
    line.message.map(|m| m.content).filter(|t| !t.is_empty()).map(Event::Text)
}

#[derive(Deserialize)]
struct Tags {
    models: Vec<Tag>,
}

#[derive(Deserialize)]
struct Tag {
    name: String,
}

/// The installed models that can chat, from /api/tags; embedding models only turn text into numbers.
pub fn parse_models(json: &str) -> Option<Vec<String>> {
    let tags: Tags = serde_json::from_str(json).ok()?;
    Some(tags.models.into_iter().map(|t| t.name).filter(|n| !n.to_lowercase().contains("embed")).collect())
}

/// The message of an error answer.
pub fn parse_error(body: &str) -> Option<String> {
    let line: Line = serde_json::from_str(body.trim()).ok()?;
    line.error
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_chat_request_with_the_system_prompt_first() {
        let messages = [Message::user("hi \"there\""), Message::assistant("hello")];
        let body: serde_json::Value = serde_json::from_str(&request_body("gemma3:4b", "Be brief.", &messages)).unwrap();
        assert_eq!(body["model"], "gemma3:4b");
        assert_eq!(body["stream"], true);
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][1]["content"], "hi \"there\"");
        assert_eq!(body["messages"][2]["role"], "assistant");
    }

    #[test]
    fn reads_the_answer_stream() {
        let text = r#"{"model":"m","message":{"role":"assistant","content":"Hel"},"done":false}"#;
        assert_eq!(parse_line(text), Some(Event::Text("Hel".into())));
        assert_eq!(parse_line(r#"{"model":"m","message":{"role":"assistant","content":""},"done":true}"#), Some(Event::Done));
        assert_eq!(parse_line(r#"{"error":"model 'x' not found"}"#), Some(Event::Failed("model 'x' not found".into())));
        assert_eq!(parse_line(""), None);
        assert_eq!(parse_error(r#"{"error":"model 'x' not found"}"#).as_deref(), Some("model 'x' not found"));
    }

    #[test]
    fn lists_chat_models_only() {
        let json = r#"{"models":[{"name":"gemma3:4b","size":1},{"name":"hf.co/Qwen/Qwen3-Embedding-4B-GGUF:Q4_K_M"},{"name":"nomic-embed-text:latest"}]}"#;
        assert_eq!(parse_models(json), Some(vec!["gemma3:4b".to_string()]));
        assert_eq!(parse_models("{}"), None);
    }
}
