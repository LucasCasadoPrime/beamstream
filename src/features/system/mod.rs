//! System commands: lock the screen, sleep, empty the Trash, dark mode, mute, eject disks, turn the
//! keyboard off for cleaning, keep the Mac awake.

pub mod durations;
pub mod view;

use crate::text::matches;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    LockScreen,
    Sleep,
    EmptyTrash,
    ToggleDarkMode,
    ToggleMute,
    EjectDisks,
    DisableKeyboard,
    KeepAwake,
}

pub const ACTIONS: [Action; 8] = [
    Action::LockScreen,
    Action::Sleep,
    Action::EmptyTrash,
    Action::ToggleDarkMode,
    Action::ToggleMute,
    Action::EjectDisks,
    Action::DisableKeyboard,
    Action::KeepAwake,
];

impl Action {
    pub fn title(self) -> &'static str {
        match self {
            Action::LockScreen => "Lock Screen",
            Action::Sleep => "Sleep",
            Action::EmptyTrash => "Empty Trash",
            Action::ToggleDarkMode => "Toggle Dark Mode",
            Action::ToggleMute => "Toggle Mute",
            Action::EjectDisks => "Eject All Disks",
            Action::DisableKeyboard => "Disable Keyboard",
            Action::KeepAwake => "Keep Awake",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Action::LockScreen => "Ask for the password to come back",
            Action::Sleep => "Put the Mac to sleep",
            Action::EmptyTrash => "Delete the files in the Trash for good",
            Action::ToggleDarkMode => "Switch between light and dark appearance",
            Action::ToggleMute => "Turn the sound off or back on",
            Action::EjectDisks => "External drives and disk images",
            Action::DisableKeyboard => "Turn the keyboard off while you clean it",
            Action::KeepAwake => "Stop the Mac from going to sleep",
        }
    }

    /// Extra words that should find this command when searching.
    fn keywords(self) -> &'static str {
        match self {
            Action::LockScreen => "lock screen verrouiller ecran",
            Action::Sleep => "sleep veille suspendre",
            Action::EmptyTrash => "empty trash bin vider corbeille",
            Action::ToggleDarkMode => "dark light mode appearance theme sombre clair",
            Action::ToggleMute => "mute unmute sound volume son muet couper",
            Action::EjectDisks => "eject disks drives unmount ejecter disques",
            Action::DisableKeyboard => "disable keyboard clean cleaning keys clavier nettoyer nettoyage desactiver",
            Action::KeepAwake => "keep awake caffeinate prevent sleep stay on reveille veille empecher",
        }
    }

    /// Asks before running, since it cannot be undone.
    pub fn needs_confirmation(self) -> bool {
        self == Action::EmptyTrash
    }

    /// Opens a list of durations to choose from instead of running at once.
    pub fn opens_durations(self) -> bool {
        matches!(self, Action::DisableKeyboard | Action::KeepAwake)
    }

    /// Keeps the window open to show how it went; the others hide it first.
    pub fn reports_result(self) -> bool {
        matches!(self, Action::EmptyTrash | Action::EjectDisks)
    }
}

/// The system commands matching `query`; none for an empty query, so the root list stays short.
pub fn search(query: &str) -> Vec<Action> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    ACTIONS
        .into_iter()
        .filter(|a| matches(q, &format!("{} {} {}", a.title(), a.subtitle(), a.keywords())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_by_title_and_keywords() {
        assert!(search("").is_empty());
        assert_eq!(search("lock"), [Action::LockScreen]);
        assert_eq!(search("corbeille"), [Action::EmptyTrash]);
        assert_eq!(search("sombre"), [Action::ToggleDarkMode]);
        assert_eq!(search("eject"), [Action::EjectDisks]);
    }

    #[test]
    fn finds_keyboard_and_awake() {
        assert_eq!(search("nettoyer"), [Action::DisableKeyboard]);
        assert_eq!(search("caffeinate"), [Action::KeepAwake]);
        assert!(Action::KeepAwake.opens_durations() && !Action::Sleep.opens_durations());
    }
}
