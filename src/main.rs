//! A keyboard launcher that stays running in the background and opens with ⌘Space.
//! First commands: Clipboard History and Change Case on the selected text,
//! plus a calculator that answers arithmetic typed in the search field.

mod calc;
mod cases;
mod history;
#[cfg(target_os = "macos")]
mod mac;

use cases::Case;
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, CornerRadius, FontFamily, FontId, Key, Layout, Modifiers, Rect,
    RichText, Sense, Stroke, UiBuilder,
};
use history::{Entry, History, PrimaryAction, Settings, KEEP_OPTIONS};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

// ---- timings ----
/// Accessibility messaging timeout when reading the selected text.
pub const AX_TIMEOUT_SECS: f32 = 0.3;
/// Copy fallback: wait step and number of tries after pressing ⌘C.
pub const COPY_WAIT_STEP_MS: u64 = 20;
pub const COPY_WAIT_TRIES: u32 = 15;
/// How often the pasteboard change count is checked.
pub const CLIPBOARD_POLL_MS: u64 = 500;
/// Pause after hiding before sending keys to the app in front.
pub const HAND_BACK_DELAY_MS: u64 = 150;

const WINDOW_W: f32 = 750.0;
const WINDOW_H: f32 = 475.0;
const HEADER_H: f32 = 56.0;
const FOOTER_H: f32 = 40.0;
const ROW_H: f32 = 40.0;

const BG: Color32 = Color32::from_rgba_premultiplied(28, 28, 30, 250);
const BORDER: Color32 = Color32::from_rgba_premultiplied(70, 70, 74, 255);
const SEPARATOR: Color32 = Color32::from_rgba_premultiplied(52, 52, 56, 255);
const TEXT: Color32 = Color32::from_rgb(236, 236, 238);
const SUBTEXT: Color32 = Color32::from_rgb(142, 142, 147);
const SELECTED: Color32 = Color32::from_rgba_premultiplied(56, 56, 60, 255);
const FOOTER_BG: Color32 = Color32::from_rgba_premultiplied(34, 34, 37, 255);
const ACCENT: Color32 = Color32::from_rgb(255, 99, 99);

/// What the hotkey saw when it opened the window: the app that was in front and its selected text.
#[derive(Default)]
struct Summon {
    generation: u64,
    selection: Option<String>,
    prev_app: Option<String>,
}

