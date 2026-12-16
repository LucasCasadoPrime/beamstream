//! The AI view's actions: asking, following up, actions on the selected text, stopping, using the
//! answer, and setting up Ollama and its model.

use super::keys::{self, Keys};
use super::{App, View};
use crate::features::ai::{self as llm, runner, Models, Task};
use eframe::egui;
use std::time::Duration;

/// How long Ollama gets to start before its models are listed again.
const OLLAMA_START_WAIT: Duration = Duration::from_secs(4);
/// A small model that chats well, suggested when none is installed.
const SUGGESTED_PULL: &str = "ollama pull gemma3";

impl App {
    /// The model that answers, when Ollama has one installed.
    pub(super) fn ai_model(&self) -> Option<String> {
        llm::choose_model(&self.prefs.ai.model, self.shared.ai_models.lock().unwrap().list())
    }

    /// Checks in the background which models Ollama has.
    pub(super) fn refresh_ai_models(&self) {
        if self.screenshot.is_none() {
            runner::refresh_models(self.shared.clone(), self.ctx.clone(), self.prefs.ai.ollama_url.clone(), Duration::ZERO);
        }
    }

    /// Starts a new conversation with `question` and opens the AI view.
    pub(super) fn ask_ai(&mut self, question: &str) {
        self.start_ai(None, question.trim());
    }

    /// Runs an action on the text selected in the app in front.
    pub(super) fn run_ai_task(&mut self, task: Task) {
        match self.selection.clone() {
            Some(text) if !text.trim().is_empty() => self.start_ai(Some(task), &text),
            _ => self.say("Select text in an app first, then open Beamstream"),
        }
    }

    /// Without a model the view explains what is missing, and nothing is sent.
    fn start_ai(&mut self, task: Option<Task>, first: &str) {
        self.go(View::Ai);
        let Some(model) = self.ai_model() else { return };
        if first.is_empty() {
            return;
        }
        let generation = self.shared.ai.lock().unwrap().start(&model, task, first);
        self.request_answer(generation);
    }

    fn request_answer(&self, generation: u64) {
        if self.screenshot.is_none() {
            runner::answer(self.shared.clone(), self.ctx.clone(), self.prefs.ai.ollama_url.clone(), generation);
        }
    }

    /// ↩ asks what was typed; esc stops an answer, else goes back; ⌘↩ pastes the answer; ⌘C copies it
    /// when the search field is empty.
    pub(super) fn ai_keys(&mut self, ctx: &egui::Context) {
        let copy = keys::take_copy(ctx, self.query.is_empty());
        let k = Keys::read(ctx, self.query.is_empty());
        let busy = self.shared.ai.lock().unwrap().is_busy();
        if k.esc && busy {
            self.shared.ai.lock().unwrap().stop();
        } else if k.esc || (k.back && !busy) {
            self.go(View::Root);
        } else if k.cmd_enter {
            self.use_ai_answer(true);
        } else if copy {
            self.use_ai_answer(false);
        } else if k.enter {
            self.ai_enter();
        }
    }

    fn ai_enter(&mut self) {
        let typed = self.query.trim().to_string();
        if typed.is_empty() {
            if *self.shared.ai_models.lock().unwrap() == Models::NotRunning {
                self.open_ollama();
            }
            return;
        }
        if self.shared.ai.lock().unwrap().messages.is_empty() {
            self.ask_ai(&typed);
            return;
        }
        let sent = self.shared.ai.lock().unwrap().follow_up(&typed);
        if let Some(generation) = sent {
            self.query.clear();
            self.last_query.clear();
            self.request_answer(generation);
        }
    }

    /// Pastes the answer into the app in front, where it replaces the selection after an action on
    /// it; or copies it and stays open.
    fn use_ai_answer(&mut self, paste: bool) {
        let Some(answer) = self.shared.ai.lock().unwrap().answer() else { return };
        if paste {
            self.paste_text(&answer);
            return;
        }
        self.copy_text(&answer);
        self.say("Answer copied");
    }

    /// Puts text on the clipboard without hiding, as a copy the user asked for.
    fn copy_text(&self, text: &str) {
        #[cfg(target_os = "macos")]
        {
            let cc = crate::platform::write_clipboard(text);
            self.shared.own_change.store(cc, std::sync::atomic::Ordering::SeqCst);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = text;
    }

    /// Opens the Ollama app, then lists its models once it has started; without it, its download page.
    pub(super) fn open_ollama(&mut self) {
        #[cfg(target_os = "macos")]
        {
            let opened = std::process::Command::new("open").args(["-a", "Ollama"]).status().is_ok_and(|s| s.success());
            if opened {
                self.say("Starting Ollama…");
                let (shared, ctx, url) = (self.shared.clone(), self.ctx.clone(), self.prefs.ai.ollama_url.clone());
                runner::refresh_models(shared, ctx, url, OLLAMA_START_WAIT);
            } else {
                self.open_url("https://ollama.com/download");
            }
        }
    }

    /// Settings: the installed model at `n` answers from now on.
    pub(super) fn choose_ai_model(&mut self, n: usize) {
        let Some(name) = self.shared.ai_models.lock().unwrap().list().get(n).cloned() else { return };
        self.prefs.ai.model = name.clone();
        self.save_preferences();
        self.say(format!("{name} answers your AI questions"));
    }

    /// Settings: what to do when there is no model to choose.
    pub(super) fn set_up_ai(&mut self) {
        let models = self.shared.ai_models.lock().unwrap().clone();
        match models {
            Models::NotRunning => self.open_ollama(),
            Models::Ready(_) => {
                self.copy_text(SUGGESTED_PULL);
                self.say(format!("Copied “{SUGGESTED_PULL}”: paste it in Terminal, then open Beamstream again"));
            }
            Models::Unknown | Models::Failed(_) => {
                self.refresh_ai_models();
                self.say("Looking for Ollama…");
            }
        }
    }
}
