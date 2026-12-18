//! The launcher window: owns the UI state, routes to the feature views,
//! and turns their clicks and the keyboard into actions.

mod ai;
mod demo;
mod effects;
mod extensions;
mod keys;
mod preferences;
mod prompt;
mod screenshot;
pub mod shared;
mod snippets;
mod stay_on;
mod store;
mod welcome;

pub use screenshot::Request as ScreenshotRequest;

use crate::features::ai as llm;
use crate::features::apps::{self, icons::Icons, Catalog};
use crate::features::change_case::{self, Case};
use crate::features::clipboard::{self, settings, settings_view, Entry, History, PrimaryAction};
use crate::features::calculator;
use crate::features::convert::{self, Rates};
use crate::features::emoji::{self, Glyph};
use crate::features::extensions::{self as ext, Extension};
use crate::features::files::{self, File};
use crate::features::launcher::{self, Command, RootItem, Sources};
use crate::features::preferences::{self as prefs, choices, LaunchAtLogin, Preferences};
use crate::features::processes::{self, Process};
use crate::features::snippets::Snippets;
use crate::features::store::{self as catalog, Row as Listed};
use crate::features::system::{self, durations, Action};
use crate::features::welcome as tour;
use crate::features::windows;
use crate::ui::chrome::{self, Shortcut, Status};
use crate::ui::widgets::ListState;
use crate::ui::{fonts, theme};
use eframe::egui::{self, Align, Layout, UiBuilder};
use keys::Keys;
use prompt::Prompt;
use shared::Shared;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How long a footer message stays.
const TOAST_SECS: u64 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Root,
    Clipboard,
    Cases,
    /// Clipboard settings.
    Settings,
    /// Beamstream settings: hotkey, launch at login, search keywords.
    Preferences,
    Files,
    Snippets,
    Emoji,
    Processes,
    /// The results of `App::active_extension`.
    Extension,
    /// The Extension Store's catalog.
    Store,
    /// The welcome tour, at `App::welcome_step`.
    Welcome,
    /// The AI conversation in `Shared::ai`; the search field takes the next question.
    Ai,
    /// How long Disable Keyboard or Keep Awake should last.
    Durations(Action),
    /// The keyboard is off: time left and a button to turn it back on.
    KeyboardOff,
}

/// The rows drawn in the last frame. Keys act on them, so ↩ runs what was on screen even when
/// background work changed the data since: processes re-sorted by CPU, a new copy in the history,
/// fresh extension results.
#[derive(Default)]
enum Drawn {
    #[default]
    Nothing,
    Root(Vec<RootItem>),
    Clipboard(Vec<Entry>),
    Files(Vec<File>),
    Processes(Vec<Process>),
    Extension(Vec<ext::Item>),
    Store(Vec<Listed>),
}

/// An action waiting for ↩ to confirm it, or esc to cancel.
#[derive(Clone, PartialEq, Eq, Debug)]
enum Confirm {
    DeleteAll,
    EmptyTrash,
    /// Moving this installed extension to the Trash: its folder name and its name.
    Uninstall { id: String, name: String },
}

impl View {
    /// The view named by `--view`.
    fn from_arg(name: &str) -> View {
        match name {
            "clipboard" => View::Clipboard,
            "cases" => View::Cases,
            "settings" => View::Settings,
            "preferences" => View::Preferences,
            "files" => View::Files,
            "snippets" => View::Snippets,
            "emoji" => View::Emoji,
            "processes" => View::Processes,
            "ai" => View::Ai,
            "store" => View::Store,
            "keyboard" => View::Durations(Action::DisableKeyboard),
            "awake" => View::Durations(Action::KeepAwake),
            "keyboard-off" => View::KeyboardOff,
            _ => View::Root,
        }
    }

    fn hint(self) -> &'static str {
        match self {
            View::Root => launcher::view::HINT,
            View::Clipboard => clipboard::view::HINT,
            View::Cases => change_case::view::HINT,
            View::Settings => settings_view::HINT,
            View::Preferences => prefs::view::HINT,
            View::Files => files::view::HINT,
            View::Snippets => crate::features::snippets::view::HINT,
            View::Emoji => emoji::view::HINT,
            View::Processes => processes::view::HINT,
            View::Extension => "Search...",
            View::Store => catalog::view::HINT,
            View::Welcome => "",
            View::Ai => llm::view::HINT,
            View::Durations(_) => "Choose how long...",
            View::KeyboardOff => "",
        }
    }
}