struct Shared {
    history: Mutex<History>,
    summon: Mutex<Summon>,
    visible: AtomicBool,
    /// Pasteboard change count of our own last write.
    own_change: AtomicIsize,
    toast: Mutex<Option<String>>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum View {
    Root,
    Clipboard,
    Cases,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Command {
    ClipboardHistory,
    ChangeCase,
    ClipboardSettings,
    HotkeySetup,
    Accessibility,
    Quit,
}

impl Command {
    fn title(self) -> &'static str {
        match self {
            Command::ClipboardHistory => "Clipboard History",
            Command::ChangeCase => "Change Case",
            Command::ClipboardSettings => "Clipboard Settings",
            Command::HotkeySetup => "Use ⌘ Space for Beamstream",
            Command::Accessibility => "Allow Accessibility Access",
            Command::Quit => "Quit Beamstream",
        }
    }
    fn subtitle(self) -> &'static str {
        match self {
            Command::ClipboardHistory => "Search what you copied",
            Command::ChangeCase => "Convert the selected text",
            Command::ClipboardSettings => "Keep history for, primary action",
            Command::HotkeySetup => "Turn off Spotlight's shortcut",
            Command::Accessibility => "Needed to paste and read selected text",
            Command::Quit => "Stop running in the background",
        }
    }
    fn keywords(self) -> &'static str {
        match self {
            Command::ClipboardHistory => "clipboard history paste copy presse-papiers historique",
            Command::ChangeCase => "change case text casse majuscule minuscule",
            Command::ClipboardSettings => "settings preferences clipboard reglages",
            Command::HotkeySetup => "hotkey shortcut spotlight cmd space raccourci",
            Command::Accessibility => "accessibility permission",
            Command::Quit => "quit exit quitter",
        }
    }
    fn icon(self) -> (Color32, &'static str) {
        match self {
            Command::ClipboardHistory => (Color32::from_rgb(255, 99, 99), "C"),
            Command::ChangeCase => (Color32::from_rgb(88, 150, 255), "Aa"),
            Command::ClipboardSettings => (Color32::from_rgb(120, 120, 128), "S"),
            Command::HotkeySetup => (Color32::from_rgb(170, 110, 255), "K"),
            Command::Accessibility => (Color32::from_rgb(255, 176, 50), "!"),
            Command::Quit => (Color32::from_rgb(90, 90, 96), "Q"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum RootItem {
    /// The search field holds arithmetic; its answer is computed from the query.
    Calc,
    Command(Command),
    Case(Case),
}

struct ScreenshotRun {
    path: String,
    frames: u32,
    requested: bool,
}

struct App {
    shared: Arc<Shared>,
    view: View,
    query: String,
    last_query: String,
    selected: usize,
    scroll_to_selected: bool,
    seen_generation: u64,
    selection: Option<String>,
    prev_app: Option<String>,
    was_focused: bool,
    toast: Option<(String, Instant)>,
    confirm_delete_all: bool,
    screenshot: Option<ScreenshotRun>,
    hotkey_note: Option<String>,
    #[allow(dead_code)]
    hotkeys: Option<global_hotkey::GlobalHotKeyManager>,
    #[cfg(target_os = "macos")]
    #[allow(dead_code)]
    tray: Option<tray_icon::TrayIcon>,
}

fn matches(query: &str, haystack: &str) -> bool {
    let hay = haystack.to_lowercase();
    query.to_lowercase().split_whitespace().all(|w| hay.contains(w))
}

fn one_line(text: &str, max: usize) -> String {
    let line = text.trim().lines().next().unwrap_or("").trim();
    let mut out: String = line.chars().take(max).collect();
    if line.chars().count() > max || text.trim().lines().count() > 1 {
        out.push('…');
    }
    out
}

fn format_time(ts: i64) -> String {
    use chrono::TimeZone;
    match chrono::Local.timestamp_opt(ts, 0).single() {
        Some(d) => d.format("%-d %b %Y at %H:%M").to_string(),
        None => "—".into(),
    }
}

fn day_section(ts: i64) -> &'static str {
    use chrono::TimeZone;
    let today = chrono::Local::now().date_naive();
    match chrono::Local.timestamp_opt(ts, 0).single().map(|d| d.date_naive()) {
        Some(d) if d == today => "Today",
        Some(d) if Some(d) == today.pred_opt() => "Yesterday",
        _ => "Earlier",
    }
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<String>, start_view: Option<String>) -> App {
        setup_fonts(&cc.egui_ctx);
        let mut visuals = egui::Visuals::dark();
        visuals.selection.bg_fill = Color32::from_rgb(64, 110, 200);
        visuals.text_cursor.stroke = Stroke::new(2.0_f32, ACCENT);
        cc.egui_ctx.set_visuals(visuals);

        let persist = screenshot.is_none();
        let shared = Arc::new(Shared {
            history: Mutex::new(History::load(persist)),
            summon: Mutex::new(Summon::default()),
            visible: AtomicBool::new(true),
            own_change: AtomicIsize::new(-1),
            toast: Mutex::new(None),
        });

        let mut app = App {
            shared: shared.clone(),
            view: View::Root,
            query: String::new(),
            last_query: String::new(),
            selected: 0,
            scroll_to_selected: false,
            seen_generation: 0,
            selection: None,
            prev_app: None,
            was_focused: false,
            toast: None,
            confirm_delete_all: false,
            screenshot: screenshot.map(|path| ScreenshotRun { path, frames: 0, requested: false }),
            hotkey_note: None,
            hotkeys: None,
            #[cfg(target_os = "macos")]
            tray: None,
        };

        if persist {
            app.hotkeys = app.register_hotkeys(&cc.egui_ctx);
            start_clipboard_watcher(shared, cc.egui_ctx.clone());
            #[cfg(target_os = "macos")]
            {
                app.tray = make_tray(app.shared.clone(), cc.egui_ctx.clone());
            }
        } else if let Some(view) = start_view {
            // Check pictures of the other screens, with sample content kept in memory only.
            {
                let mut h = app.shared.history.lock().unwrap();
                if h.entries.is_empty() {
                    for (text, app_name) in [
                        ("Meeting notes: launch review moved to Thursday 10:00", "Notes"),
                        ("https://example.com/docs/getting-started", "Safari"),
                        ("fn main() {\n    println!(\"hello\");\n}", "Terminal"),
                        ("The quick brown fox jumps over the lazy dog", "TextEdit"),
                    ] {
                        h.add(text.to_string(), Some(app_name.to_string()));
                    }
                }
            }
            app.selection = Some("the quick brown fox".into());
            app.prev_app = Some("TextEdit".into());
            app.view = match view.as_str() {
                "clipboard" => View::Clipboard,
                "cases" => View::Cases,
                "settings" => View::Settings,
                _ => View::Root,
            };
        }
        app
    }

    fn register_hotkeys(&mut self, ctx: &egui::Context) -> Option<global_hotkey::GlobalHotKeyManager> {
        use global_hotkey::hotkey::{Code, HotKey, Modifiers as HkMods};
        use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
        let manager = match GlobalHotKeyManager::new() {
            Ok(m) => m,
            Err(e) => {
                self.hotkey_note = Some(format!("Hotkeys unavailable: {e}"));
                return None;
            }
        };
        let main_key = HotKey::new(Some(HkMods::SUPER), Code::Space);
        let backup_key = HotKey::new(Some(HkMods::ALT), Code::Space);
        let mut failed = Vec::new();
        if manager.register(main_key).is_err() {
            failed.push("⌘ Space");
        }
        if manager.register(backup_key).is_err() {
            failed.push("⌥ Space");
        }
        if !failed.is_empty() {
            self.hotkey_note = Some(format!("Could not register {}", failed.join(" and ")));
        }
        let shared = self.shared.clone();
        let ctx = ctx.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |ev: GlobalHotKeyEvent| {
            if ev.state != HotKeyState::Pressed {
                return;
            }
            let shared = shared.clone();
            let ctx = ctx.clone();
            #[cfg(target_os = "macos")]
            mac::on_main(move |mtm| toggle(&shared, &ctx, mtm));
        }));
        Some(manager)
    }

    /// Picks up what the hotkey captured when it last opened the window.
    fn sync_summon(&mut self) {
        let s = self.shared.summon.lock().unwrap();
        if s.generation != self.seen_generation {
            self.seen_generation = s.generation;
            self.selection = s.selection.clone();
            self.prev_app = s.prev_app.clone();
            drop(s);
            self.go(View::Root);
            self.confirm_delete_all = false;
        }
        if let Some(t) = self.shared.toast.lock().unwrap().take() {
            self.toast = Some((t, Instant::now()));
        }
    }

    fn go(&mut self, view: View) {
        self.view = view;
        self.query.clear();
        self.last_query.clear();
        self.selected = 0;
        self.scroll_to_selected = true;
    }

    fn hide(&mut self) {
        self.shared.visible.store(false, Ordering::SeqCst);
        self.was_focused = false;
        #[cfg(target_os = "macos")]
        if let Some(mtm) = objc2::MainThreadMarker::new() {
            mac::hide_app(mtm);
        }
    }

    fn say(&mut self, text: impl Into<String>) {
        self.toast = Some((text.into(), Instant::now()));
    }

    fn root_items(&self) -> Vec<RootItem> {
        let mut cmds = vec![
            Command::ClipboardHistory,
            Command::ChangeCase,
            Command::ClipboardSettings,
            Command::HotkeySetup,
        ];
        #[cfg(target_os = "macos")]
        if self.screenshot.is_none() && !mac::accessibility_trusted(false) {
            cmds.insert(2, Command::Accessibility);
        }
        cmds.push(Command::Quit);
        let q = self.query.trim();
        let mut items: Vec<RootItem> = Vec::new();
        if calc::evaluate(q).is_some() {
            items.push(RootItem::Calc);
        }
        items.extend(
            cmds.into_iter()
                .filter(|c| q.is_empty() || matches(q, &format!("{} {} {}", c.title(), c.subtitle(), c.keywords())))
                .map(RootItem::Command),
        );
        if !q.is_empty() {
            items.extend(
                cases::ALL
                    .into_iter()
                    .filter(|c| matches(q, &format!("change case {} {}", c.name(), c.keywords())))
                    .map(RootItem::Case),
            );
        }
        items
    }

    fn clipboard_items(&self) -> Vec<Entry> {
        let h = self.shared.history.lock().unwrap();
        let q = self.query.trim();
        let mut pinned: Vec<Entry> = Vec::new();
        let mut rest: Vec<Entry> = Vec::new();
        for e in h.entries.iter().filter(|e| q.is_empty() || matches(q, &e.text)) {
            if e.pinned {
                pinned.push(e.clone());
            } else {
                rest.push(e.clone());
            }
        }
        pinned.extend(rest);
        pinned
    }

    fn case_items(&self) -> Vec<Case> {
        let q = self.query.trim();
        cases::ALL
            .into_iter()
            .filter(|c| q.is_empty() || matches(q, &format!("{} {}", c.name(), c.keywords())))
            .collect()
    }

    fn item_count(&self) -> usize {
        match self.view {
            View::Root => self.root_items().len(),
            View::Clipboard => self.clipboard_items().len(),
            View::Cases => self.case_items().len(),
            View::Settings => KEEP_OPTIONS.len() + 2,
        }
    }

    // ---------- actions ----------

    fn run_command(&mut self, cmd: Command) {
        match cmd {
            Command::ClipboardHistory => self.go(View::Clipboard),
            Command::ChangeCase => self.go(View::Cases),
            Command::ClipboardSettings => self.go(View::Settings),
            Command::HotkeySetup => {
                #[cfg(target_os = "macos")]
                mac::open_shortcut_settings();
                self.say("In Keyboard Shortcuts › Spotlight, turn off “Show Spotlight search”");
            }
            Command::Accessibility => {
                #[cfg(target_os = "macos")]
                {
                    if !mac::accessibility_trusted(true) {
                        mac::open_accessibility_settings();
                    }
                }
                self.say("Turn on Beamstream in Privacy & Security › Accessibility");
            }
            Command::Quit => std::process::exit(0),
        }
    }

    /// Puts an entry back on the clipboard, then pastes it into the app in front (or only copies).
    fn use_entry(&mut self, entry: &Entry, paste: bool) {
        self.shared.history.lock().unwrap().touch(entry.id);
        self.put_text(&entry.text, paste);
    }

    /// Writes text to the clipboard and hides, then pastes it into the app in front (or only copies).
    fn put_text(&mut self, text: &str, paste: bool) {
        #[cfg(target_os = "macos")]
        {
            let cc = mac::write_clipboard(text);
            self.shared.own_change.store(cc, Ordering::SeqCst);
            self.hide();
            if paste {
                hand_back(self.shared.clone(), None);
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (text, paste);
    }

    /// The answer for the current query, formatted for display and copying.
    fn calc_answer(&self) -> Option<String> {
        calc::evaluate(self.query.trim()).map(calc::format)
    }

    fn use_case(&mut self, case: Case, paste: bool) {
        #[cfg(target_os = "macos")]
        {
            let captured = self.selection.clone();
            self.hide();
            let shared = self.shared.clone();
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(HAND_BACK_DELAY_MS));
                let text = captured.or_else(|| {
                    if mac::accessibility_trusted(false) {
                        mac::selected_text_ax().or_else(mac::selected_text_by_copy)
                    } else {
                        None
                    }
                });
                let Some(text) = text else {
                    let trusted = mac::accessibility_trusted(true);
                    *shared.toast.lock().unwrap() = Some(if trusted {
                        "No selected text found".into()
                    } else {
                        "Allow Accessibility access to read the selected text".into()
                    });
                    shared.visible.store(true, Ordering::SeqCst);
                    mac::on_main(|mtm| mac::show_app(mtm));
                    return;
                };
                let result = case.apply(&text);
                let cc = mac::write_clipboard(&result);
                shared.own_change.store(cc, Ordering::SeqCst);
                if paste {
                    hand_back(shared, Some(0));
                }
            });
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (case, paste);
    }

    // ---------- keyboard ----------

    fn handle_keys(&mut self, ctx: &egui::Context) {
        let count = self.item_count();
        let (up, down, cmd_enter, enter, esc, back, pin, delete, delete_all) = ctx.input_mut(|i| {
            let up = i.consume_key(Modifiers::NONE, Key::ArrowUp) || i.consume_key(Modifiers::CTRL, Key::P);
            let down = i.consume_key(Modifiers::NONE, Key::ArrowDown) || i.consume_key(Modifiers::CTRL, Key::N);
            let cmd_enter = i.consume_key(Modifiers::COMMAND, Key::Enter);
            let enter = i.consume_key(Modifiers::NONE, Key::Enter);
            let esc = i.consume_key(Modifiers::NONE, Key::Escape);
            let back = self.query.is_empty() && i.consume_key(Modifiers::NONE, Key::Backspace);
            let pin = i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::P);
            let delete_all = i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::X);
            let delete = i.consume_key(Modifiers::CTRL, Key::X);
            (up, down, cmd_enter, enter, esc, back, pin, delete, delete_all)
        });
        if count > 0 {
            if up {
                self.selected = if self.selected == 0 { count - 1 } else { self.selected - 1 };
                self.scroll_to_selected = true;
            }
            if down {
                self.selected = (self.selected + 1) % count;
                self.scroll_to_selected = true;
            }
        }
        self.selected = self.selected.min(count.saturating_sub(1));
        if esc {
            if self.confirm_delete_all {
                self.confirm_delete_all = false;
            } else if self.view != View::Root {
                self.go(View::Root);
            } else {
                self.hide();
            }
            return;
        }
        if back && self.view != View::Root {
            self.go(View::Root);
            return;
        }
        if enter || cmd_enter {
            self.activate(cmd_enter);
        }
        if self.view == View::Clipboard {
            let items = self.clipboard_items();
            if let Some(e) = items.get(self.selected) {
                if pin {
                    self.shared.history.lock().unwrap().toggle_pin(e.id);
                }
                if delete {
                    self.shared.history.lock().unwrap().delete(e.id);
                    self.say("Entry deleted");
                }
            }
            if delete_all {
                self.confirm_delete_all = true;
            }
        }
    }

    fn activate(&mut self, alternate: bool) {
        match self.view {
            View::Root => match self.root_items().get(self.selected).copied() {
                // ↩ copies the answer, ⌘↩ pastes it.
                Some(RootItem::Calc) => {
                    if let Some(answer) = self.calc_answer() {
                        self.put_text(&answer, alternate);
                    }
                }
                Some(RootItem::Command(c)) => self.run_command(c),
                Some(RootItem::Case(c)) => self.use_case(c, !alternate),
                None => {}
            },
            View::Clipboard => {
                if self.confirm_delete_all {
                    self.shared.history.lock().unwrap().delete_all();
                    self.confirm_delete_all = false;
                    self.say("Clipboard history cleared (pinned entries kept)");
                    return;
                }
                let items = self.clipboard_items();
                if let Some(e) = items.get(self.selected).cloned() {
                    let primary = self.shared.history.lock().unwrap().settings.primary_action;
                    let paste = (primary == PrimaryAction::Paste) != alternate;
                    self.use_entry(&e, paste);
                }
            }
            View::Cases => {
                if let Some(c) = self.case_items().get(self.selected).copied() {
                    self.use_case(c, !alternate);
                }
            }
            View::Settings => self.settings_choose(self.selected),
        }
    }

    fn settings_choose(&mut self, index: usize) {
        let mut h = self.shared.history.lock().unwrap();
        let mut s: Settings = h.settings.clone();
        if index < KEEP_OPTIONS.len() {
            s.keep_history = KEEP_OPTIONS[index];
        } else if index == KEEP_OPTIONS.len() {
            s.primary_action = PrimaryAction::Paste;
        } else {
            s.primary_action = PrimaryAction::Copy;
        }
        h.set_settings(s);
    }

    // ---------- drawing ----------

    fn draw(&mut self, ui: &mut egui::Ui) {
        let full = ui.max_rect();
        let header = Rect::from_min_size(full.min, vec2(full.width(), HEADER_H));
        let footer = Rect::from_min_max(pos2(full.min.x, full.max.y - FOOTER_H), full.max);
        let body = Rect::from_min_max(pos2(full.min.x, header.max.y + 1.0), pos2(full.max.x, footer.min.y));

        self.draw_header(ui, header);
        ui.painter().hline(full.x_range(), header.max.y, Stroke::new(1.0_f32,SEPARATOR));

        let mut body_ui = ui.new_child(UiBuilder::new().max_rect(body).layout(Layout::top_down(Align::Min)));
        match self.view {
            View::Root => self.draw_root(&mut body_ui),
            View::Clipboard => self.draw_clipboard(&mut body_ui),
            View::Cases => self.draw_cases(&mut body_ui),
            View::Settings => self.draw_settings(&mut body_ui),
        }

        self.draw_footer(ui, footer);
    }

    fn draw_header(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let mut x = rect.min.x + 18.0;
        if self.view != View::Root {
            let back = Rect::from_center_size(pos2(x + 12.0, rect.center().y), vec2(26.0, 26.0));
            let resp = ui.interact(back, ui.id().with("back"), Sense::click());
            let fill = if resp.hovered() { SELECTED } else { Color32::from_rgb(44, 44, 48) };
            ui.painter().rect_filled(back, CornerRadius::same(6), fill);
            ui.painter().text(back.center(), Align2::CENTER_CENTER, "←", FontId::proportional(14.0), TEXT);
            if resp.clicked() {
                self.go(View::Root);
            }
            x += 36.0;
        }
        let hint = match self.view {
            View::Root => "Search for commands...",
            View::Clipboard => "Type to filter entries...",
            View::Cases => "Search case styles...",
            View::Settings => "Clipboard settings",
        };
        let field = Rect::from_min_max(pos2(x, rect.min.y + 14.0), pos2(rect.max.x - 18.0, rect.max.y - 14.0));
        let mut child = ui.new_child(UiBuilder::new().max_rect(field).layout(Layout::left_to_right(Align::Center)));
        let edit = egui::TextEdit::singleline(&mut self.query)
            .frame(false)
            .font(FontId::proportional(18.0))
            .text_color(TEXT)
            .hint_text(RichText::new(hint).color(SUBTEXT).size(18.0))
            .desired_width(field.width());
        let resp = child.add(edit);
        if self.shared.visible.load(Ordering::SeqCst) && !resp.has_focus() {
            resp.request_focus();
        }
        if self.query != self.last_query {
            self.last_query = self.query.clone();
            self.selected = 0;
            self.scroll_to_selected = true;
        }
    }

    fn section(ui: &mut egui::Ui, title: &str) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
        ui.painter().text(
            pos2(rect.min.x + 16.0, rect.max.y - 8.0),
            Align2::LEFT_BOTTOM,
            title,
            FontId::proportional(12.0),
            SUBTEXT,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn row(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        icon: (Color32, &str),
        title: &str,
        subtitle: &str,
        accessory: &str,
    ) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
        let selected = index == self.selected;
        let p = ui.painter();
        let inner = rect.shrink2(vec2(8.0, 1.0));
        if selected {
            p.rect_filled(inner, CornerRadius::same(8), SELECTED);
        } else if resp.hovered() {
            p.rect_filled(inner, CornerRadius::same(8), Color32::from_rgba_premultiplied(40, 40, 44, 255));
        }
        let icon_rect = Rect::from_center_size(pos2(inner.min.x + 20.0, inner.center().y), vec2(20.0, 20.0));
        p.rect_filled(icon_rect, CornerRadius::same(5), icon.0);
        p.text(icon_rect.center(), Align2::CENTER_CENTER, icon.1, FontId::proportional(10.5), Color32::WHITE);

        let accessory_w = if accessory.is_empty() {
            0.0
        } else {
            let g = p.layout_no_wrap(accessory.to_string(), FontId::proportional(12.5), SUBTEXT);
            let w = g.size().x;
            p.galley(pos2(inner.max.x - 12.0 - w, inner.center().y - g.size().y / 2.0), g, SUBTEXT);
            w + 24.0
        };
        let text_x = icon_rect.max.x + 12.0;
        let clip = Rect::from_min_max(pos2(text_x, inner.min.y), pos2(inner.max.x - accessory_w, inner.max.y));
        let cp = p.with_clip_rect(clip);
        let tg = cp.layout_no_wrap(title.to_string(), FontId::proportional(14.0), TEXT);
        let tw = tg.size().x;
        cp.galley(pos2(text_x, inner.center().y - tg.size().y / 2.0), tg, TEXT);
        if !subtitle.is_empty() {
            let sg = cp.layout_no_wrap(subtitle.to_string(), FontId::proportional(13.0), SUBTEXT);
            cp.galley(pos2(text_x + tw + 10.0, inner.center().y - sg.size().y / 2.0), sg, SUBTEXT);
        }
        if selected && self.scroll_to_selected {
            resp.scroll_to_me(None);
        }
        if resp.hovered() && ui.input(|i| i.pointer.delta().length() > 0.0) {
            self.selected = index;
        }
        resp
    }

    fn empty(ui: &mut egui::Ui, text: &str) {
        let rect = ui.max_rect();
        ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, FontId::proportional(14.0), SUBTEXT);
    }

    fn draw_root(&mut self, ui: &mut egui::Ui) {
        let items = self.root_items();
        if items.is_empty() {
            Self::empty(ui, "No results");
            return;
        }
        let answer = self.calc_answer().unwrap_or_default();
        let expression = self.query.trim().to_string();
        let mut clicked = None;
        egui::ScrollArea::vertical().id_salt("root").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut last_section = "";
            for (i, item) in items.iter().enumerate() {
                let section = match item {
                    RootItem::Calc => "Calculator",
                    RootItem::Command(_) if expression.is_empty() => "Commands",
                    RootItem::Command(_) => "Results",
                    RootItem::Case(_) => "Change Case",
                };
                if section != last_section {
                    Self::section(ui, section);
                    last_section = section;
                }
                let resp = match *item {
                    RootItem::Calc => {
                        let title = format!("= {answer}");
                        self.row(ui, i, (Color32::from_rgb(80, 190, 120), "="), &title, &expression, "Calculator")
                    }
                    RootItem::Command(c) => self.row(ui, i, c.icon(), c.title(), c.subtitle(), "Command"),
                    RootItem::Case(c) => {
                        let preview = self.selection.as_deref().map(|s| one_line(&c.apply(s), 40)).unwrap_or_default();
                        self.row(ui, i, (Color32::from_rgb(88, 150, 255), "Aa"), c.name(), &preview, "Change Case")
                    }
                };
                if resp.clicked() {
                    clicked = Some(i);
                }
            }
        });
        self.scroll_to_selected = false;
        if let Some(i) = clicked {
            self.selected = i;
            self.activate(false);
        }
    }

    fn draw_clipboard(&mut self, ui: &mut egui::Ui) {
        let items = self.clipboard_items();
        let rect = ui.max_rect();
        if items.is_empty() {
            let msg = if self.query.is_empty() {
                "Nothing copied yet — copy some text in any app"
            } else {
                "No matching entries"
            };
            Self::empty(ui, msg);
            return;
        }
        let split = rect.min.x + (rect.width() * 0.40).round();
        let list_rect = Rect::from_min_max(rect.min, pos2(split, rect.max.y));
        let detail_rect = Rect::from_min_max(pos2(split + 1.0, rect.min.y), rect.max);
        ui.painter().vline(split, rect.y_range(), Stroke::new(1.0_f32,SEPARATOR));

        let mut clicked = None;
        let mut list_ui = ui.new_child(UiBuilder::new().max_rect(list_rect).layout(Layout::top_down(Align::Min)));
        egui::ScrollArea::vertical().id_salt("clips").auto_shrink([false, false]).show(&mut list_ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let mut last_section = "";
            for (i, e) in items.iter().enumerate() {
                let section = if e.pinned { "Pinned" } else { day_section(e.last_copied) };
                if section != last_section {
                    Self::section(ui, section);
                    last_section = section;
                }
                let icon = if e.pinned { (ACCENT, "★") } else { (Color32::from_rgb(98, 98, 104), "T") };
                if self.row(ui, i, icon, &one_line(&e.text, 34), "", "").clicked() {
                    clicked = Some(i);
                }
            }
        });
        self.scroll_to_selected = false;

        if let Some(e) = items.get(self.selected) {
            self.draw_entry_detail(ui, detail_rect, e);
        }
        if let Some(i) = clicked {
            self.selected = i;
            self.activate(false);
        }
    }

    fn draw_entry_detail(&self, ui: &mut egui::Ui, rect: Rect, e: &Entry) {
        let info_h = 5.0 * 26.0 + 40.0;
        let text_rect = Rect::from_min_max(rect.min + vec2(16.0, 12.0), pos2(rect.max.x - 16.0, rect.max.y - info_h));
        let mut text_ui = ui.new_child(UiBuilder::new().max_rect(text_rect).layout(Layout::top_down(Align::Min)));
        egui::ScrollArea::vertical().id_salt(("detail", e.id)).auto_shrink([false, false]).show(&mut text_ui, |ui| {
            ui.add(egui::Label::new(RichText::new(&e.text).font(FontId::monospace(12.5)).color(TEXT)).wrap());
        });
        let info_top = rect.max.y - info_h;
        let p = ui.painter();
        p.hline(rect.x_range(), info_top, Stroke::new(1.0_f32,SEPARATOR));
        p.text(
            pos2(rect.min.x + 16.0, info_top + 20.0),
            Align2::LEFT_CENTER,
            "Information",
            FontId::proportional(12.5),
            SUBTEXT,
        );
        let words = e.text.split_whitespace().count();
        let rows = [
            ("Application", e.source_app.clone().unwrap_or_else(|| "—".into())),
            ("Content type", "Text".to_string()),
            ("Characters", e.text.chars().count().to_string()),
            ("Words", words.to_string()),
            ("Last copied", format_time(e.last_copied)),
        ];
        for (k, (label, value)) in rows.iter().enumerate() {
            let y = info_top + 40.0 + k as f32 * 26.0 + 13.0;
            p.text(pos2(rect.min.x + 16.0, y), Align2::LEFT_CENTER, *label, FontId::proportional(12.5), SUBTEXT);
            p.text(pos2(rect.max.x - 16.0, y), Align2::RIGHT_CENTER, value, FontId::proportional(12.5), TEXT);
            if k + 1 < rows.len() {
                p.hline(
                    (rect.min.x + 16.0)..=(rect.max.x - 16.0),
                    y + 13.0,
                    Stroke::new(1.0_f32,Color32::from_rgb(42, 42, 46)),
                );
            }
        }
    }

    fn draw_cases(&mut self, ui: &mut egui::Ui) {
        let items = self.case_items();
        if items.is_empty() {
            Self::empty(ui, "No matching case style");
            return;
        }
        let selection = self.selection.clone();
        let mut clicked = None;
        egui::ScrollArea::vertical().id_salt("cases").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            match &selection {
                Some(s) => Self::section(ui, &format!("Selected text: {}", one_line(s, 70))),
                None => Self::section(ui, "The text selected in the app in front is read when you press ↩"),
            }
            for (i, c) in items.iter().enumerate() {
                let preview = match &selection {
                    Some(s) => one_line(&c.apply(s), 48),
                    None => one_line(&c.apply("Selected text"), 48),
                };
                if self.row(ui, i, (Color32::from_rgb(88, 150, 255), "Aa"), c.name(), "", &preview).clicked() {
                    clicked = Some(i);
                }
            }
        });
        self.scroll_to_selected = false;
        if let Some(i) = clicked {
            self.selected = i;
            self.activate(false);
        }
    }

    fn draw_settings(&mut self, ui: &mut egui::Ui) {
        let settings = self.shared.history.lock().unwrap().settings.clone();
        let mut clicked = None;
        egui::ScrollArea::vertical().id_salt("settings").auto_shrink([false, false]).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            Self::section(ui, "Keep History For");
            for (i, k) in KEEP_OPTIONS.iter().enumerate() {
                let mark = if settings.keep_history == *k { "✓ Selected" } else { "" };
                if self.row(ui, i, (Color32::from_rgb(120, 120, 128), "⏱"), k.label(), "", mark).clicked() {
                    clicked = Some(i);
                }
            }
            Self::section(ui, "Primary Action");
            for (j, a) in [PrimaryAction::Paste, PrimaryAction::Copy].iter().enumerate() {
                let i = KEEP_OPTIONS.len() + j;
                let mark = if settings.primary_action == *a { "✓ Selected" } else { "" };
                if self.row(ui, i, (Color32::from_rgb(255, 99, 99), "↩"), a.label(), "", mark).clicked() {
                    clicked = Some(i);
                }
            }
        });
        self.scroll_to_selected = false;
        if let Some(i) = clicked {
            self.selected = i;
            self.settings_choose(i);
        }
    }

    fn draw_footer(&mut self, ui: &mut egui::Ui, rect: Rect) {
        let p = ui.painter();
        p.rect_filled(
            rect,
            CornerRadius { nw: 0, ne: 0, sw: 12, se: 12 },
            FOOTER_BG,
        );
        p.hline(rect.x_range(), rect.min.y, Stroke::new(1.0_f32,SEPARATOR));

        // Left: a message, the hotkey problem, or where we are.
        if let Some((_, t)) = &self.toast {
            if t.elapsed() > Duration::from_secs(4) {
                self.toast = None;
            }
        }
        let (left, left_color) = if self.confirm_delete_all {
            ("Delete all unpinned entries? ↩ to confirm, esc to cancel".to_string(), ACCENT)
        } else if let Some((t, _)) = &self.toast {
            (t.clone(), TEXT)
        } else if let Some(n) = &self.hotkey_note {
            (n.clone(), ACCENT)
        } else {
            let where_ = match self.view {
                View::Root => "Beamstream  ·  ⌘ Space".to_string(),
                View::Clipboard => {
                    let n = self.shared.history.lock().unwrap().entries.len();
                    format!("Clipboard History  ·  {n} entries")
                }
                View::Cases => "Change Case".to_string(),
                View::Settings => "Clipboard Settings".to_string(),
            };
            (where_, SUBTEXT)
        };
        let logo = Rect::from_center_size(pos2(rect.min.x + 24.0, rect.center().y), vec2(16.0, 16.0));
        p.rect_filled(logo, CornerRadius::same(4), ACCENT);
        p.text(pos2(logo.max.x + 10.0, rect.center().y), Align2::LEFT_CENTER, left, FontId::proportional(12.5), left_color);

        // Right: the actions for the selected item.
        let primary_paste = self.shared.history.lock().unwrap().settings.primary_action == PrimaryAction::Paste;
        let target = self.prev_app.clone().unwrap_or_else(|| "Active App".into());
        let actions: Vec<(String, &str)> = match self.view {
            View::Root => match self.root_items().get(self.selected) {
                Some(RootItem::Calc) => vec![("Copy Answer".into(), "↩"), (format!("Paste to {target}"), "⌘↩")],
                Some(RootItem::Case(_)) => vec![("Paste".into(), "↩"), ("Copy".into(), "⌘↩")],
                Some(_) => vec![("Open Command".into(), "↩")],
                None => vec![],
            },
            View::Clipboard => {
                let (first, second) = if primary_paste {
                    (format!("Paste to {target}"), "Copy to Clipboard".to_string())
                } else {
                    ("Copy to Clipboard".to_string(), format!("Paste to {target}"))
                };
                vec![(first, "↩"), (second, "⌘↩"), ("Pin".into(), "⇧⌘P"), ("Delete".into(), "⌃X")]
            }
            View::Cases => vec![(format!("Paste to {target}"), "↩"), ("Copy".into(), "⌘↩")],
            View::Settings => vec![("Choose".into(), "↩")],
        };
        let mut x = rect.max.x - 16.0;
        for (k, (label, keys)) in actions.iter().enumerate().rev() {
            let kg = p.layout_no_wrap(keys.to_string(), FontId::proportional(11.5), SUBTEXT);
            let kw = kg.size().x + 10.0;
            let key_rect = Rect::from_min_size(pos2(x - kw, rect.center().y - 10.0), vec2(kw, 20.0));
            p.rect_filled(key_rect, CornerRadius::same(4), Color32::from_rgb(52, 52, 56));
            p.galley(pos2(key_rect.min.x + 5.0, rect.center().y - kg.size().y / 2.0), kg, SUBTEXT);
            x = key_rect.min.x - 6.0;
            let color = if k == 0 { TEXT } else { SUBTEXT };
            let lg = p.layout_no_wrap(label.clone(), FontId::proportional(12.5), color);
            x -= lg.size().x;
            p.galley(pos2(x, rect.center().y - lg.size().y / 2.0), lg, color);
            x -= 14.0;
            if k > 0 {
                p.vline(x + 7.0, (rect.center().y - 7.0)..=(rect.center().y + 7.0), Stroke::new(1.0_f32,SEPARATOR));
            }
        }
    }
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 0.0]
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.sync_summon();

        // Hide when another app is clicked.
        let focused = ctx.input(|i| i.viewport().focused).unwrap_or(false);
        if self.screenshot.is_none() {
            if self.was_focused && !focused && self.shared.visible.load(Ordering::SeqCst) {
                self.hide();
            }
            self.was_focused = focused;
        }

        self.handle_keys(ctx);

        let frame = egui::Frame::new()
            .fill(BG)
            .corner_radius(CornerRadius::same(12))
            .stroke(Stroke::new(1.0_f32,BORDER));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| self.draw(ui));

        if self.toast.is_some() {
            ctx.request_repaint_after(Duration::from_millis(500));
        }

        if let Some(run) = &mut self.screenshot {
            run.frames += 1;
            ctx.request_repaint();
            if run.frames >= 120 && !run.requested {
                run.requested = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
            }
            let shot = ctx.input(|i| {
                i.raw.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = shot {
                let [w, h] = image.size;
                let mut bytes = Vec::with_capacity(w * h * 4);
                for c in &image.pixels {
                    bytes.extend_from_slice(&c.to_srgba_unmultiplied());
                }
                let path = run.path.clone();
                if let Some(parent) = std::path::Path::new(&path).parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                match image::save_buffer(&path, &bytes, w as u32, h as u32, image::ColorType::Rgba8) {
                    Ok(()) => std::process::exit(0),
                    Err(e) => {
                        eprintln!("could not save screenshot: {e}");
                        std::process::exit(1);
                    }
                }
            }
        }
    }
}

