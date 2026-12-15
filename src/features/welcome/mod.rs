//! The welcome tour, shown the first time Beamstream opens: what it is, the hotkey (and the
//! Accessibility permission), then a few things to try. It can be shown again from the root search.

pub mod view;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// What Beamstream is.
    Hello,
    /// The hotkey and the Accessibility permission.
    Setup,
    /// A few things to try.
    Tour,
}

pub const STEPS: [Step; 3] = [Step::Hello, Step::Setup, Step::Tour];

/// Something to try on the last step: what it is, what to type, and what happens.
pub struct Example {
    pub title: &'static str,
    /// Typed in the search field, or pressed: shown as keys.
    pub keys: &'static [&'static str],
    pub result: &'static str,
}

pub const EXAMPLES: [Example; 3] = [
    Example {
        title: "Calculate and convert",
        keys: &["12 * 7", "10 km to mi"],
        result: "The answer shows first; ↩ copies it.",
    },
    Example {
        title: "Find what you copied",
        keys: &["clip"],
        result: "Your clipboard history, searchable; ↩ pastes an entry back.",
    },
    Example {
        title: "Arrange windows",
        keys: &["⌃⌥ ←", "⌃⌥ ↩"],
        result: "From any app: left half, maximize, quarters and more.",
    },
];

/// The step after `index`, or None after the last one.
pub fn next(index: usize) -> Option<usize> {
    (index + 1 < STEPS.len()).then_some(index + 1)
}

pub fn previous(index: usize) -> usize {
    index.saturating_sub(1)
}

/// The step named by `--view welcome:<n>` (1 to 3), for screenshots.
pub fn step_from_arg(arg: &str) -> Option<usize> {
    let n: usize = arg.strip_prefix("welcome")?.trim_start_matches(':').parse().unwrap_or(1);
    Some(n.clamp(1, STEPS.len()) - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps() {
        assert_eq!(next(0), Some(1));
        assert_eq!(next(2), None);
        assert_eq!(previous(0), 0);
        assert_eq!(step_from_arg("welcome"), Some(0));
        assert_eq!(step_from_arg("welcome:3"), Some(2));
        assert_eq!(step_from_arg("welcome:9"), Some(2));
        assert_eq!(step_from_arg("root"), None);
    }
}
