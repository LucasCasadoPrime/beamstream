//! Beamstream Settings actions: changing the launcher hotkey and opening at login.

use super::{keys, App};
use crate::features::preferences::{Choice, Hotkey, LaunchAtLogin, CHOICES};
use crate::platform::hotkeys::Shortcut;
use eframe::egui;

impl App {
    /// Registers the launcher hotkeys from the preferences and shows the main one in the menu bar.
    pub(super) fn apply_hotkeys(&mut self) {
        let Some(hotkeys) = &mut self.hotkeys else { return };
        let shortcuts: Vec<Shortcut> =
            self.prefs.launcher_hotkeys().iter().map(|h| Shortcut { spec: h.spec(), label: h.label() }).collect();
        let failed = hotkeys.set(&shortcuts);
        self.hotkey_note = (!failed.is_empty()).then(|| format!("Could not register {}", failed.join(" and ")));
        #[cfg(target_os = "macos")]
        if let Some(tray) = &self.tray {
            tray.set_hotkey_label(&self.prefs.hotkey.label());
        }
    }

    pub(super) fn choose_preference(&mut self, index: usize) {
        match CHOICES.get(index) {
            Some(Choice::Hotkey) => self.start_recording(),
            Some(Choice::LaunchAtLogin) => self.toggle_launch_at_login(),
            None => {}
        }
    }

    /// Turns the hotkeys off so the new shortcut reaches the window instead of summoning it.
    fn start_recording(&mut self) {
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
        if self.screenshot.is_none() {
            self.prefs.save();
        }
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
