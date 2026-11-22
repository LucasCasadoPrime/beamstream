//! Global hotkeys (the launcher's, window layouts), registered with the system and changeable at runtime.

use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Arc, Mutex};

/// A shortcut to register: its spec as global-hotkey parses it ("super+Space") and its label ("⌘ Space").
pub struct Shortcut {
    pub spec: String,
    pub label: String,
    /// Handed to the press handler, to tell the shortcuts apart.
    pub tag: usize,
}

pub struct Hotkeys {
    manager: GlobalHotKeyManager,
    active: Vec<HotKey>,
    /// Tag by registered hotkey id, read by the press handler.
    tags: Arc<Mutex<HashMap<u32, usize>>>,
}

impl Hotkeys {
    /// Starts listening; `on_press` runs with the shortcut's tag for each press of a registered shortcut.
    pub fn new(on_press: impl Fn(usize) + Send + Sync + 'static) -> Result<Hotkeys, String> {
        let manager = GlobalHotKeyManager::new().map_err(|e| format!("Hotkeys unavailable: {e}"))?;
        let tags: Arc<Mutex<HashMap<u32, usize>>> = Arc::default();
        let lookup = tags.clone();
        GlobalHotKeyEvent::set_event_handler(Some(move |ev: GlobalHotKeyEvent| {
            let tag = lookup.lock().unwrap().get(&ev.id).copied();
            if let (HotKeyState::Pressed, Some(tag)) = (ev.state, tag) {
                on_press(tag);
            }
        }));
        Ok(Hotkeys { manager, active: Vec::new(), tags })
    }

    /// Replaces the registered shortcuts with `shortcuts`; returns those that failed.
    /// An empty list turns the hotkeys off, for instance while a new one is being typed.
    pub fn set<'a>(&mut self, shortcuts: &'a [Shortcut]) -> Vec<&'a Shortcut> {
        let _ = self.manager.unregister_all(&self.active);
        self.active.clear();
        let mut tags = self.tags.lock().unwrap();
        tags.clear();
        let mut failed = Vec::new();
        for s in shortcuts {
            match HotKey::from_str(&s.spec) {
                Ok(key) if self.manager.register(key).is_ok() => {
                    self.active.push(key);
                    tags.insert(key.id(), s.tag);
                }
                _ => failed.push(s),
            }
        }
        failed
    }
}

/// Whether global-hotkey can register this spec at all.
pub fn is_valid(spec: &str) -> bool {
    HotKey::from_str(spec).is_ok()
}
