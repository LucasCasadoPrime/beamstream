//! Disable Keyboard and Keep Awake: what is running, and how the window and the menu bar stop it.

use super::shared::Shared;
use super::{App, View};
use crate::features::system::durations::{self, awake_subtitle};
use crate::features::system::Action;
use chrono::{DateTime, Local};
use eframe::egui;
use std::process::Child;
use std::time::Duration;

/// Shown on the Keyboard Off screen of a screenshot, where nothing is turned off.
const SAMPLE_LEFT: Duration = Duration::from_secs(42);

impl App {
    /// Starts `action` for the duration in row `index` of its list.
    pub(super) fn start_for(&mut self, action: Action, index: usize) {
        let Some(choice) = durations::choices(action).get(index).copied() else { return };
        match action {
            Action::KeepAwake => self.start_awake(choice.seconds),
            Action::DisableKeyboard => self.start_keyboard_off(choice.seconds.unwrap_or(0)),
            _ => {}
        }
    }

    fn start_awake(&mut self, seconds: Option<u64>) {
        #[cfg(target_os = "macos")]
        match self.shared.keep_awake(seconds) {
            Ok(()) => {
                self.go(View::Root);
                self.say(format!("Keeping the Mac awake  ·  {}", awake_subtitle(self.shared.awake_until().flatten())));
                self.hide();
            }
            Err(e) => self.say(e),
        }
        #[cfg(not(target_os = "macos"))]
        let _ = seconds;
    }

