//! The root search: the commands, plus the calculator and case styles that match the query.

pub mod view;

use super::{calculator, change_case, change_case::Case};
use crate::text::matches;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    ClipboardHistory,
    ChangeCase,
    ClipboardSettings,
    HotkeySetup,
    Accessibility,
    Quit,
}

impl Command {
    pub fn title(self) -> &'static str {
        match self {
            Command::ClipboardHistory => "Clipboard History",
            Command::ChangeCase => "Change Case",
            Command::ClipboardSettings => "Clipboard Settings",
            Command::HotkeySetup => "Use ⌘ Space for Beamstream",
            Command::Accessibility => "Allow Accessibility Access",
            Command::Quit => "Quit Beamstream",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Command::ClipboardHistory => "Search what you copied",
            Command::ChangeCase => "Convert the selected text",
            Command::ClipboardSettings => "Keep history for, primary action",
            Command::HotkeySetup => "Turn off Spotlight's shortcut",
            Command::Accessibility => "Needed to paste and read selected text",
            Command::Quit => "Stop running in the background",
        }
    }

    /// Extra words that should find this command when searching.
    fn keywords(self) -> &'static str {
        match self {
            Command::ClipboardHistory => "clipboard history paste copy presse-papiers historique",
            Command::ChangeCase => "change case text casse majuscule minuscule",
            Command::ClipboardSettings => "settings preferences clipboard reglages",
            Command::HotkeySetup => "hotkey shortcut spotlight cmd space raccourci",
            Command::Accessibility => "accessibility permission",
            Command::Quit => "quit exit quitter",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RootItem {
    /// The search field holds arithmetic; its answer is computed from the query.
    Calc,
    Command(Command),
    Case(Case),
}

/// What the root list shows for `query`. `ask_accessibility` adds the permission command.
pub fn items(query: &str, ask_accessibility: bool) -> Vec<RootItem> {
    let mut commands = vec![Command::ClipboardHistory, Command::ChangeCase, Command::ClipboardSettings, Command::HotkeySetup];
    if ask_accessibility {
        commands.insert(2, Command::Accessibility);
    }
    commands.push(Command::Quit);

    let q = query.trim();
    let mut items = Vec::new();
    if calculator::evaluate(q).is_some() {
        items.push(RootItem::Calc);
    }
    items.extend(
        commands
            .into_iter()
            .filter(|c| q.is_empty() || matches(q, &format!("{} {} {}", c.title(), c.subtitle(), c.keywords())))
            .map(RootItem::Command),
    );
    if !q.is_empty() {
        items.extend(change_case::root_items(q).into_iter().map(RootItem::Case));
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_items_for_query() {
        assert_eq!(items("", false).len(), 5);
        assert_eq!(items("", true)[2], RootItem::Command(Command::Accessibility));
        assert_eq!(items("2+2", false), [RootItem::Calc]);
        assert_eq!(items("snake", false), [RootItem::Case(Case::Snake)]);
        assert_eq!(items("quitter", false), [RootItem::Command(Command::Quit)]);
    }
}