pub struct App {
    shared: Arc<Shared>,
    view: View,
    query: String,
    last_query: String,
    list: ListState,
    /// What the list showed last frame.
    drawn: Drawn,
    seen_generation: u64,
    /// Selected text and front app captured by the hotkey.
    selection: Option<String>,
    prev_app: Option<String>,
    was_focused: bool,
    toast: Option<(String, Instant)>,
    confirm: Option<Confirm>,
    icons: Icons,
    prefs: Preferences,
    /// Waiting for a new hotkey to be typed in Beamstream Settings.
    recording_hotkey: bool,
    /// What the search field is taking instead of a search, if anything.
    prompt: Option<Prompt>,
    snippets: Snippets,
    /// Installed extensions, reread each time the launcher opens.
    extensions: Vec<Extension>,
    /// The extension.json problems last reported, so each is shown once.
    extension_problems: Vec<String>,
    /// The welcome tour's page.
    welcome_step: usize,
    /// The extension whose own view is open, or was last.
    active_extension: Option<Extension>,
    launch_at_login: LaunchAtLogin,
    screenshot: Option<screenshot::Run>,
    hotkey_note: Option<String>,
    hotkeys: Option<crate::platform::hotkeys::Hotkeys>,
    /// For background work that reports back, such as system commands.
    ctx: egui::Context,
    #[cfg(target_os = "macos")]
    tray: Option<crate::platform::tray::Tray>,
    /// What the menu bar shows for the keyboard and Keep Awake, so it is only updated on a change.
    tray_texts: (Option<String>, Option<String>),
}

