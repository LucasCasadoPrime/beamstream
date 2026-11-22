//! The root search: the commands, plus the calculator and case styles that match the query.

pub mod view;

use super::apps::{App, Catalog};
use super::{calculator, change_case, change_case::Case};
use crate::text::matches;

/// At most this many applications in the results, so commands stay in view.
const MAX_APPS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    ClipboardHistory,
    ChangeCase,
    ClipboardSettings,
    HotkeySetup,
    Accessibility,
    Settings,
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
            Command::Settings => "Beamstream Settings",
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
            Command::Settings => "Hotkey, launch at login",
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
            Command::Settings => "settings preferences hotkey shortcut login startup reglages raccourci demarrage",
            Command::Quit => "quit exit quitter",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum RootItem {
    /// The search field holds arithmetic; its answer is computed from the query.
    Calc,
    App(App),
    Command(Command),
    Case(Case),
}

/// What the root list shows for `query`, in order: the calculator, applications, commands,
/// case styles. `ask_accessibility` adds the permission command.
pub fn items(query: &str, ask_accessibility: bool, apps: &Catalog) -> Vec<RootItem> {
    let mut commands = vec![Command::ClipboardHistory, Command::ChangeCase, Command::ClipboardSettings, Command::HotkeySetup];
    if ask_accessibility {
        commands.insert(2, Command::Accessibility);
    }
    commands.extend([Command::Settings, Command::Quit]);

    let q = query.trim();
    let mut items = Vec::new();
    if calculator::evaluate(q).is_some() {
        items.push(RootItem::Calc);
    }
    items.extend(apps.search(q, MAX_APPS).into_iter().map(RootItem::App));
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
        let none = Catalog::with_apps(Vec::new());
        assert_eq!(items("", false, &none).len(), 6);
        assert_eq!(items("", true, &none)[2], RootItem::Command(Command::Accessibility));
        assert_eq!(items("2+2", false, &none), [RootItem::Calc]);
        assert_eq!(items("snake", false, &none), [RootItem::Case(Case::Snake)]);
        assert_eq!(items("quitter", false, &none), [RootItem::Command(Command::Quit)]);
    }

    #[test]
    fn apps_come_before_commands() {
        let quicktime = App { name: "QuickTime Player".into(), file_name: "QuickTime Player".into(), path: "/q.app".into() };
        let apps = Catalog::with_apps(vec![quicktime.clone()]);
        assert_eq!(items("", false, &apps).len(), 6);
        assert_eq!(items("qui", false, &apps), [RootItem::App(quicktime), RootItem::Command(Command::Quit)]);
    }
}
