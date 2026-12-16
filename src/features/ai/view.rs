//! The AI view (the conversation, or what to do before there can be one) and the AI rows of the
//! root list. Answers get light formatting: headings, lists, bold and code.

use super::{visible, Conversation, Model, Models, Provider, Role, State, Status, Task};
use crate::text::one_line;
use crate::ui::chrome::Shortcut;
use crate::ui::theme::{ACCENT, BUTTON, SUBTEXT, TEXT};
use crate::ui::widgets::{self, Icon, ListState};
use eframe::egui::{self, text::LayoutJob, Color32, FontId, Margin, TextFormat};

pub const ICON: Icon = Icon::Glyph(Color32::from_rgb(140, 100, 245), "✦");
pub const HINT: &str = "Ask anything...";
pub const FOLLOW_UP_HINT: &str = "Ask a follow-up...";
const CODE_BG: Color32 = Color32::from_rgb(38, 38, 42);
const BOLD: Color32 = Color32::WHITE;

/// The root row that asks the model the whole query.
pub fn ask_row(ui: &mut egui::Ui, list: &mut ListState, index: usize, question: &str, model: &str) -> egui::Response {
    widgets::row(ui, list, index, ICON, &format!("Ask {model}"), question, "Tab")
}

/// The root row of an action on the selected text, which it previews.
pub fn task_row(ui: &mut egui::Ui, list: &mut ListState, index: usize, task: Task, selection: Option<&str>) -> egui::Response {
    let shown = selection.map(|s| one_line(s, 40)).unwrap_or_default();
    widgets::row(ui, list, index, ICON, task.title(), &shown, "AI")
}

/// The footer for an AI row of the root list: asking, or the action it names.
pub fn root_shortcuts(task: Option<Task>) -> Vec<Shortcut> {
    vec![(task.map_or("Ask AI", Task::title).to_string(), "↩")]
}

/// Draws the conversation, or what to do before there can be one; `model` would answer.
pub fn draw(ui: &mut egui::Ui, c: &Conversation, models: &Models, model: Option<&Model>) {
    if c.messages.is_empty() {
        let (title, detail) = empty_state(models, model);
        let rect = ui.max_rect();
        let p = ui.painter();
        p.text(rect.center() - egui::vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, title, FontId::proportional(16.0), TEXT);
        p.text(rect.center() + egui::vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, detail, FontId::proportional(13.0), SUBTEXT);
        return;
    }
    let width = ui.available_width() - 48.0;
    egui::ScrollArea::vertical().id_salt("ai").auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
        egui::Frame::NONE.inner_margin(Margin { left: 24, right: 24, top: 14, bottom: 18 }).show(ui, |ui| {
            ui.set_width(width);
            for (i, m) in c.messages.iter().enumerate() {
                match m.role {
                    Role::User => question(ui, &m.text, (i == 0).then_some(c.task).flatten(), width),
                    Role::Assistant => answer(ui, &m.text, width),
                }
                ui.add_space(12.0);
            }
            match &c.state {
                State::Waiting => thinking(ui),
                State::Writing if c.messages.last().is_some_and(|m| visible(&m.text).1) => thinking(ui),
                State::Failed(problem) => {
                    ui.label(egui::RichText::new(problem).color(ACCENT).size(13.5));
                }
                _ => {}
            }
        });
    });
}

fn empty_state(models: &Models, model: Option<&Model>) -> (&'static str, String) {
    if let Some(m) = model {
        return match m.provider {
            Provider::Ollama => ("Ask anything", format!("Answered by {} on this Mac: nothing you type leaves it", m.name)),
            p => ("Ask anything", format!("Answered by {}: what you type is sent to {}", m.name, p.company())),
        };
    }
    match &models.ollama {
        Status::Unknown => ("Looking for models…", String::new()),
        Status::NotRunning => (
            "No AI model yet",
            "↩ opens Ollama to run models on your Mac, or add a Claude or OpenAI key in Beamstream Settings".into(),
        ),
        Status::Ready(_) => (
            "No AI model yet",
            "In Terminal: ollama pull gemma3, or add a Claude or OpenAI key in Beamstream Settings".into(),
        ),
        Status::NoKey | Status::Failed(_) => {
            ("No AI model yet", "Open Ollama, or add a Claude or OpenAI key in Beamstream Settings".into())
        }
    }
}

