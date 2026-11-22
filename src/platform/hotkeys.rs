//! Global hotkeys that summon the launcher, registered with the system and changeable at runtime.

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::str::FromStr;

/// A shortcut to register: its spec as global-hotkey parses it ("super+Space") and its label ("⌘ Space").
pub struct Shortcut {
    pub spec: String,
    pub label: String,
}

pub struct Hotkeys {
    manager: GlobalHotKeyManager,
    active: Vec<HotKey>,
}

impl Hotkeys {
    /// Starts listening; `on_press` runs for each press of any registered shortcut.
    pub fn new(on_press: impl Fn() + Send + Sync + 'static) -> Result<Hotkeys, String> {
        let manager = GlobalHotKeyManager::new().map_err(|e| format!("Hotkeys unavailable: {e}"))?;
        GlobalHotKeyEvent::set_event_handler(Some(move |ev: GlobalHotKeyEvent| {
            if ev.state == HotKeyState::Pressed {
                on_press();
            }
        }));
        Ok(Hotkeys { manager, active: Vec::new() })
    }

    /// Replaces the registered shortcuts with `shortcuts`; returns the labels of those that failed.
    /// An empty list turns the hotkeys off, for instance while a new one is being typed.
    pub fn set(&mut self, shortcuts: &[Shortcut]) -> Vec<String> {
        let _ = self.manager.unregister_all(&self.active);
        self.active.clear();
        let mut failed = Vec::new();
        for s in shortcuts {
            match HotKey::from_str(&s.spec) {
                Ok(key) if self.manager.register(key).is_ok() => self.active.push(key),
                _ => failed.push(s.label.clone()),
            }
        }
        failed
    }
}

/// Whether global-hotkey can register this spec at all.
pub fn is_valid(spec: &str) -> bool {
    HotKey::from_str(spec).is_ok()
}
