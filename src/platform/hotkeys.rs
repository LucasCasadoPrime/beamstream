//! Global hotkeys that summon the launcher: ⌘Space, with ⌥Space as a backup.

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

/// Registers both hotkeys and calls `on_press` on each press.
/// Returns the manager, which must be kept alive, and a note when a key could not be registered.
pub fn register(on_press: impl Fn() + Send + Sync + 'static) -> Result<(GlobalHotKeyManager, Option<String>), String> {
    let manager = GlobalHotKeyManager::new().map_err(|e| format!("Hotkeys unavailable: {e}"))?;
    let keys = [
        (HotKey::new(Some(Modifiers::SUPER), Code::Space), "⌘ Space"),
        (HotKey::new(Some(Modifiers::ALT), Code::Space), "⌥ Space"),
    ];
    let failed: Vec<&str> = keys.iter().filter(|(k, _)| manager.register(*k).is_err()).map(|(_, name)| *name).collect();
    let note = (!failed.is_empty()).then(|| format!("Could not register {}", failed.join(" and ")));
    GlobalHotKeyEvent::set_event_handler(Some(move |ev: GlobalHotKeyEvent| {
        if ev.state == HotKeyState::Pressed {
            on_press();
        }
    }));
    Ok((manager, note))
}