    fn start_keyboard_off(&mut self, seconds: u64) {
        #[cfg(target_os = "macos")]
        match self.shared.disable_keyboard(&self.ctx, seconds) {
            Ok(()) => self.go(View::KeyboardOff),
            Err(e) => {
                crate::platform::accessibility_trusted(true);
                self.say(e);
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = seconds;
    }

    pub(super) fn stop_awake(&mut self) {
        self.shared.stop_awake();
        self.say("The Mac can sleep again");
    }

    pub(super) fn turn_keyboard_back_on(&mut self) {
        #[cfg(target_os = "macos")]
        self.shared.turn_keyboard_back_on();
    }

    /// Time left on the Keyboard Off screen; a sample in screenshots.
    pub(super) fn keyboard_left(&self) -> Duration {
        #[cfg(target_os = "macos")]
        if let Some(left) = self.shared.keyboard_left() {
            return left;
        }
        if self.screenshot.is_some() {
            SAMPLE_LEFT
        } else {
            Duration::ZERO
        }
    }

    /// Keeps the countdown and the menu bar items current, and leaves the Keyboard Off screen once the
    /// keyboard is back.
    pub(super) fn follow_stay_on(&mut self, ctx: &egui::Context) {
        if self.screenshot.is_some() {
            return;
        }
        self.sync_tray();
        if self.view != View::KeyboardOff {
            return;
        }
        #[cfg(target_os = "macos")]
        let on = self.shared.keyboard_left().is_none();
        #[cfg(not(target_os = "macos"))]
        let on = true;
        if on {
            self.go(View::Root);
            self.hide();
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn sync_tray(&mut self) {
        #[cfg(target_os = "macos")]
        {
            let keyboard = self.shared.keyboard_left().map(durations::countdown);
            let awake = self.shared.awake_until().map(awake_subtitle);
            let Some(tray) = &self.tray else { return };
            if keyboard != self.tray_texts.0 {
                tray.set_keyboard_off(keyboard.as_deref());
            }
            if awake != self.tray_texts.1 {
                tray.set_awake(awake.as_deref());
            }
            self.tray_texts = (keyboard, awake);
        }
    }
}

/// Keep Awake's `caffeinate` process, and when it ends (`None`: when stopped).
pub struct Awake {
    pub child: Child,
    pub until: Option<DateTime<Local>>,
}

impl Shared {
    /// Starts Keep Awake for `seconds` (`None`: until stopped), replacing a run already going.
    #[cfg(target_os = "macos")]
    pub fn keep_awake(&self, seconds: Option<u64>) -> Result<(), String> {
        self.stop_awake();
        let child = crate::platform::awake::start(seconds)?;
        let until = seconds.map(|s| Local::now() + chrono::Duration::seconds(s as i64));
        *self.awake.lock().unwrap() = Some(Awake { child, until });
        Ok(())
    }

    /// Ends Keep Awake, if it runs.
    pub fn stop_awake(&self) {
        if let Some(mut awake) = self.awake.lock().unwrap().take() {
            let _ = awake.child.kill();
            let _ = awake.child.wait();
        }
    }

    /// When Keep Awake ends: `None` when it is off, `Some(None)` when it runs until stopped. A
    /// `caffeinate` that has exited (time up, or killed elsewhere) is forgotten here.
    pub fn awake_until(&self) -> Option<Option<DateTime<Local>>> {
        let mut awake = self.awake.lock().unwrap();
        let running = awake.as_mut().is_some_and(|a| matches!(a.child.try_wait(), Ok(None)));
        if !running {
            *awake = None;
        }
        awake.as_ref().map(|a| a.until)
    }
}

#[cfg(target_os = "macos")]
mod keyboard {
    use super::Shared;
    use crate::platform::keyboard;
    use eframe::egui;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    impl Shared {
        /// Turns the keyboard off for `seconds`, replacing a run already going. When it ends, the
        /// run is forgotten unless a newer one has taken its place, and the window repaints.
        pub fn disable_keyboard(self: &Arc<Self>, ctx: &egui::Context, seconds: u64) -> Result<(), String> {
            self.turn_keyboard_back_on();
            let (shared, ctx) = (Arc::clone(self), ctx.clone());
            let run = keyboard::turn_off(Duration::from_secs(seconds), move || {
                let mut held = shared.keyboard_off.lock().unwrap();
                if held.as_ref().is_some_and(|k| k.is_over()) {
                    *held = None;
                }
                drop(held);
                ctx.request_repaint();
            })?;
            *self.keyboard_off.lock().unwrap() = Some(run);
            Ok(())
        }

        /// Turns the keyboard back on now, if it is off.
        pub fn turn_keyboard_back_on(&self) {
            if let Some(run) = self.keyboard_off.lock().unwrap().take() {
                run.turn_back_on();
            }
        }

        /// How long the keyboard stays off; `None` when it is on.
        pub fn keyboard_left(&self) -> Option<Duration> {
            let held = self.keyboard_off.lock().unwrap();
            held.as_ref().filter(|k| !k.is_over()).map(|k| k.ends_at().saturating_duration_since(Instant::now()))
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::app::shared::Shared;
    use crate::features::apps::Catalog;
    use crate::features::clipboard::History;
    use crate::features::convert::Rates;
    use std::process::Command;
    use std::time::Duration;

    fn shared() -> Shared {
        Shared::new(History::load(false), Catalog::load(false), Rates::default())
    }

    fn running(pid: u32) -> bool {
        Command::new("/bin/kill").args(["-0", &pid.to_string()]).status().is_ok_and(|s| s.success())
    }

    #[test]
    fn awake_forgets_exited_process() {
        let s = shared();
        let child = Command::new("/usr/bin/true").spawn().unwrap();
        *s.awake.lock().unwrap() = Some(super::Awake { child, until: None });
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(s.awake_until(), None);
    }

    #[test]
    fn keep_awake_replaces_the_running_one() {
        let s = shared();
        s.keep_awake(Some(60)).unwrap();
        let first = s.awake.lock().unwrap().as_ref().unwrap().child.id();
        s.keep_awake(None).unwrap();
        assert!(!running(first));
        assert_eq!(s.awake_until(), Some(None));
        s.stop_awake();
        assert_eq!(s.awake_until(), None);
    }
}