/// Hotkey pressed: hide if we are in front, otherwise remember the app in front
/// and its selected text, then show the launcher.
#[cfg(target_os = "macos")]
fn toggle(shared: &Arc<Shared>, ctx: &egui::Context, mtm: objc2::MainThreadMarker) {
    let our_pid = std::process::id() as i32;
    let front = mac::frontmost_app();
    let we_are_front = front.as_ref().map(|f| f.1 == our_pid).unwrap_or(false);
    if shared.visible.load(Ordering::SeqCst) && we_are_front {
        shared.visible.store(false, Ordering::SeqCst);
        mac::hide_app(mtm);
        return;
    }
    let (prev_app, selection) = match front {
        Some((name, pid)) if pid != our_pid => (Some(name), mac::selected_text_ax()),
        _ => (None, None),
    };
    {
        let mut s = shared.summon.lock().unwrap();
        s.generation += 1;
        s.prev_app = prev_app;
        s.selection = selection;
    }
    shared.visible.store(true, Ordering::SeqCst);
    mac::show_app(mtm);
    ctx.request_repaint();
}

/// After hiding, the previous app is in front again: optionally press ⌘V there.
#[cfg(target_os = "macos")]
fn hand_back(shared: Arc<Shared>, extra_delay_ms: Option<u64>) {
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(extra_delay_ms.unwrap_or(HAND_BACK_DELAY_MS)));
        if mac::accessibility_trusted(false) {
            mac::send_key_with_command(mac::KEY_V);
        } else {
            mac::accessibility_trusted(true);
            *shared.toast.lock().unwrap() = Some("Copied. Allow Accessibility access to paste automatically".into());
        }
    });
}

