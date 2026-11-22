//! Clipboard settings: how long history is kept and what ↩ does on an entry.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KeepFor {
    Day,
    Week,
    Month,
    ThreeMonths,
    SixMonths,
    Year,
    Unlimited,
}

pub const KEEP_OPTIONS: [KeepFor; 7] = [
    KeepFor::Day,
    KeepFor::Week,
    KeepFor::Month,
    KeepFor::ThreeMonths,
    KeepFor::SixMonths,
    KeepFor::Year,
    KeepFor::Unlimited,
];

impl KeepFor {
    pub fn label(self) -> &'static str {
        match self {
            KeepFor::Day => "1 Day",
            KeepFor::Week => "7 Days",
            KeepFor::Month => "1 Month",
            KeepFor::ThreeMonths => "3 Months",
            KeepFor::SixMonths => "6 Months",
            KeepFor::Year => "1 Year",
            KeepFor::Unlimited => "Unlimited",
        }
    }

    /// Length in minutes.
    pub fn minutes(self) -> Option<i64> {
        const DAY: i64 = 1440;
        match self {
            KeepFor::Day => Some(DAY),
            KeepFor::Week => Some(7 * DAY),
            KeepFor::Month => Some(30 * DAY),
            KeepFor::ThreeMonths => Some(90 * DAY),
            KeepFor::SixMonths => Some(180 * DAY),
            KeepFor::Year => Some(365 * DAY),
            KeepFor::Unlimited => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PrimaryAction {
    Paste,
    Copy,
}

pub const PRIMARY_ACTIONS: [PrimaryAction; 2] = [PrimaryAction::Paste, PrimaryAction::Copy];

impl PrimaryAction {
    pub fn label(self) -> &'static str {
        match self {
            PrimaryAction::Paste => "Paste to Active App",
            PrimaryAction::Copy => "Copy to Clipboard",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub keep_history: KeepFor,
    pub primary_action: PrimaryAction,
    /// Apps whose copies are never recorded ("Disabled Applications").
    #[serde(default)]
    pub disabled_apps: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            keep_history: KeepFor::ThreeMonths,
            primary_action: PrimaryAction::Paste,
            disabled_apps: Vec::new(),
        }
    }
}

/// Number of choices in the settings list: the keep options, then the primary actions.
pub const OPTION_COUNT: usize = KEEP_OPTIONS.len() + PRIMARY_ACTIONS.len();

/// The settings after picking choice `index` of the settings list.
pub fn choose(current: &Settings, index: usize) -> Settings {
    let mut s = current.clone();
    if let Some(k) = KEEP_OPTIONS.get(index) {
        s.keep_history = *k;
    } else if let Some(a) = PRIMARY_ACTIONS.get(index - KEEP_OPTIONS.len()) {
        s.primary_action = *a;
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choose_maps_list_index() {
        let s = Settings::default();
        assert_eq!(choose(&s, 0).keep_history, KeepFor::Day);
        assert_eq!(choose(&s, 6).keep_history, KeepFor::Unlimited);
        assert_eq!(choose(&s, 8).primary_action, PrimaryAction::Copy);
        assert_eq!(choose(&s, 99).keep_history, s.keep_history);
    }
}