impl App {
    /// With `screenshot`, nothing is saved, no hotkey or watcher runs, and sample content is shown.
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<ScreenshotRequest>) -> App {
        fonts::setup(&cc.egui_ctx);
        theme::apply(&cc.egui_ctx);

        let persist = screenshot.is_none();
        let mut app = App {
            shared: Arc::new(Shared::new(History::load(persist), Catalog::load(persist), Rates::load())),
            view: View::Root,
            query: String::new(),
            last_query: String::new(),
            list: ListState::default(),
            drawn: Drawn::Nothing,
            seen_generation: 0,
            selection: None,
            prev_app: None,
            was_focused: false,
            toast: None,
            confirm: None,
            icons: Icons::new(&cc.egui_ctx),
            prefs: if persist { Preferences::load() } else { Preferences::default() },
            recording_hotkey: false,
            prompt: None,
            snippets: Snippets::load(persist),
            extensions: Vec::new(),
            extension_problems: Vec::new(),
            active_extension: None,
            welcome_step: 0,
            launch_at_login: LaunchAtLogin::Unavailable,
            screenshot: None,
            hotkey_note: None,
            hotkeys: None,
            ctx: cc.egui_ctx.clone(),
            #[cfg(target_os = "macos")]
            tray: None,
            tray_texts: (None, None),
        };

        apps::index::refresh(app.shared.clone(), cc.egui_ctx.clone());
        match screenshot {
            None => {
                files::index::refresh(app.shared.clone(), cc.egui_ctx.clone());
                app.refresh_ai_models();
                app.start_background(&cc.egui_ctx);
            }
            Some(request) => {
                demo::fill(&mut app.shared.history.lock().unwrap());
                demo::fill_files(&mut app.shared.files.lock().unwrap());
                demo::fill_snippets(&mut app.snippets);
                demo::fill_ai(&app.shared);
                app.selection = Some(demo::SELECTION.into());
                app.prev_app = Some(demo::FRONT_APP.into());
                let view = request.view.unwrap_or_default();
                app.view = View::from_arg(&view);
                // "--view welcome:<step>" shows a page of the welcome tour.
                if let Some(step) = tour::step_from_arg(&view) {
                    app.view = View::Welcome;
                    app.welcome_step = step;
                }
                app.refresh_launch_at_login();
                *app.shared.store.lock().unwrap() = catalog::Store::sample();
                app.screenshot = Some(screenshot::Run::new(request.path));
                app.load_extensions();
                // "--view extension:<folder>" shows that extension's results.
                if let Some(ext) = view.strip_prefix("extension:").and_then(|id| app.extensions.iter().find(|e| e.id == id)) {
                    app.open_extension(ext.clone());
                }
                app.query = request.query.unwrap_or_default();
            }
        }
        let set_aside = app.shared.history.lock().unwrap().set_aside.take();
        if let Some(name) = set_aside {
            app.say(format!("The clipboard history couldn't be read; it was kept as {name}"));
        }
        if app.screenshot.is_none() {
            app.load_extensions();
            if !app.prefs.welcomed {
                app.view = View::Welcome;
                // Opened from the Finder or Launchpad, the window appears but doesn't always get the
                // keyboard; the tour needs it, so its keys (↩, esc) work without a click first.
                #[cfg(target_os = "macos")]
                crate::platform::on_main(crate::platform::show_app);
            }
        }
        app
    }

    /// Hotkeys, the clipboard watcher and the menu bar icon.
    fn start_background(&mut self, ctx: &egui::Context) {
        let (shared, c) = (self.shared.clone(), ctx.clone());
        let on_hotkey = move |tag: usize| {
            #[cfg(target_os = "macos")]
            match tag.checked_sub(1).and_then(|i| windows::ACTIONS.get(i)) {
                Some(&action) => effects::arrange_from_hotkey(shared.clone(), action),
                None => {
                    let (shared, ctx) = (shared.clone(), c.clone());
                    crate::platform::on_main(move |mtm| shared.toggle(&ctx, mtm));
                }
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (&shared, &c, tag);
        };
        match crate::platform::hotkeys::Hotkeys::new(on_hotkey) {
            Ok(hotkeys) => self.hotkeys = Some(hotkeys),
            Err(note) => self.hotkey_note = Some(note),
        }

        clipboard::watcher::start(self.shared.clone(), ctx.clone());

        #[cfg(target_os = "macos")]
        {
            let (shared, c) = (self.shared.clone(), ctx.clone());
            let (keyboard_shared, keyboard_ctx) = (self.shared.clone(), ctx.clone());
            let (awake_shared, awake_ctx) = (self.shared.clone(), ctx.clone());
            self.tray = crate::platform::tray::make(
                &self.prefs.hotkey.label(),
                move || {
                    let (shared, ctx) = (shared.clone(), c.clone());
                    crate::platform::on_main(move |mtm| shared.open(&ctx, mtm, None, None));
                },
                move || {
                    keyboard_shared.turn_keyboard_back_on();
                    keyboard_ctx.request_repaint();
                },
                move || {
                    awake_shared.stop_awake();
                    awake_ctx.request_repaint();
                },
            );
        }
        self.apply_hotkeys();
    }

    /// Picks up what the hotkey captured when it last opened the window, and background messages.
    /// Each opening also rereads the preferences and rescans the applications, so newly installed
    /// ones show up; the file index is renewed when it is old. Exchange rates wait for a currency
    /// conversion to be typed.
    fn sync_summon(&mut self, ctx: &egui::Context) {
        let summoned = {
            let s = self.shared.summon.lock().unwrap();
            (s.generation != self.seen_generation).then(|| (s.generation, s.selection.clone(), s.prev_app.clone()))
        };
        if let Some((generation, selection, prev_app)) = summoned {
            self.seen_generation = generation;
            self.selection = selection;
            self.prev_app = prev_app;
            self.go(View::Root);
            self.reload_preferences();
            // Until the tour is finished it comes back, where it was left (after allowing access, say).
            if !self.prefs.welcomed && self.screenshot.is_none() {
                self.view = View::Welcome;
            }
            self.reload_snippets();
            self.load_extensions();
            apps::index::refresh(self.shared.clone(), ctx.clone());
            files::index::refresh(self.shared.clone(), ctx.clone());
            self.refresh_ai_models();
        }
        let message = self.shared.toast.lock().unwrap().take();
        if let Some(t) = message {
            self.say(t);
        }
    }

    fn go(&mut self, view: View) {
        self.cancel_recording();
        self.cancel_prompt();
        self.confirm = None;
        self.view = view;
        self.query.clear();
        self.last_query.clear();
        self.list = ListState::top();
        self.drawn = Drawn::Nothing;
    }

    fn say(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), Instant::now()));
    }

    // ---------- items ----------

    fn root_items(&self) -> Vec<RootItem> {
        #[cfg(target_os = "macos")]
        let ask_accessibility = self.screenshot.is_none() && !crate::platform::accessibility_trusted(false);
        #[cfg(not(target_os = "macos"))]
        let ask_accessibility = false;
        let ai_model = self.ai_model();
        let awake = self.shared.awake_until().map(durations::awake_subtitle);
        let sources = Sources {
            apps: &self.shared.apps.lock().unwrap(),
            files: &mut self.shared.files.lock().unwrap(),
            engines: &self.prefs.search_engines,
            rates: &self.shared.rates.lock().unwrap(),
            snippets: &self.snippets,
            processes: &self.shared.processes.lock().unwrap(),
            extensions: &self.extensions,
            extension_results: &self.shared.extension_results.lock().unwrap(),
            ai_model: ai_model.as_ref().map(|m| m.name.as_str()),
            has_selection: self.selection.as_ref().is_some_and(|s| !s.trim().is_empty()),
            awake: awake.as_deref(),
        };
        launcher::items(&self.query, ask_accessibility, sources)
    }

    // The rows on screen, falling back to a fresh list before the first frame of a view.

    fn shown_root(&self) -> Vec<RootItem> {
        if let Drawn::Root(rows) = &self.drawn { rows.clone() } else { self.root_items() }
    }

    fn shown_clipboard(&self) -> Vec<Entry> {
        if let Drawn::Clipboard(rows) = &self.drawn { rows.clone() } else { self.clipboard_items() }
    }

    fn shown_files(&self) -> Vec<File> {
        if let Drawn::Files(rows) = &self.drawn { rows.clone() } else { self.file_items() }
    }

    fn shown_processes(&self) -> Vec<Process> {
        if let Drawn::Processes(rows) = &self.drawn { rows.clone() } else { self.process_items() }
    }

    fn shown_extension(&self) -> Vec<ext::Item> {
        if let Drawn::Extension(rows) = &self.drawn { rows.clone() } else { self.extension_items() }
    }

    fn file_items(&self) -> Vec<File> {
        self.shared.files.lock().unwrap().search(&self.query, files::VIEW_LIMIT)
    }

    fn clipboard_items(&self) -> Vec<Entry> {
        clipboard::items(&self.shared.history.lock().unwrap(), self.filter())
    }

    fn emoji_items(&self) -> Vec<Glyph> {
        emoji::search(&self.query, emoji::VIEW_LIMIT)
    }

    fn process_items(&self) -> Vec<Process> {
        self.shared.processes.lock().unwrap().search(&self.query)
    }

    fn case_items(&self) -> Vec<Case> {
        change_case::items(&self.query)
    }

    fn item_count(&self) -> usize {
        match self.view {
            View::Root => self.shown_root().len(),
            View::Clipboard => self.shown_clipboard().len(),
            View::Cases => self.case_items().len(),
            View::Settings => settings::OPTION_COUNT,
            View::Preferences => choices(&self.prefs, &self.shared.ai_models.lock().unwrap()).len(),
            View::Files => self.shown_files().len(),
            View::Snippets => self.snippet_items().len(),
            View::Emoji => self.emoji_items().len(),
            View::Processes => self.shown_processes().len(),
            View::Extension => self.shown_extension().len(),
            View::Store => self.shown_store().len(),
            View::Durations(a) => durations::choices(a).len(),
            View::Welcome | View::Ai | View::KeyboardOff => 0,
        }
    }

    // ---------- actions ----------

    fn run_command(&mut self, cmd: Command) {
        match cmd {
            Command::ClipboardHistory => self.go(View::Clipboard),
            Command::AiChat => self.go(View::Ai),
            Command::ChangeCase => self.go(View::Cases),
            Command::SearchFiles => self.go(View::Files),
            Command::Snippets => self.go(View::Snippets),
            Command::Emoji => self.go(View::Emoji),
            Command::ExtensionStore => self.open_store(),
            Command::ExtensionsFolder => self.open_extensions_folder(),
            Command::Welcome => self.show_welcome(),
            Command::Processes => {
                processes::refresh(self.shared.clone(), self.ctx.clone());
                self.go(View::Processes);
            }
            Command::ClipboardSettings => self.go(View::Settings),
            Command::Settings => {
                self.refresh_launch_at_login();
                self.go(View::Preferences);
            }
            Command::HotkeySetup => {
                #[cfg(target_os = "macos")]
                crate::platform::open_shortcut_settings();
                self.say("In Keyboard Shortcuts › Spotlight, turn off “Show Spotlight search”");
            }
            Command::Accessibility => {
                #[cfg(target_os = "macos")]
                if !crate::platform::accessibility_trusted(true) {
                    crate::platform::open_accessibility_settings();
                }
                self.say("Turn on Beamstream in Privacy & Security › Accessibility");
            }
            Command::Quit => std::process::exit(0),
        }
    }

    /// Runs the selected row: ↩, or ⌘↩ for the `alternate` action.
    fn activate(&mut self, alternate: bool) {
        if let Some(confirmed) = self.confirm.take() {
            match confirmed {
                Confirm::DeleteAll => {
                    self.shared.history.lock().unwrap().delete_all();
                    self.say("Clipboard history cleared (pinned entries kept)");
                }
                Confirm::EmptyTrash => self.run_system(Action::EmptyTrash),
                Confirm::Uninstall { id, .. } => self.uninstall(&id),
            }
            return;
        }
        let index = self.list.selected;
        match self.view {
            View::Root => match self.shown_root().get(index).cloned() {
                Some(RootItem::Process(p)) => self.stop_process(&p, alternate),
                Some(RootItem::ExtensionItem(e, item)) => self.use_extension_item(&e, &item, alternate),
                Some(RootItem::Extension(e)) => self.open_extension(e),
                Some(RootItem::Web(search)) => self.open_url(&search.url()),
                Some(RootItem::Emoji(g)) => self.use_glyph(&g, alternate),
                // ↩ opens the app, ⌘↩ shows it in Finder.
                Some(RootItem::App(a)) => self.open_app(&a, alternate),
                // ↩ copies the answer; ⌘↩ pastes it and leaves the clipboard as it was.
                Some(RootItem::Calc) => {
                    if let Some(answer) = calculator::answer(&self.query) {
                        self.use_answer(&answer, alternate);
                    }
                }
                Some(RootItem::Convert(c)) => self.use_answer(&c.answer, alternate),
                Some(RootItem::Ask(question)) => self.ask_ai(&question),
                Some(RootItem::AiTask(task)) => self.run_ai_task(task),
                Some(RootItem::Command(c)) => self.run_command(c),
                Some(RootItem::System(a)) if a.opens_durations() => self.go(View::Durations(a)),
                Some(RootItem::StopAwake(_)) => self.stop_awake(),
                Some(RootItem::System(a)) if a.needs_confirmation() => self.confirm = Some(Confirm::EmptyTrash),
                Some(RootItem::System(a)) => self.run_system(a),
                Some(RootItem::Window(a)) => self.arrange_window(a),
                Some(RootItem::Snippet(s)) => self.use_snippet(&s, alternate),
                Some(RootItem::File(f)) => self.open_file(&f, alternate),
                Some(RootItem::Case(c)) => self.use_case(c, !alternate),
                None => {}
            },
            View::Clipboard => {
                if let Some(e) = self.shown_clipboard().get(index).cloned() {
                    let primary = self.shared.history.lock().unwrap().settings.primary_action;
                    let paste = (primary == PrimaryAction::Paste) != alternate;
                    self.use_entry(&e, paste);
                }
            }
            View::Cases => {
                if let Some(c) = self.case_items().get(index).copied() {
                    self.use_case(c, !alternate);
                }
            }
            View::Settings => {
                let mut h = self.shared.history.lock().unwrap();
                let chosen = settings::choose(&h.settings, index);
                h.set_settings(chosen);
            }
            View::Preferences => self.choose_preference(index),
            View::Files => {
                if let Some(f) = self.shown_files().get(index).cloned() {
                    self.open_file(&f, alternate);
                }
            }
            View::Snippets => {
                if let Some(s) = self.snippet_items().get(index).cloned() {
                    self.use_snippet(&s, alternate);
                }
            }
            View::Emoji => {
                if let Some(g) = self.emoji_items().get(index).copied() {
                    self.use_glyph(&g, alternate);
                }
            }
            View::Processes => {
                if let Some(p) = self.shown_processes().get(index).cloned() {
                    self.stop_process(&p, alternate);
                }
            }
            View::Welcome | View::Ai => {}
            View::Durations(a) => self.start_for(a, index),
            View::KeyboardOff => self.turn_keyboard_back_on(),
            View::Store => {
                if let Some(row) = self.shown_store().get(index).cloned() {
                    self.use_listing(&row, alternate);
                }
            }
            View::Extension => {
                let item = self.shown_extension().get(index).cloned();
                if let (Some(e), Some(item)) = (self.active_extension.clone(), item) {
                    self.use_extension_item(&e, &item, alternate);
                }
            }
        }
    }

    /// ↩ pastes the emoji or symbol into the app in front, ⌘↩ copies it.
    fn use_glyph(&mut self, glyph: &Glyph, copy: bool) {
        if copy {
            self.put_text(glyph.text, false);
        } else {
            self.paste_text(glyph.text);
        }
    }

    /// ↩ copies a calculator or conversion answer; ⌘↩ pastes it and leaves the clipboard as it was.
    fn use_answer(&mut self, answer: &str, paste: bool) {
        if paste {
            self.paste_text(answer);
        } else {
            self.put_text(answer, false);
        }
    }

    fn handle_keys(&mut self, ctx: &egui::Context) {
        if self.recording_hotkey {
            self.record_hotkey(ctx);
            return;
        }
        if self.view == View::Welcome {
            self.welcome_keys(ctx);
            return;
        }
        if self.view == View::Ai {
            self.ai_keys(ctx);
            return;
        }
        if self.prompt.is_some() {
            let k = Keys::read(ctx, false);
            if k.esc {
                self.cancel_prompt();
            } else if k.enter {
                self.commit_prompt();
            }
            return;
        }
        let count = self.item_count();
        let k = Keys::read(ctx, self.query.is_empty());
        if k.up {
            self.list.select_previous(count);
        }
        if k.down {
            self.list.select_next(count);
        }
        self.list.clamp(count);
        if k.esc {
            if self.confirm.is_some() {
                self.confirm = None;
            } else if self.view != View::Root {
                self.go(View::Root);
            } else {
                self.hide();
            }
            return;
        }
        if k.back && self.view != View::Root {
            self.go(View::Root);
            return;
        }
        // Tab asks the AI whatever was typed, without the "ai" keyword if it was used.
        if k.tab && self.view == View::Root && !self.query.trim().is_empty() {
            let typed = self.query.clone();
            self.ask_ai(llm::keyword_question(&typed).unwrap_or(&typed));
            return;
        }
        if k.enter || k.cmd_enter {
            self.activate(k.cmd_enter);
        }
        if self.view == View::Clipboard {
            if let Some(id) = self.shown_clipboard().get(self.list.selected).map(|e| e.id) {
                if k.pin {
                    self.shared.history.lock().unwrap().toggle_pin(id);
                }
                if k.delete {
                    self.shared.history.lock().unwrap().delete(id);
                    self.say("Entry deleted");
                }
            }
            if k.delete_all {
                self.confirm = Some(Confirm::DeleteAll);
            }
            if k.save_snippet {
                self.save_entry_as_snippet();
            }
        }
        if self.view == View::Snippets {
            if k.new_snippet {
                self.new_snippet_from_clipboard();
            } else if k.edit_file {
                self.edit_snippets_file();
            } else if k.delete {
                self.delete_snippet();
            }
        }
        if self.view == View::Store && k.delete {
            self.confirm_uninstall();
        }
    }

    // ---------- drawing ----------

    fn draw(&mut self, ui: &mut egui::Ui) {
        let (header, body, footer) = chrome::layout(ui.max_rect());
        // The tour takes the place of the search field and the list.
        if self.view == View::Welcome {
            let state = self.welcome_state();
            if let Some(click) = tour::view::draw(ui, header.union(body), &state) {
                self.welcome_click(click);
            }
            chrome::footer(ui, footer, &self.status(), &self.shortcuts());
            return;
        }

        let focus = self.shared.visible.load(Ordering::SeqCst);
        let hint = self.prompt_hint().unwrap_or_else(|| match (&self.view, &self.active_extension) {
            (View::Extension, Some(e)) => format!("Search {}...", e.manifest.name),
            (View::Ai, _) if !self.shared.ai.lock().unwrap().messages.is_empty() => llm::view::FOLLOW_UP_HINT.to_string(),
            _ => self.view.hint().to_string(),
        });
        let secret = matches!(self.prompt, Some(Prompt::ApiKey(_)));
        if chrome::header(ui, header, self.view != View::Root, &mut self.query, &hint, focus, secret) {
            // Going back from the Keyboard Off screen would leave the keyboard off out of sight.
            if self.view == View::KeyboardOff {
                self.turn_keyboard_back_on();
            }
            self.go(View::Root);
        }
        if self.query != self.last_query {
            self.last_query = self.query.clone();
            // While a prompt's answer is typed, the selected row stays.
            if self.prompt.is_none() {
                self.list = ListState::top();
            }
        }

        let mut body_ui = ui.new_child(UiBuilder::new().max_rect(body).layout(Layout::top_down(Align::Min)));
        let clicked = match self.view {
            View::Root => {
                let items = self.root_items();
                self.drawn = Drawn::Root(items.clone());
                let answer = calculator::answer(&self.query);
                let ai_model = self.ai_model();
                let cx = launcher::view::Context {
                    query: &self.query,
                    answer: answer.as_deref(),
                    selection: self.selection.as_deref(),
                    window_shortcuts: self.prefs.window_shortcuts,
                    ai_model: ai_model.as_ref().map(|m| m.name.as_str()),
                };
                launcher::view::draw(&mut body_ui, &mut self.list, &items, &cx, &mut self.icons)
            }
            View::Clipboard => {
                let items = self.clipboard_items();
                self.drawn = Drawn::Clipboard(items.clone());
                clipboard::view::draw(&mut body_ui, &mut self.list, &items, !self.query.is_empty())
            }
            View::Cases => {
                let items = self.case_items();
                change_case::view::draw(&mut body_ui, &mut self.list, &items, self.selection.as_deref())
            }
            View::Settings => {
                let current = self.shared.history.lock().unwrap().settings.clone();
                settings_view::draw(&mut body_ui, &mut self.list, &current)
            }
            View::Preferences => {
                let ai_models = self.shared.ai_models.lock().unwrap().clone();
                let state = prefs::view::State {
                    launch_at_login: self.launch_at_login,
                    recording: self.recording_hotkey,
                    editing_keyword: match self.prompt {
                        Some(Prompt::Keyword(n)) => Some((n, self.query.trim())),
                        _ => None,
                    },
                    ai_models: &ai_models,
                    editing_key: match self.prompt {
                        Some(Prompt::ApiKey(p)) => Some((p, self.query.as_str())),
                        _ => None,
                    },
                };
                prefs::view::draw(&mut body_ui, &mut self.list, &self.prefs, &state)
            }
            View::Files => {
                let items = self.file_items();
                self.drawn = Drawn::Files(items.clone());
                let indexing = self.shared.files.lock().unwrap().is_empty_and_indexing();
                let searching = !self.query.trim().is_empty();
                files::view::draw(&mut body_ui, &mut self.list, &items, searching, indexing, &mut self.icons)
            }
            View::Snippets => {
                let items = self.snippet_items();
                let filtering = !self.filter().trim().is_empty();
                crate::features::snippets::view::draw(&mut body_ui, &mut self.list, &items, filtering)
            }
            View::Emoji => {
                let items = self.emoji_items();
                emoji::view::draw(&mut body_ui, &mut self.list, &items, &mut self.icons)
            }
            View::Processes => {
                let items = self.process_items();
                self.drawn = Drawn::Processes(items.clone());
                processes::view::draw(&mut body_ui, &mut self.list, &items, &mut self.icons)
            }
            View::Extension => match self.active_extension.clone() {
                Some(e) => {
                    let all = self.shared.extension_results.lock().unwrap();
                    let latest = all.latest(&e.id);
                    self.drawn = Drawn::Extension(latest.items.to_vec());
                    let results = ext::view::Results { items: latest.items, error: latest.error, running: latest.running };
                    ext::view::draw(&mut body_ui, &mut self.list, &e, &results, &mut self.icons)
                }
                None => None,
            },
            View::Ai => {
                let conversation = self.shared.ai.lock().unwrap().clone();
                let models = self.shared.ai_models.lock().unwrap().clone();
                let model = conversation.model.clone().or_else(|| self.ai_model());
                llm::view::draw(&mut body_ui, &conversation, &models, model.as_ref());
                None
            }
            View::Store => {
                let items = self.store_items();
                self.drawn = Drawn::Store(items.clone());
                let store = self.shared.store.lock().unwrap();
                let status = catalog::view::Status {
                    loading: store.loading,
                    error: store.error.as_deref(),
                    searching: !self.query.trim().is_empty(),
                };
                catalog::view::draw(&mut body_ui, &mut self.list, &items, &status, &mut self.icons)
            }
            View::Durations(a) => system::view::draw_durations(&mut body_ui, &mut self.list, a),
            View::KeyboardOff => system::view::draw_keyboard_off(&mut body_ui, self.keyboard_left()),
            // Drawn above, in place of the header and the list.
            View::Welcome => None,
        };
        self.list.scroll_to_selected = false;
        if let Some(i) = clicked {
            self.list.selected = i;
            self.activate(false);
        }

        chrome::footer(ui, footer, &self.status(), &self.shortcuts());
    }

    /// Left of the footer: a pending confirmation, a message, a hotkey problem, or where we are.
    fn status(&self) -> Status {
        if self.recording_hotkey {
            return Status::Alert("Type the new shortcut, esc to cancel".into());
        }
        match &self.confirm {
            Some(Confirm::Uninstall { name, .. }) => {
                return Status::Alert(format!("Move {name} to the Trash? ↩ to confirm, esc to cancel"))
            }
            Some(Confirm::DeleteAll) => {
                return Status::Alert("Delete all unpinned entries? ↩ to confirm, esc to cancel".into())
            }
            Some(Confirm::EmptyTrash) => {
                return Status::Alert("Empty the Trash? This can't be undone. ↩ to confirm, esc to cancel".into())
            }
            None => {}
        }
        if let (Some(reminder), None) = (self.prompt_status(), &self.toast) {
            return Status::Alert(reminder.into());
        }
        if let Some((t, _)) = &self.toast {
            return Status::Message(t.clone());
        }
        if let Some(n) = &self.hotkey_note {
            return Status::Alert(n.clone());
        }
        Status::Info(match self.view {
            View::Root => format!("Beamstream  ·  {}", self.prefs.hotkey.label()),
            View::Clipboard => {
                let n = self.shared.history.lock().unwrap().entries.len();
                format!("Clipboard History  ·  {n} entries")
            }
            View::Cases => "Change Case".to_string(),
            View::Settings => "Clipboard Settings".to_string(),
            View::Preferences => "Beamstream Settings".to_string(),
            View::Files => {
                let index = self.shared.files.lock().unwrap();
                if index.is_empty_and_indexing() {
                    "Search Files  ·  indexing…".to_string()
                } else {
                    format!("Search Files  ·  {} items indexed", index.len())
                }
            }
            View::Snippets => format!("Snippets  ·  {}", self.snippets.items.len()),
            View::Emoji => "Emoji & Symbols".to_string(),
            View::Processes => {
                let n = self.shared.processes.lock().unwrap().list.len();
                format!("Running Processes  ·  {n}")
            }
            View::Extension => match &self.active_extension {
                Some(e) => format!("{}  ·  Extension", e.manifest.name),
                None => "Extension".to_string(),
            },
            View::Store => {
                let store = self.shared.store.lock().unwrap();
                let installed = store.listings.iter().filter(|l| self.extensions.iter().any(|e| e.id == l.id)).count();
                format!("Extension Store  ·  {installed} installed")
            }
            View::Welcome => format!("Welcome  ·  {} of {}", self.welcome_step + 1, tour::STEPS.len()),
            View::Ai => {
                let c = self.shared.ai.lock().unwrap();
                let model = c.model.clone().or_else(|| self.ai_model()).map_or_else(|| "No model".to_string(), |m| m.name);
                if c.is_busy() {
                    format!("AI  ·  {model}  ·  answering…")
                } else {
                    format!("AI  ·  {model}")
                }
            }
            View::Durations(a) => a.title().to_string(),
            View::KeyboardOff => "Keyboard Off".to_string(),
        })
    }

    /// Right of the footer: the actions for the selected row.
    fn shortcuts(&self) -> Vec<Shortcut> {
        let target = self.prev_app.as_deref().unwrap_or("Active App");
        if let Some(Prompt::SnippetName(_)) = self.prompt {
            return vec![("Save Snippet".into(), "↩"), ("Cancel".into(), "esc")];
        }
        match self.view {
            View::Root => launcher::view::shortcuts(self.shown_root().get(self.list.selected), target),
            View::Clipboard => {
                let primary_paste = self.shared.history.lock().unwrap().settings.primary_action == PrimaryAction::Paste;
                clipboard::view::shortcuts(primary_paste, target)
            }
            View::Cases => change_case::view::shortcuts(target),
            View::Settings => settings_view::shortcuts(),
            View::Preferences => prefs::view::shortcuts(
                choices(&self.prefs, &self.shared.ai_models.lock().unwrap()).get(self.list.selected).copied(),
                self.recording_hotkey,
                matches!(self.prompt, Some(Prompt::Keyword(_))),
                matches!(self.prompt, Some(Prompt::ApiKey(_))),
            ),
            View::Files => files::view::shortcuts(self.shown_files().get(self.list.selected)),
            View::Snippets => {
                crate::features::snippets::view::shortcuts(target, self.list.selected < self.snippet_items().len())
            }
            View::Emoji => emoji::view::shortcuts(target),
            View::Processes => processes::view::shortcuts(!self.shown_processes().is_empty()),
            View::Extension => ext::view::item_shortcuts(self.shown_extension().get(self.list.selected)),
            View::Store => catalog::view::shortcuts(self.shown_store().get(self.list.selected)),
            View::Welcome => tour::view::shortcuts(self.welcome_step, self.recording_hotkey),
            View::Ai => {
                let models = self.shared.ai_models.lock().unwrap().clone();
                llm::view::shortcuts(&self.shared.ai.lock().unwrap(), &models, !self.query.trim().is_empty(), target)
            }
            View::Durations(_) => vec![("Start".into(), "↩")],
            // Keys do nothing while the keyboard is off.
            View::KeyboardOff => vec![],
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.sync_summon(ctx);

        // Hide when another app is clicked.
        let focused = ctx.input(|i| i.viewport().focused).unwrap_or(false);
        if self.screenshot.is_none() {
            // While the keyboard is off, the window stays: its button is the way back.
            let stays = self.view == View::KeyboardOff;
            if self.was_focused && !focused && !stays && self.shared.visible.load(Ordering::SeqCst) {
                self.hide();
            }
            self.was_focused = focused;
        }

        self.handle_keys(ctx);
        self.follow_stay_on(ctx);
        // CPU and memory figures stay current while processes are on screen.
        let showing_processes =
            self.view == View::Processes || self.view == View::Root && processes::root_query(&self.query).is_some();
        if showing_processes && self.shared.visible.load(Ordering::SeqCst) {
            processes::refresh(self.shared.clone(), ctx.clone());
            ctx.request_repaint_after(processes::REFRESH_EVERY);
        }
        self.run_visible_extension();
        self.load_installed_extensions();
        // Exchange rates are fetched only for someone converting money.
        if self.view == View::Root && self.screenshot.is_none() && convert::asks_for_currency(&self.query) {
            convert::rates::refresh(self.shared.clone(), ctx.clone());
        }
        if self.toast.as_ref().is_some_and(|(_, t)| t.elapsed() > Duration::from_secs(TOAST_SECS)) {
            self.toast = None;
        }

        egui::CentralPanel::default().frame(theme::window_frame()).show(ctx, |ui| self.draw(ui));

        if self.toast.is_some() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }
        if let Some(run) = &mut self.screenshot {
            run.tick(ctx);
        }
    }
}
