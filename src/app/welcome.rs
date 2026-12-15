//! The welcome tour's actions: moving between steps, the hotkey and permission buttons, finishing.

use super::{App, View};
use crate::features::preferences::Hotkey;
use crate::features::welcome::{self, view::Click};
use eframe::egui::{self, Key, Modifiers};

impl App {
    pub(super) fn welcome_state(&self) -> welcome::view::State {
        #[cfg(target_os = "macos")]
        let accessibility = self.screenshot.is_none() && crate::platform::accessibility_trusted(false);
        #[cfg(not(target_os = "macos"))]
        let accessibility = false;
        welcome::view::State {
            step: self.welcome_step,
            hotkey: self.prefs.hotkey.label(),
            recording: self.recording_hotkey,
            spotlight_conflict: self.prefs.hotkey == Hotkey::command_space(),
            accessibility,
        }
    }

    /// ↩ or → goes on, ← back, ⌘K changes the hotkey, esc skips the tour.
    pub(super) fn welcome_keys(&mut self, ctx: &egui::Context) {
        let (next, back, change, skip) = ctx.input_mut(|i| {
            (
                i.consume_key(Modifiers::NONE, Key::Enter) || i.consume_key(Modifiers::NONE, Key::ArrowRight),
                i.consume_key(Modifiers::NONE, Key::ArrowLeft),
                i.consume_key(Modifiers::COMMAND, Key::K),
                i.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        let click = if next {
            Some(Click::Next)
        } else if back {
            Some(Click::Back)
        } else if change && self.welcome_step == 1 {
            Some(Click::ChangeHotkey)
        } else if skip {
            Some(Click::Finish)
        } else {
            None
        };
        if let Some(click) = click {
            self.welcome_click(click);
        }
    }

    pub(super) fn welcome_click(&mut self, click: Click) {
        match click {
            Click::Next => match welcome::next(self.welcome_step) {
                Some(step) => self.welcome_step = step,
                None => self.finish_welcome(),
            },
            Click::Back => self.welcome_step = welcome::previous(self.welcome_step),
            Click::Step(step) => self.welcome_step = step,
            Click::ChangeHotkey => self.start_recording(),
            Click::SpotlightSettings => {
                #[cfg(target_os = "macos")]
                crate::platform::open_shortcut_settings();
                self.say("In Keyboard Shortcuts › Spotlight, turn off “Show Spotlight search”");
            }
            Click::AllowAccessibility => {
                #[cfg(target_os = "macos")]
                if !crate::platform::accessibility_trusted(true) {
                    crate::platform::open_accessibility_settings();
                }
                self.say("Turn on Beamstream in Privacy & Security › Accessibility");
            }
            Click::Finish => self.finish_welcome(),
        }
    }

    /// Opens the tour again from its first step, from the root search.
    pub(super) fn show_welcome(&mut self) {
        self.go(View::Welcome);
        self.welcome_step = 0;
    }

    /// Remembers the tour is done, so it doesn't come back, and leaves the hotkey in the footer.
    fn finish_welcome(&mut self) {
        self.prefs.welcomed = true;
        if self.screenshot.is_none() {
            self.prefs.save();
        }
        self.go(View::Root);
        let opens_with = if self.prefs.hotkey == Hotkey::command_space() {
            "⌥ Space (or ⌘ Space once Spotlight's is off)".to_string()
        } else {
            self.prefs.hotkey.label()
        };
        self.say(format!("Open Beamstream anytime with {opens_with}"));
    }
}
