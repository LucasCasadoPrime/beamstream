//! Talking to Ollama (ollama.com), which runs models on this Mac: the installed models, and a chat
//! answer streamed as it is written. Requests go through `curl`, as the exchange rates do.

use super::{Message, Role};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

/// Where Ollama listens unless the preferences say otherwise.
pub const DEFAULT_URL: &str = "http://localhost:11434";
/// Listing models is quick when Ollama runs; a longer wait means it doesn't.
const LIST_TIMEOUT_SECS: &str = "2";
/// The longest an answer may take, from the first word to the last.
const ANSWER_TIMEOUT_SECS: &str = "600";
/// curl's exit code when nothing listens at the address.
const CURL_COULD_NOT_CONNECT: i32 = 7;

#[derive(Serialize)]
struct ChatRequest<'a> {
    model: &'a str,
    messages: Vec<WireMessage<'a>>,
    stream: bool,
}

#[derive(Serialize)]
struct WireMessage<'a> {
    role: &'a str,
    content: &'a str,
}

/// The JSON body of a streamed chat request.
pub fn request_body(model: &str, system: &str, messages: &[Message]) -> String {
    let mut wire = vec![WireMessage { role: "system", content: system }];
    wire.extend(messages.iter().map(|m| WireMessage {
        role: match m.role {
            Role::User => "user",
            Role::Assistant => "assistant",
        },
        content: &m.text,
    }));
    serde_json::to_string(&ChatRequest { model, messages: wire, stream: true }).unwrap_or_default()
}

/// One line of a streamed answer.
#[derive(Debug, PartialEq)]
pub enum Event {
    /// More of the answer.
    Text(String),
    Done,
    Failed(String),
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

/// Reads one line of Ollama's answer stream; None for a line that says nothing.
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

/// Why a request got no answer.
#[derive(Debug, PartialEq)]
pub enum Problem {
    /// Nothing listens at the address: Ollama isn't running, or isn't installed.
    NotRunning,
    Other(String),
}

/// The models installed in the Ollama at `url`.
pub fn list_models(url: &str) -> Result<Vec<String>, Problem> {
    let out = Command::new("curl")
        .args(["-sS", "--max-time", LIST_TIMEOUT_SECS, &format!("{}/api/tags", url.trim_end_matches('/'))])
        .output()
        .map_err(|e| Problem::Other(e.to_string()))?;
    if !out.status.success() {
        return Err(curl_problem(out.status.code(), &String::from_utf8_lossy(&out.stderr)));
    }
    parse_models(&String::from_utf8_lossy(&out.stdout)).ok_or_else(|| Problem::Other("Unexpected answer from Ollama".into()))
}

/// Sends a chat request and calls `on_event` for each part of the answer as it arrives. Stops early,
/// ending curl, when `on_event` returns false.
pub fn stream(url: &str, body: &str, mut on_event: impl FnMut(Event) -> bool) -> Result<(), Problem> {
    let mut child = Command::new("curl")
        .args(["-sSN", "--max-time", ANSWER_TIMEOUT_SECS, "-H", "Content-Type: application/json"])
        // The body goes through stdin, so nothing typed ever becomes part of the command.
        .args(["--data-binary", "@-", &format!("{}/api/chat", url.trim_end_matches('/'))])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| Problem::Other(e.to_string()))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(body.as_bytes());
    }
    let mut ended = false;
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            let Some(event) = parse_line(&line) else { continue };
            ended = matches!(event, Event::Done | Event::Failed(_));
            if !on_event(event) || ended {
                break;
            }
        }
    }
    if !ended {
        // Stopped by the caller, or the stream ended early: curl's exit code says which.
        if let Ok(None) = child.try_wait() {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(());
        }
    }
    let output = child.wait_with_output().map_err(|e| Problem::Other(e.to_string()))?;
    if !ended && !output.status.success() {
        return Err(curl_problem(output.status.code(), &String::from_utf8_lossy(&output.stderr)));
    }
    Ok(())
}

fn curl_problem(code: Option<i32>, stderr: &str) -> Problem {
    if code == Some(CURL_COULD_NOT_CONNECT) {
        return Problem::NotRunning;
    }
    let first = stderr.lines().find(|l| !l.trim().is_empty()).unwrap_or("Ollama didn't answer");
    Problem::Other(first.trim().trim_start_matches("curl: ").to_string())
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
        assert_eq!(parse_line("not json"), None);
    }

    #[test]
    fn lists_chat_models_only() {
        let json = r#"{"models":[{"name":"gemma3:4b","size":1},{"name":"hf.co/Qwen/Qwen3-Embedding-4B-GGUF:Q4_K_M"},{"name":"nomic-embed-text:latest"}]}"#;
        assert_eq!(parse_models(json), Some(vec!["gemma3:4b".to_string()]));
        assert_eq!(parse_models("{}"), None);
    }

    #[test]
    fn a_closed_port_means_not_running() {
        assert_eq!(curl_problem(Some(7), "curl: (7) Failed to connect"), Problem::NotRunning);
        assert_eq!(curl_problem(Some(28), "curl: (28) Operation timed out\n"), Problem::Other("(28) Operation timed out".into()));
    }
}