/// Watches the pasteboard and records each new text copy.
fn start_clipboard_watcher(shared: Arc<Shared>, ctx: egui::Context) {
    #[cfg(target_os = "macos")]
    std::thread::spawn(move || {
        let mut last = mac::change_count();
        let mut last_prune = Instant::now();
        loop {
            std::thread::sleep(Duration::from_millis(CLIPBOARD_POLL_MS));
            if last_prune.elapsed() > Duration::from_secs(60) {
                shared.history.lock().unwrap().prune();
                last_prune = Instant::now();
            }
            let cc = mac::change_count();
            if cc == last {
                continue;
            }
            last = cc;
            let clip = mac::read_clipboard();
            let Some(text) = clip.text else { continue };
            let own = shared.own_change.load(Ordering::SeqCst) == cc;
            let source = if own { None } else { mac::frontmost_app().map(|a| a.0) };
            let mut h = shared.history.lock().unwrap();
            if own || h.rejection(&text, &clip.types, source.as_deref()).is_none() {
                h.add(text, source);
            }
            drop(h);
            ctx.request_repaint();
        }
    });
    #[cfg(not(target_os = "macos"))]
    let _ = (shared, ctx);
}

/// Menu bar icon: shows the app is running, opens it and quits it.
#[cfg(target_os = "macos")]
fn make_tray(shared: Arc<Shared>, ctx: egui::Context) -> Option<tray_icon::TrayIcon> {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    let size = 22u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            // A rounded square outline with a slanted bar inside.
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let inside = |m: f32| fx > m && fx < size as f32 - m && fy > m && fy < size as f32 - m;
            let ring = inside(3.0) && !inside(5.0);
            let bar = inside(7.0) && ((fx - fy).abs() < 2.0);
            if ring || bar {
                let i = ((y * size + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }
    }
    let icon = tray_icon::Icon::from_rgba(rgba, size, size).ok()?;
    let menu = Menu::new();
    let open = MenuItem::new("Open Beamstream   ⌘ Space", true, None);
    let quit = MenuItem::new("Quit Beamstream", true, None);
    let _ = menu.append(&open);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&quit);
    let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if e.id == quit_id {
            std::process::exit(0);
        }
        if e.id == open_id {
            let shared = shared.clone();
            let ctx = ctx.clone();
            mac::on_main(move |mtm| {
                {
                    let mut s = shared.summon.lock().unwrap();
                    s.generation += 1;
                    s.selection = None;
                    s.prev_app = None;
                }
                shared.visible.store(true, Ordering::SeqCst);
                mac::show_app(mtm);
                ctx.request_repaint();
            });
        }
    }));
    tray_icon::TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .with_icon_as_template(true)
        .with_tooltip("Beamstream")
        .build()
        .ok()
}

