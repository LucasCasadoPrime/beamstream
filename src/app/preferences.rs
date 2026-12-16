//! Beamstream Settings actions: the launcher hotkey, opening at login, window shortcuts and search keywords.

use super::prompt::Prompt;
use super::{keys, App};
use crate::features::preferences::{choices, Choice, Hotkey, LaunchAtLogin, Preferences};
use crate::features::{web, windows};
use crate::platform::hotkeys::Shortcut;
use eframe::egui;

/// The launcher hotkey's tag; window layouts come after it.
pub(super) const LAUNCHER_TAG: usize = 0;

impl App {
    /// Registers the launcher hotkeys and, when on, the window shortcuts; shows the launcher's in the menu bar.
    /// Tag 0 is the launcher; a window layout's tag is its position in `windows::ACTIONS` plus one.
    pub(super) fn apply_hotkeys(&mut self) {
        let Some(hotkeys) = &mut self.hotkeys else { return };
        let mut shortcuts: Vec<Shortcut> = self
            .prefs
            .launcher_hotkeys()
            .iter()
            .map(|h| Shortcut { spec: h.spec(), label: h.label(), tag: LAUNCHER_TAG })
            .collect();
        if self.prefs.window_shortcuts {
            shortcuts.extend(windows::ACTIONS.iter().enumerate().map(|(i, a)| {
                let h = a.hotkey();
                Shortcut { spec: h.spec(), label: h.label(), tag: i + 1 }
            }));
        }
        // A window shortcut taken by another app is no reason for an alert.
        let failed: Vec<String> =
            hotkeys.set(&shortcuts).into_iter().filter(|s| s.tag == LAUNCHER_TAG).map(|s| s.label.clone()).collect();
        self.hotkey_note = (!failed.is_empty()).then(|| format!("Could not register {}", failed.join(" and ")));
        #[cfg(target_os = "macos")]
        if let Some(tray) = &self.tray {
            tray.set_hotkey_label(&self.prefs.hotkey.label());
        }
    }

    pub(super) fn choose_preference(&mut self, index: usize) {
        let models = self.shared.ai_models.lock().unwrap().clone();
        match choices(&self.prefs, &models).get(index) {
            Some(Choice::Hotkey) => self.start_recording(),
            Some(Choice::LaunchAtLogin) => self.toggle_launch_at_login(),
            Some(Choice::WindowShortcuts) => {
                self.prefs.window_shortcuts = !self.prefs.window_shortcuts;
                self.save_preferences();
                self.apply_hotkeys();
                self.say(if self.prefs.window_shortcuts { "Window shortcuts on" } else { "Window shortcuts off" });
            }
            // The new keyword is typed in the search field.
            Some(&Choice::Engine(n)) => self.start_prompt(Prompt::Keyword(n)),
            Some(Choice::EditEngines) => self.edit_preferences_file(),
            Some(&Choice::AiModel(n)) => self.choose_ai_model(n),
            Some(Choice::AiSetup) => self.set_up_ai(),
            Some(&Choice::ApiKey(provider)) => self.start_prompt(Prompt::ApiKey(provider)),
            None => {}
        }
    }

    /// Answers the keyword prompt for the engine at `n`. Returns false, with the reason in the footer,
    /// for a keyword that can't be used.
    pub(super) fn save_keyword(&mut self, n: usize, typed: &str) -> bool {
        let keyword = typed.to_lowercase();
        if let Some(problem) = web::keyword_problem(&keyword, &self.prefs.search_engines, n) {
            self.say(problem);
            return false;
        }
        let Some(engine) = self.prefs.search_engines.get_mut(n) else { return false };
        engine.keyword = keyword;
        let message = format!("Type “{} …” to search {}", engine.keyword, engine.name);
        self.save_preferences();
        self.say(message);
        true
    }

    /// Opens preferences.json in the default text editor; changes are picked up when Beamstream next opens.
    fn edit_preferences_file(&mut self) {
        self.save_preferences();
        #[cfg(target_os = "macos")]
        if let Some(path) = Preferences::path() {
            let _ = std::process::Command::new("open").arg("-t").arg(path).spawn();
            self.hide();
        }
    }

    /// Takes in edits made to preferences.json while Beamstream was hidden.
    pub(super) fn reload_preferences(&mut self) {
        if self.screenshot.is_some() {
            return;
        }
        let Some(loaded) = Preferences::read() else {
            if Preferences::path().is_some_and(|p| p.exists()) {
                self.say("preferences.json has a mistake; the previous settings are kept");
            }
            return;
        };
        let hotkey_changed = loaded.hotkey != self.prefs.hotkey;
        self.prefs = loaded;
        if hotkey_changed {
            self.apply_hotkeys();
        }
    }

    pub(super) fn save_preferences(&self) {
        if self.screenshot.is_none() {
            self.prefs.save();
        }
    }

    /// Turns the hotkeys off so the new shortcut reaches the window instead of summoning it.
    pub(super) fn start_recording(&mut self) {
        if let Some(hotkeys) = &mut self.hotkeys {
            hotkeys.set(&[]);
        }
        self.recording_hotkey = true;
    }

    pub(super) fn cancel_recording(&mut self) {
        if self.recording_hotkey {
            self.recording_hotkey = false;
            self.apply_hotkeys();
        }
    }

    /// Takes the shortcut typed while recording. Escape alone cancels; a key without ⌘, ⌥ or ⌃ is refused.
    pub(super) fn record_hotkey(&mut self, ctx: &egui::Context) {
        let Some(press) = keys::read_hotkey_press(ctx) else { return };
        if press.key == egui::Key::Escape && !press.has_modifier() {
            self.cancel_recording();
            return;
        }
        let hotkey = Hotkey {
            command: press.command,
            option: press.option,
            control: press.control,
            shift: press.shift,
            key: press.key.name().to_string(),
        };
        if !hotkey.is_usable() {
            self.say("Use ⌘, ⌥ or ⌃ with a key");
            return;
        }
        if !crate::platform::hotkeys::is_valid(&hotkey.spec()) {
            self.say(format!("{} can't be used as a hotkey", hotkey.label()));
            return;
        }
        self.prefs.hotkey = hotkey;
        self.save_preferences();
        self.recording_hotkey = false;
        self.apply_hotkeys();
        if self.hotkey_note.is_none() {
            self.say(format!("Beamstream now opens with {}", self.prefs.hotkey.label()));
        }
    }

    pub(super) fn refresh_launch_at_login(&mut self) {
        #[cfg(target_os = "macos")]
        {
            use crate::platform::login::{self, Status};
            self.launch_at_login = match login::status() {
                Status::On => LaunchAtLogin::On,
                Status::Off => LaunchAtLogin::Off,
                Status::NeedsApproval => LaunchAtLogin::NeedsApproval,
                Status::Unavailable => LaunchAtLogin::Unavailable,
            };
        }
    }

    fn toggle_launch_at_login(&mut self) {
        #[cfg(target_os = "macos")]
        {
            use crate::platform::login;
            if self.launch_at_login == LaunchAtLogin::NeedsApproval {
                login::open_settings();
                self.say("Turn on Beamstream in Login Items");
                return;
            }
            match login::set_enabled(self.launch_at_login != LaunchAtLogin::On) {
                Ok(()) => {
                    self.refresh_launch_at_login();
                    if self.launch_at_login == LaunchAtLogin::NeedsApproval {
                        login::open_settings();
                        self.say("Turn on Beamstream in Login Items");
                    }
                }
                Err(e) => self.say(e),
            }
        }
    }
}
