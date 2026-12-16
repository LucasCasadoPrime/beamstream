//! Background work for the AI: checking which models are installed, and streaming an answer into
//! the shared conversation word by word.

use super::ollama::{self, Problem};
use super::{system_prompt, Models, State};
use crate::app::shared::Shared;
use eframe::egui;
use std::sync::Arc;
use std::time::Duration;

/// Asks Ollama for its models, `after` a wait (for Ollama to start), and keeps the answer in
/// `Shared::ai_models`.
pub fn refresh_models(shared: Arc<Shared>, ctx: egui::Context, url: String, after: Duration) {
    std::thread::spawn(move || {
        std::thread::sleep(after);
        let models = match ollama::list_models(&url) {
            Ok(list) => Models::Ready(list),
            Err(Problem::NotRunning) => Models::NotRunning,
            Err(Problem::Other(e)) => Models::Failed(e),
        };
        *shared.ai_models.lock().unwrap() = models;
        ctx.request_repaint();
    });
}

/// Streams the answer to the conversation's request `generation`. Its words land in `Shared::ai`
/// as they come; a newer request, or stopping, ends the stream.
pub fn answer(shared: Arc<Shared>, ctx: egui::Context, url: String, generation: u64) {
    let body = {
        let c = shared.ai.lock().unwrap();
        if c.generation != generation {
            return;
        }
        ollama::request_body(&c.model, &system_prompt(c.task), &c.messages)
    };
    std::thread::spawn(move || {
        let result = ollama::stream(&url, &body, |event| {
            let current = shared.ai.lock().unwrap().receive(generation, event);
            ctx.request_repaint();
            current
        });
        let mut c = shared.ai.lock().unwrap();
        match result {
            Err(problem) => c.fail(generation, describe(problem)),
            // The stream closed without saying it was done; what came is all there is.
            Ok(()) if c.generation == generation && c.is_busy() => c.state = State::Idle,
            Ok(()) => {}
        }
        drop(c);
        ctx.request_repaint();
    });
}

/// A problem in words for the footer.
pub fn describe(problem: Problem) -> String {
    match problem {
        Problem::NotRunning => "Ollama isn't running: open it, or get it at ollama.com".to_string(),
        Problem::Other(e) => format!("Ollama: {e}"),
    }
}
