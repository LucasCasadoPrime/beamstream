//! The keyboard shortcuts the launcher reacts to, read once per frame.

use eframe::egui::{self, Key, Modifiers};

pub struct Keys {
    pub up: bool,
    pub down: bool,
    /// ⌘↩: the alternate action.
    pub cmd_enter: bool,
    pub enter: bool,
    pub esc: bool,
    /// ⌫ with an empty search field: back to the root.
    pub back: bool,
    pub pin: bool,
    pub delete: bool,
    pub delete_all: bool,
    /// ⌘N: a new snippet from the clipboard.
    pub new_snippet: bool,
    /// ⌘S: the selected clipboard entry as a snippet.
    pub save_snippet: bool,
    /// ⌘E: the snippets file in a text editor.
    pub edit_file: bool,
    /// Tab: ask the AI what was typed.
    pub tab: bool,
}

/// A key pressed while a new hotkey is being typed, with its modifiers.
pub struct HotkeyPress {
    pub key: Key,
    pub command: bool,
    pub option: bool,
    pub control: bool,
    pub shift: bool,
}

impl HotkeyPress {
    pub fn has_modifier(&self) -> bool {
        self.command || self.option || self.control || self.shift
    }
}

/// Takes all keyboard input this frame, so nothing reaches the search field, and returns the first key
/// pressed. Uses the key's position when known, as global hotkeys do, so ⌥K stays K on any layout.
pub fn read_hotkey_press(ctx: &egui::Context) -> Option<HotkeyPress> {
    ctx.input_mut(|i| {
        let mut press = None;
        i.events.retain(|e| match e {
            egui::Event::Key { key, physical_key, pressed: true, modifiers, .. } => {
                press.get_or_insert(HotkeyPress {
                    key: physical_key.unwrap_or(*key),
                    command: modifiers.mac_cmd,
                    option: modifiers.alt,
                    control: modifiers.ctrl,
                    shift: modifiers.shift,
                });
                false
            }
            egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_) => {
                false
            }
            _ => true,
        });
        press
    })
}

/// Takes a ⌘C that has nothing to copy in the search field, so it can copy something else.
/// egui turns ⌘C into a copy event rather than a key press.
pub fn take_copy(ctx: &egui::Context, field_empty: bool) -> bool {
    field_empty
        && ctx.input_mut(|i| {
            let before = i.events.len();
            i.events.retain(|e| !matches!(e, egui::Event::Copy));
            i.events.len() != before
        })
}

impl Keys {
    /// Consumes the shortcuts so the search field does not also see them.
    pub fn read(ctx: &egui::Context, query_empty: bool) -> Keys {
        ctx.input_mut(|i| Keys {
            up: i.consume_key(Modifiers::NONE, Key::ArrowUp) || i.consume_key(Modifiers::CTRL, Key::P),
            down: i.consume_key(Modifiers::NONE, Key::ArrowDown) || i.consume_key(Modifiers::CTRL, Key::N),
            cmd_enter: i.consume_key(Modifiers::COMMAND, Key::Enter),
            enter: i.consume_key(Modifiers::NONE, Key::Enter),
            esc: i.consume_key(Modifiers::NONE, Key::Escape),
            back: query_empty && i.consume_key(Modifiers::NONE, Key::Backspace),
            pin: i.consume_key(Modifiers::COMMAND | Modifiers::SHIFT, Key::P),
            // ⌃⇧X before ⌃X, so the plain one does not take it.
            delete_all: i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::X),
            delete: i.consume_key(Modifiers::CTRL, Key::X),
            new_snippet: i.consume_key(Modifiers::COMMAND, Key::N),
            save_snippet: i.consume_key(Modifiers::COMMAND, Key::S),
            edit_file: i.consume_key(Modifiers::COMMAND, Key::E),
            tab: i.consume_key(Modifiers::NONE, Key::Tab),
        })
    }
}
