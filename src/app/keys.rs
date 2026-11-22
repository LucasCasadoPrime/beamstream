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
        })
    }
}
