//! The launcher window: owns the UI state, routes to the feature views,
//! and turns their clicks and the keyboard into actions.

mod demo;
mod effects;
mod keys;
mod preferences;
mod screenshot;
pub mod shared;

pub use screenshot::Request as ScreenshotRequest;

use crate::features::apps::{self, icons::Icons, Catalog};
use crate::features::change_case::{self, Case};
use crate::features::clipboard::{self, settings, settings_view, Entry, History, PrimaryAction};
use crate::features::calculator;
use crate::features::convert::{self, Rates};
use crate::features::files::{self, File};
use crate::features::launcher::{self, Command, RootItem, Sources};
use crate::features::preferences::{self as prefs, choices, LaunchAtLogin, Preferences};
use crate::features::system::Action;
use crate::ui::chrome::{self, Shortcut, Status};
use crate::ui::widgets::ListState;
use crate::ui::{fonts, theme};
use eframe::egui::{self, Align, Layout, UiBuilder};
use keys::Keys;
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
}

/// An action waiting for ↩ to confirm it, or esc to cancel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Confirm {
    DeleteAll,
    EmptyTrash,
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
        }
    }
}

pub struct App {
    shared: Arc<Shared>,
    view: View,
    query: String,
    last_query: String,
    list: ListState,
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
    /// The search engine whose new keyword is being typed in the search field.
    editing_keyword: Option<usize>,
    launch_at_login: LaunchAtLogin,
    screenshot: Option<screenshot::Run>,
    hotkey_note: Option<String>,
    hotkeys: Option<crate::platform::hotkeys::Hotkeys>,
    /// For background work that reports back, such as system commands.
    ctx: egui::Context,
    #[cfg(target_os = "macos")]
    tray: Option<crate::platform::tray::Tray>,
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
            seen_generation: 0,
            selection: None,
            prev_app: None,
            was_focused: false,
            toast: None,
            confirm: None,
            icons: Icons::new(&cc.egui_ctx),
            prefs: if persist { Preferences::load() } else { Preferences::default() },
            recording_hotkey: false,
            editing_keyword: None,
            launch_at_login: LaunchAtLogin::Unavailable,
            screenshot: None,
            hotkey_note: None,
            hotkeys: None,
            ctx: cc.egui_ctx.clone(),
            #[cfg(target_os = "macos")]
            tray: None,
        };

        apps::index::refresh(app.shared.clone(), cc.egui_ctx.clone());
        match screenshot {
            None => {
                files::index::refresh(app.shared.clone(), cc.egui_ctx.clone());
                convert::rates::refresh(app.shared.clone());
                app.start_background(&cc.egui_ctx);
            }
            Some(request) => {
                demo::fill(&mut app.shared.history.lock().unwrap());
                demo::fill_files(&mut app.shared.files.lock().unwrap());
                app.selection = Some(demo::SELECTION.into());
                app.prev_app = Some(demo::FRONT_APP.into());
                app.view = View::from_arg(request.view.as_deref().unwrap_or_default());
                app.refresh_launch_at_login();
                app.query = request.query.unwrap_or_default();
                app.screenshot = Some(screenshot::Run::new(request.path));
            }
        }
        app
    }

    /// Hotkeys, the clipboard watcher and the menu bar icon.
    fn start_background(&mut self, ctx: &egui::Context) {
        let (shared, c) = (self.shared.clone(), ctx.clone());
        let on_hotkey = move || {
            #[cfg(target_os = "macos")]
            {
                let (shared, ctx) = (shared.clone(), c.clone());
                crate::platform::on_main(move |mtm| shared.toggle(&ctx, mtm));
            }
            #[cfg(not(target_os = "macos"))]
            let _ = (&shared, &c);
        };
        match crate::platform::hotkeys::Hotkeys::new(on_hotkey) {
            Ok(hotkeys) => self.hotkeys = Some(hotkeys),
            Err(note) => self.hotkey_note = Some(note),
        }

        clipboard::watcher::start(self.shared.clone(), ctx.clone());

        #[cfg(target_os = "macos")]
        {
            let (shared, c) = (self.shared.clone(), ctx.clone());
            self.tray = crate::platform::tray::make(&self.prefs.hotkey.label(), move || {
                let (shared, ctx) = (shared.clone(), c.clone());
                crate::platform::on_main(move |mtm| shared.open(&ctx, mtm, None, None));
            });
        }
        self.apply_hotkeys();
    }

    /// Picks up what the hotkey captured when it last opened the window, and background messages.
    /// Each opening also rereads the preferences and rescans the applications, so newly installed
    /// ones show up; the file index and exchange rates are renewed when they are old.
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
            apps::index::refresh(self.shared.clone(), ctx.clone());
            files::index::refresh(self.shared.clone(), ctx.clone());
            convert::rates::refresh(self.shared.clone());
        }
        let message = self.shared.toast.lock().unwrap().take();
        if let Some(t) = message {
            self.say(t);
        }
    }

    fn go(&mut self, view: View) {
        self.cancel_recording();
        self.cancel_keyword();
        self.confirm = None;
        self.view = view;
        self.query.clear();
        self.last_query.clear();
        self.list = ListState::top();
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
        let sources = Sources {
            apps: &self.shared.apps.lock().unwrap(),
            files: &mut self.shared.files.lock().unwrap(),
            engines: &self.prefs.search_engines,
            rates: &self.shared.rates.lock().unwrap(),
        };
        launcher::items(&self.query, ask_accessibility, sources)
    }

    fn file_items(&self) -> Vec<File> {
        self.shared.files.lock().unwrap().search(&self.query, files::VIEW_LIMIT)
    }

    fn clipboard_items(&self) -> Vec<Entry> {
        clipboard::items(&self.shared.history.lock().unwrap(), &self.query)
    }

    fn case_items(&self) -> Vec<Case> {
        change_case::items(&self.query)
    }

    fn item_count(&self) -> usize {
        match self.view {
            View::Root => self.root_items().len(),
            View::Clipboard => self.clipboard_items().len(),
            View::Cases => self.case_items().len(),
            View::Settings => settings::OPTION_COUNT,
            View::Preferences => choices(&self.prefs).len(),
            View::Files => self.file_items().len(),
        }
    }

    // ---------- actions ----------

    fn run_command(&mut self, cmd: Command) {
        match cmd {
            Command::ClipboardHistory => self.go(View::Clipboard),
            Command::ChangeCase => self.go(View::Cases),
            Command::SearchFiles => self.go(View::Files),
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
            }
            return;
        }
        let index = self.list.selected;
        match self.view {
            View::Root => match self.root_items().get(index).cloned() {
                Some(RootItem::Web(search)) => self.open_url(&search.url()),
                // ↩ opens the app, ⌘↩ shows it in Finder.
                Some(RootItem::App(a)) => self.open_app(&a, alternate),
                // ↩ copies the answer; ⌘↩ pastes it and leaves the clipboard as it was.
                Some(RootItem::Calc) => {
                    if let Some(answer) = calculator::answer(&self.query) {
                        self.use_answer(&answer, alternate);
                    }
                }
                Some(RootItem::Convert(c)) => self.use_answer(&c.answer, alternate),
                Some(RootItem::Command(c)) => self.run_command(c),
                Some(RootItem::System(a)) if a.needs_confirmation() => self.confirm = Some(Confirm::EmptyTrash),
                Some(RootItem::System(a)) => self.run_system(a),
                Some(RootItem::File(f)) => self.open_file(&f, alternate),
                Some(RootItem::Case(c)) => self.use_case(c, !alternate),
                None => {}
            },
            View::Clipboard => {
                if let Some(e) = self.clipboard_items().get(index).cloned() {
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
                if let Some(f) = self.file_items().get(index).cloned() {
                    self.open_file(&f, alternate);
                }
            }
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
        if self.editing_keyword.is_some() {
            let k = Keys::read(ctx, false);
            if k.esc {
                self.cancel_keyword();
            } else if k.enter {
                self.commit_keyword();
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
        if k.enter || k.cmd_enter {
            self.activate(k.cmd_enter);
        }
        if self.view == View::Clipboard {
            if let Some(id) = self.clipboard_items().get(self.list.selected).map(|e| e.id) {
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
        }
    }

    // ---------- drawing ----------

    fn draw(&mut self, ui: &mut egui::Ui) {
        let (header, body, footer) = chrome::layout(ui.max_rect());

        let focus = self.shared.visible.load(Ordering::SeqCst);
        let hint = match self.editing_keyword {
            Some(n) => prefs::view::keyword_hint(&self.prefs, n),
            None => self.view.hint().to_string(),
        };
        if chrome::header(ui, header, self.view != View::Root, &mut self.query, &hint, focus) {
            self.go(View::Root);
        }
        if self.query != self.last_query {
            self.last_query = self.query.clone();
            // While a keyword is typed, the row being edited stays selected.
            if self.editing_keyword.is_none() {
                self.list = ListState::top();
            }
        }

        let mut body_ui = ui.new_child(UiBuilder::new().max_rect(body).layout(Layout::top_down(Align::Min)));
        let clicked = match self.view {
            View::Root => {
                let items = self.root_items();
                let answer = calculator::answer(&self.query);
                let cx = launcher::view::Context {
                    query: &self.query,
                    answer: answer.as_deref(),
                    selection: self.selection.as_deref(),
                };
                launcher::view::draw(&mut body_ui, &mut self.list, &items, &cx, &mut self.icons)
            }
            View::Clipboard => {
                let items = self.clipboard_items();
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
                let state = prefs::view::State {
                    launch_at_login: self.launch_at_login,
                    recording: self.recording_hotkey,
                    editing_keyword: self.editing_keyword.map(|n| (n, self.query.trim())),
                };
                prefs::view::draw(&mut body_ui, &mut self.list, &self.prefs, &state)
            }
            View::Files => {
                let items = self.file_items();
                let indexing = self.shared.files.lock().unwrap().is_empty_and_indexing();
                let searching = !self.query.trim().is_empty();
                files::view::draw(&mut body_ui, &mut self.list, &items, searching, indexing, &mut self.icons)
            }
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
        match self.confirm {
            Some(Confirm::DeleteAll) => {
                return Status::Alert("Delete all unpinned entries? ↩ to confirm, esc to cancel".into())
            }
            Some(Confirm::EmptyTrash) => {
                return Status::Alert("Empty the Trash? This can't be undone. ↩ to confirm, esc to cancel".into())
            }
            None => {}
        }
        if self.editing_keyword.is_some() && self.toast.is_none() {
            return Status::Alert("Type the new keyword, ↩ to save, esc to cancel".into());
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
        })
    }

    /// Right of the footer: the actions for the selected row.
    fn shortcuts(&self) -> Vec<Shortcut> {
        let target = self.prev_app.as_deref().unwrap_or("Active App");
        match self.view {
            View::Root => launcher::view::shortcuts(self.root_items().get(self.list.selected), target),
            View::Clipboard => {
                let primary_paste = self.shared.history.lock().unwrap().settings.primary_action == PrimaryAction::Paste;
                clipboard::view::shortcuts(primary_paste, target)
            }
            View::Cases => change_case::view::shortcuts(target),
            View::Settings => settings_view::shortcuts(),
            View::Preferences => prefs::view::shortcuts(
                choices(&self.prefs).get(self.list.selected).copied(),
                self.recording_hotkey,
                self.editing_keyword.is_some(),
            ),
            View::Files => files::view::shortcuts(self.file_items().get(self.list.selected)),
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
            if self.was_focused && !focused && self.shared.visible.load(Ordering::SeqCst) {
                self.hide();
            }
            self.was_focused = focused;
        }

        self.handle_keys(ctx);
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