/// Uses the system's own fonts when present (with symbol coverage for ⌘ ⌥ ⇧ ↩).
fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let candidates = [
        ("system", "/System/Library/Fonts/SFNS.ttf", true),
        ("symbols", "/System/Library/Fonts/Apple Symbols.ttf", false),
        ("unicode", "/System/Library/Fonts/Supplemental/Arial Unicode.ttf", false),
    ];
    let mut front = 0;
    for (name, path, primary) in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts.font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_owned(bytes)));
            let fam = fonts.families.entry(FontFamily::Proportional).or_default();
            if primary {
                fam.insert(front, name.to_owned());
                front += 1;
            } else {
                fam.push(name.to_owned());
            }
            fonts.families.entry(FontFamily::Monospace).or_default().push(name.to_owned());
        }
    }
    ctx.set_fonts(fonts);
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let screenshot = args.iter().position(|a| a == "--screenshot").and_then(|i| args.get(i + 1).cloned());
    let start_view = args.iter().position(|a| a == "--view").and_then(|i| args.get(i + 1).cloned());
    let quiet = screenshot.is_some();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Beamstream")
        .with_inner_size([WINDOW_W, WINDOW_H])
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_window_level(egui::WindowLevel::AlwaysOnTop);
    if quiet {
        viewport = viewport.with_active(false);
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        run_and_return: false,
        event_loop_builder: Some(Box::new(move |builder| {
            #[cfg(target_os = "macos")]
            {
                use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
                builder.with_activation_policy(ActivationPolicy::Accessory);
                builder.with_default_menu(false);
                builder.with_activate_ignoring_other_apps(!quiet);
            }
            #[cfg(not(target_os = "macos"))]
            let _ = builder;
        })),
        ..Default::default()
    };
    eframe::run_native("Beamstream", options, Box::new(move |cc| Ok(Box::new(App::new(cc, screenshot, start_view)))))
}
