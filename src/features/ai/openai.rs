//! OpenAI's Chat Completions API, for GPT models: its streamed answer (server-sent events) and model list.

use super::ollama::{wire_messages, WireMessage};
use super::{Event, Message};
use serde::{Deserialize, Serialize};

pub const API: &str = "https://api.openai.com/v1";

pub fn headers(key: &str) -> Vec<(&'static str, String)> {
    vec![("Authorization", format!("Bearer {key}"))]
}

#[derive(Serialize)]
struct Request<'a> {
    model: &'a str,
    messages: Vec<WireMessage<'a>>,
    stream: bool,
}

/// The JSON body of a streamed request, the system prompt as the first message.
pub fn request_body(model: &str, system: &str, messages: &[Message]) -> String {
    let request = Request { model, messages: wire_messages(system, messages), stream: true };
    serde_json::to_string(&request).unwrap_or_default()
}

#[derive(Deserialize)]
struct Chunk {
    #[serde(default)]
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    #[serde(default)]
    delta: Option<Delta>,
}

#[derive(Deserialize)]
struct Delta {
    #[serde(default)]
    content: Option<String>,
}

/// Reads one line of the event stream: `data:` lines carry a chunk, or `[DONE]` at the end.
pub fn parse_line(line: &str) -> Option<Event> {
    let data = line.strip_prefix("data:")?.trim();
    if data == "[DONE]" {
        return Some(Event::Done);
    }
    let chunk: Chunk = serde_json::from_str(data).ok()?;
    let text = chunk.choices.into_iter().next()?.delta?.content?;
    Some(text).filter(|t| !t.is_empty()).map(Event::Text)
}

#[derive(Deserialize)]
struct ModelList {
    data: Vec<ModelInfo>,
}

#[derive(Deserialize)]
struct ModelInfo {
    id: String,
}

/// The chat models among all those listed, which include images, speech and embeddings.
pub fn parse_models(json: &str) -> Option<Vec<String>> {
    let list: ModelList = serde_json::from_str(json).ok()?;
    let not_chat = ["audio", "realtime", "tts", "transcribe", "image", "search", "embedding", "instruct", "moderation"];
    let mut ids: Vec<String> = list
        .data
        .into_iter()
        .map(|m| m.id)
        .filter(|id| id.starts_with("gpt-") || id.starts_with("chatgpt-") || is_reasoning_model(id))
        .filter(|id| !not_chat.iter().any(|word| id.contains(word)))
        .collect();
    // Newest names sort last alphabetically within a family, so the list reads best reversed.
    ids.sort();
    ids.reverse();
    Some(ids)
}

/// o1, o3, o4-mini and the like.
fn is_reasoning_model(id: &str) -> bool {
    let mut chars = id.chars();
    chars.next() == Some('o') && chars.next().is_some_and(|c| c.is_ascii_digit())
}

#[derive(Deserialize)]
struct ErrorAnswer {
    error: ErrorBody,
}

#[derive(Deserialize)]
struct ErrorBody {
    message: String,
}

/// The message of an error answer, such as an invalid key; OpenAI spreads it over several lines.
pub fn parse_error(body: &str) -> Option<String> {
    let answer: ErrorAnswer = serde_json::from_str(body.trim()).ok()?;
    Some(answer.error.message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_system_prompt_first() {
        let body: serde_json::Value = serde_json::from_str(&request_body("gpt-5", "Be brief.", &[Message::user("hi")])).unwrap();
        assert_eq!(body["messages"][0]["role"], "system");
        assert_eq!(body["messages"][1]["content"], "hi");
    }

    #[test]
    fn reads_the_event_stream() {
        let chunk = r#"data: {"id":"c","choices":[{"index":0,"delta":{"content":"Hi"}}]}"#;
        assert_eq!(parse_line(chunk), Some(Event::Text("Hi".into())));
        assert_eq!(parse_line(r#"data: {"id":"c","choices":[{"index":0,"delta":{"role":"assistant"}}]}"#), None);
        assert_eq!(parse_line("data: [DONE]"), Some(Event::Done));
        assert_eq!(parse_line(""), None);
    }

    #[test]
    fn keeps_chat_models_and_reads_errors() {
        let json = r#"{"data":[{"id":"gpt-5"},{"id":"o4-mini"},{"id":"text-embedding-3-small"},{"id":"gpt-4o-audio-preview"},{"id":"dall-e-3"},{"id":"omni-moderation-latest"}]}"#;
        assert_eq!(parse_models(json), Some(vec!["o4-mini".to_string(), "gpt-5".to_string()]));
        let error = "{\n  \"error\": {\n    \"message\": \"Incorrect API key provided\",\n    \"type\": \"invalid_request_error\"\n  }\n}";
        assert_eq!(parse_error(error).as_deref(), Some("Incorrect API key provided"));
    }
}
