//! A keyboard shortcut: modifiers plus one key.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hotkey {
    pub command: bool,
    pub option: bool,
    pub control: bool,
    pub shift: bool,
    /// The key's name, spelled as egui names it and global-hotkey parses it ("Space", "K", "F5", "Up").
    pub key: String,
}

impl Hotkey {
    pub fn command_space() -> Hotkey {
        Hotkey { command: true, option: false, control: false, shift: false, key: "Space".into() }
    }

    pub fn option_space() -> Hotkey {
        Hotkey { command: false, option: true, control: false, shift: false, key: "Space".into() }
    }

    /// The format global-hotkey parses, such as "super+alt+Space".
    pub fn spec(&self) -> String {
        let mut parts = Vec::new();
        for (on, name) in [(self.control, "control"), (self.option, "alt"), (self.shift, "shift"), (self.command, "super")] {
            if on {
                parts.push(name);
            }
        }
        parts.push(&self.key);
        parts.join("+")
    }

    /// As macOS menus show it, modifiers in ⌃⌥⇧⌘ order: "⌘ Space", "⌥⇧ K".
    pub fn label(&self) -> String {
        let mut mods = String::new();
        for (on, symbol) in [(self.control, '⌃'), (self.option, '⌥'), (self.shift, '⇧'), (self.command, '⌘')] {
            if on {
                mods.push(symbol);
            }
        }
        let key = match self.key.as_str() {
            "Up" => "↑",
            "Down" => "↓",
            "Left" => "←",
            "Right" => "→",
            "Enter" => "↩",
            "Tab" => "⇥",
            k => k,
        };
        format!("{mods} {key}")
    }

    /// A launcher hotkey needs ⌘, ⌥ or ⌃, so ordinary typing never triggers it.
    pub fn is_usable(&self) -> bool {
        self.command || self.option || self.control
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec_and_label() {
        assert_eq!(Hotkey::command_space().spec(), "super+Space");
        assert_eq!(Hotkey::command_space().label(), "⌘ Space");
        let k = Hotkey { command: true, option: true, control: false, shift: true, key: "K".into() };
        assert_eq!(k.spec(), "alt+shift+super+K");
        assert_eq!(k.label(), "⌥⇧⌘ K");
        assert!(crate::platform::hotkeys::is_valid(&k.spec()));
        let up = Hotkey { command: false, option: false, control: true, shift: false, key: "Up".into() };
        assert_eq!(up.label(), "⌃ ↑");
        assert!(crate::platform::hotkeys::is_valid(&up.spec()));
        assert!(!Hotkey { command: false, option: false, control: false, shift: true, key: "K".into() }.is_usable());
    }
}
