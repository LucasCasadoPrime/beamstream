//! Anthropic's Messages API, for Claude models: its streamed answer (server-sent events) and model list.

use super::ollama::{role_name, WireMessage};
use super::{Event, Message};
use serde::{Deserialize, Serialize};

pub const API: &str = "https://api.anthropic.com/v1";
const VERSION: &str = "2023-06-01";
/// Room for a long answer; the model stops earlier when it is done.
const MAX_TOKENS: u32 = 8192;

/// The headers every request carries.
pub fn headers(key: &str) -> Vec<(&'static str, String)> {
    vec![("x-api-key", key.to_string()), ("anthropic-version", VERSION.to_string())]
}

#[derive(Serialize)]
struct Request<'a> {
    model: &'a str,
    max_tokens: u32,
    system: &'a str,
    messages: Vec<WireMessage<'a>>,
    stream: bool,
}

/// The JSON body of a streamed request; the system prompt has a field of its own.
pub fn request_body(model: &str, system: &str, messages: &[Message]) -> String {
    let messages = messages.iter().map(|m| WireMessage { role: role_name(m.role), content: &m.text }).collect();
    let request = Request { model, max_tokens: MAX_TOKENS, system, messages, stream: true };
    serde_json::to_string(&request).unwrap_or_default()
}

#[derive(Deserialize)]
struct StreamEvent {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    delta: Option<Delta>,
    #[serde(default)]
    error: Option<ErrorBody>,
}

#[derive(Deserialize)]
struct Delta {
    #[serde(default)]
    text: Option<String>,
}

#[derive(Deserialize)]
struct ErrorBody {
    message: String,
}

/// Reads one line of the event stream: only its `data:` lines say something.
pub fn parse_line(line: &str) -> Option<Event> {
    let data = line.strip_prefix("data:")?.trim();
    let event: StreamEvent = serde_json::from_str(data).ok()?;
    match event.kind.as_str() {
        "content_block_delta" => event.delta.and_then(|d| d.text).filter(|t| !t.is_empty()).map(Event::Text),
        "message_stop" => Some(Event::Done),
        "error" => Some(Event::Failed(event.error.map_or_else(|| "Claude stopped".to_string(), |e| e.message))),
        _ => None,
    }
}

#[derive(Deserialize)]
struct ModelList {
    data: Vec<ModelInfo>,
}

#[derive(Deserialize)]
struct ModelInfo {
    id: String,
}

/// The models the key can use, newest first as the API lists them.
pub fn parse_models(json: &str) -> Option<Vec<String>> {
    let list: ModelList = serde_json::from_str(json).ok()?;
    Some(list.data.into_iter().map(|m| m.id).collect())
}

/// The message of an error answer, such as an invalid key.
pub fn parse_error(body: &str) -> Option<String> {
    let event: StreamEvent = serde_json::from_str(body.trim()).ok()?;
    event.error.map(|e| e.message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puts_the_system_prompt_apart() {
        let body: serde_json::Value =
            serde_json::from_str(&request_body("claude-sonnet-5-5", "Be brief.", &[Message::user("hi")])).unwrap();
        assert_eq!(body["system"], "Be brief.");
        assert_eq!(body["messages"][0]["role"], "user");
        assert_eq!(body["stream"], true);
        assert!(body["max_tokens"].as_u64().unwrap() > 0);
    }

    #[test]
    fn reads_the_event_stream() {
        let delta = r#"data: {"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"Hi"}}"#;
        assert_eq!(parse_line(delta), Some(Event::Text("Hi".into())));
        assert_eq!(parse_line("event: content_block_delta"), None);
        assert_eq!(parse_line(r#"data: {"type":"ping"}"#), None);
        assert_eq!(parse_line(r#"data: {"type":"message_stop"}"#), Some(Event::Done));
        let overloaded = r#"data: {"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#;
        assert_eq!(parse_line(overloaded), Some(Event::Failed("Overloaded".into())));
    }

    #[test]
    fn reads_models_and_errors() {
        let json = r#"{"data":[{"type":"model","id":"claude-opus-5-5","display_name":"Claude Opus 5.5"}],"has_more":false}"#;
        assert_eq!(parse_models(json), Some(vec!["claude-opus-5-5".to_string()]));
        let error = r#"{"type":"error","error":{"type":"authentication_error","message":"invalid x-api-key"}}"#;
        assert_eq!(parse_error(error).as_deref(), Some("invalid x-api-key"));
    }
}
