//! Background work for the AI: checking which models each provider offers, and streaming an answer
//! into the shared conversation word by word. API keys are read from the keychain here, only when needed.

use super::http::{self, Problem};
use super::{system_prompt, Provider, State, Status, PROVIDERS};
use crate::app::shared::Shared;
use eframe::egui;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Hosted providers are asked for their models at most this often; Ollama, on this Mac, every time.
const HOSTED_CHECK_EVERY: Duration = Duration::from_secs(15 * 60);

/// When each hosted provider was last asked, by its position in `PROVIDERS`.
static LAST_CHECKED: Mutex<[Option<Instant>; 3]> = Mutex::new([None; 3]);

/// The provider's API key, when one is saved.
fn key(provider: Provider) -> Option<String> {
    #[cfg(target_os = "macos")]
    return provider.key_account().and_then(crate::platform::keychain::get);
    #[cfg(not(target_os = "macos"))]
    return provider.key_account().and(None);
}

/// Asks the providers for their models, `after` a wait (for Ollama to start), and keeps the answers
/// in `Shared::ai_models`, each as it arrives. Claude and OpenAI are skipped when asked recently,
/// unless `force` (a key was just saved).
pub fn refresh_models(shared: Arc<Shared>, ctx: egui::Context, ollama_url: String, after: Duration, force: bool) {
    for (i, provider) in PROVIDERS.into_iter().enumerate() {
        if provider != Provider::Ollama {
            let mut last = LAST_CHECKED.lock().unwrap();
            if !force && last[i].is_some_and(|t| t.elapsed() < HOSTED_CHECK_EVERY) {
                continue;
            }
            last[i] = Some(Instant::now());
        }
        let (shared, ctx, url) = (shared.clone(), ctx.clone(), ollama_url.clone());
        std::thread::spawn(move || {
            std::thread::sleep(after);
            let status = list_models(provider, &url);
            shared.ai_models.lock().unwrap().set(provider, status);
            ctx.request_repaint();
        });
    }
}

fn list_models(provider: Provider, ollama_url: &str) -> Status {
    let key = key(provider);
    if provider.key_account().is_some() && key.is_none() {
        return Status::NoKey;
    }
    let headers = provider.headers(key.as_deref());
    match http::get(&provider.models_url(ollama_url), &headers, provider.list_timeout()) {
        Ok(json) => provider.parse_models(&json).map_or_else(|| Status::Failed("Unexpected answer".into()), Status::Ready),
        Err(Problem::NotRunning) => Status::NotRunning,
        Err(problem) => Status::Failed(describe(provider, problem)),
    }
}

/// Streams the answer to the conversation's request `generation`. Its words land in `Shared::ai`
/// as they come; a newer request, or stopping, ends the stream.
pub fn answer(shared: Arc<Shared>, ctx: egui::Context, ollama_url: String, generation: u64) {
    let (provider, body) = {
        let c = shared.ai.lock().unwrap();
        let Some(model) = c.model.clone().filter(|_| c.generation == generation) else { return };
        (model.provider, model.provider.request_body(&model.name, &system_prompt(c.task), &c.messages))
    };
    std::thread::spawn(move || {
        let key = key(provider);
        let headers = provider.headers(key.as_deref());
        let url = provider.chat_url(&ollama_url);
        let result = http::stream(&url, &headers, &body, super::provider::ANSWER_TIMEOUT_SECS, |line| {
            let Some(event) = provider.parse_line(line) else { return true };
            let current = shared.ai.lock().unwrap().receive(generation, event);
            ctx.request_repaint();
            current
        });
        let mut c = shared.ai.lock().unwrap();
        match result {
            Err(problem) => c.fail(generation, describe(provider, problem)),
            // The stream closed without saying it was done; what came is all there is.
            Ok(()) if c.generation == generation && c.is_busy() => c.state = State::Idle,
            Ok(()) => {}
        }
        drop(c);
        ctx.request_repaint();
    });
}

/// A problem in words for the footer and the AI view.
pub fn describe(provider: Provider, problem: Problem) -> String {
    match problem {
        Problem::NotRunning => "Ollama isn't running: open it, or get it at ollama.com".to_string(),
        Problem::Refused { status: 401, .. } if provider != Provider::Ollama => {
            format!("{} refused the API key: check it in Beamstream Settings", provider.name())
        }
        Problem::Refused { status, body } => match provider.parse_error(&body) {
            Some(message) => format!("{}: {message}", provider.name()),
            None => format!("{} answered with error {status}", provider.name()),
        },
        Problem::Other(e) => format!("{}: {e}", provider.name()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explains_problems_by_provider() {
        let refused = |status, body: &str| Problem::Refused { status, body: body.into() };
        assert!(describe(Provider::Anthropic, refused(401, "")).contains("refused the API key"));
        let overloaded = r#"{"type":"error","error":{"type":"overloaded_error","message":"Overloaded"}}"#;
        assert_eq!(describe(Provider::Anthropic, refused(529, overloaded)), "Claude: Overloaded");
        assert_eq!(describe(Provider::OpenAi, refused(500, "")), "OpenAI answered with error 500");
        assert!(describe(Provider::Ollama, Problem::NotRunning).starts_with("Ollama isn't running"));
    }
}