fn question(ui: &mut egui::Ui, text: &str, task: Option<Task>, width: f32) {
    egui::Frame::NONE.fill(BUTTON).corner_radius(10).inner_margin(Margin::symmetric(12, 9)).show(ui, |ui| {
        ui.set_width(width - 24.0);
        if let Some(task) = task {
            ui.label(egui::RichText::new(task.title()).color(SUBTEXT).size(12.0));
        }
        // A long selection is shortened: the answer is what matters.
        let shown = if task.is_some() && text.chars().count() > 600 { format!("{}…", text.chars().take(600).collect::<String>()) } else { text.to_string() };
        ui.add(egui::Label::new(egui::RichText::new(shown).color(TEXT).size(14.0)).wrap());
    });
}

fn thinking(ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.add(egui::Spinner::new().size(13.0).color(SUBTEXT));
        ui.label(egui::RichText::new("Thinking…").color(SUBTEXT).size(13.5));
    });
}

/// An answer as paragraphs, headings, list items and code blocks.
fn answer(ui: &mut egui::Ui, text: &str, width: f32) {
    let (shown, _) = visible(text);
    let mut code: Option<String> = None;
    for line in shown.trim().lines() {
        if line.trim_start().starts_with("```") {
            match code.take() {
                Some(block) => code_block(ui, &block, width),
                None => code = Some(String::new()),
            }
            continue;
        }
        if let Some(block) = code.as_mut() {
            block.push_str(line);
            block.push('\n');
            continue;
        }
        let trimmed = line.trim_start();
        if trimmed.is_empty() {
            ui.add_space(6.0);
        } else if let Some(heading) = trimmed.strip_prefix("### ").or(trimmed.strip_prefix("## ")).or(trimmed.strip_prefix("# ")) {
            ui.add_space(4.0);
            ui.add(egui::Label::new(inline(heading, 16.0, BOLD, width)).wrap());
        } else if let Some(item) = trimmed.strip_prefix("- ").or(trimmed.strip_prefix("* ")) {
            let indent = (line.len() - trimmed.len()) as f32 * 4.0;
            ui.horizontal_top(|ui| {
                ui.add_space(indent);
                ui.label(egui::RichText::new("•").color(SUBTEXT).size(14.5));
                ui.add(egui::Label::new(inline(item, 14.5, TEXT, width - indent - 16.0)).wrap());
            });
        } else {
            ui.add(egui::Label::new(inline(trimmed, 14.5, TEXT, width)).wrap());
        }
    }
    // A code block still being written.
    if let Some(block) = code {
        code_block(ui, &block, width);
    }
}

fn code_block(ui: &mut egui::Ui, code: &str, width: f32) {
    ui.add_space(2.0);
    egui::Frame::NONE.fill(CODE_BG).corner_radius(8).inner_margin(Margin::symmetric(12, 10)).show(ui, |ui| {
        ui.set_width(width - 24.0);
        ui.add(egui::Label::new(egui::RichText::new(code.trim_end()).monospace().size(13.0).color(TEXT)).wrap());
    });
    ui.add_space(2.0);
}

/// A line with **bold** and `code` spans.
fn inline(text: &str, size: f32, color: Color32, width: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    let plain = TextFormat { font_id: FontId::proportional(size), color, ..Default::default() };
    let bold = TextFormat { color: BOLD, ..plain.clone() };
    let code = TextFormat { font_id: FontId::monospace(size - 1.5), background: CODE_BG, ..plain.clone() };
    let mut in_bold = false;
    for (i, part) in text.split('`').enumerate() {
        if i % 2 == 1 {
            job.append(part, 0.0, code.clone());
            continue;
        }
        for (j, piece) in part.split("**").enumerate() {
            if j > 0 {
                in_bold = !in_bold;
            }
            if !piece.is_empty() {
                job.append(piece, 0.0, if in_bold { bold.clone() } else { plain.clone() });
            }
        }
    }
    job
}

/// The footer actions: stop while answering; else ask, paste or replace, copy.
pub fn shortcuts(c: &Conversation, models: &Models, typed: bool, target: &str) -> Vec<Shortcut> {
    if c.is_busy() {
        return vec![("Stop".into(), "esc")];
    }
    if c.messages.is_empty() && models.ollama == Status::NotRunning && models.all().is_empty() && !typed {
        return vec![("Open Ollama".into(), "↩")];
    }
    let mut keys = vec![(if c.messages.is_empty() { "Ask" } else { "Ask Follow-up" }.to_string(), "↩")];
    if c.answer().is_some() {
        let paste = match c.task {
            Some(t) if t.replaces_selection() => format!("Replace in {target}"),
            _ => format!("Paste to {target}"),
        };
        keys.push((paste, "⌘↩"));
        keys.push(("Copy".into(), "⌘C"));
    }
    keys
}
