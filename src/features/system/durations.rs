//! How long Disable Keyboard and Keep Awake last, chosen from a list, and the text that shows it.

use super::Action;
use chrono::{DateTime, Local};
use std::time::Duration;

/// One row of the durations list; `seconds` is `None` for "until stopped".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Choice {
    pub label: &'static str,
    pub seconds: Option<u64>,
}

const fn choice(label: &'static str, seconds: u64) -> Choice {
    Choice { label, seconds: Some(seconds) }
}

/// Five minutes at most: long enough to clean a keyboard, short enough that a mistake costs little.
const KEYBOARD: [Choice; 4] =
    [choice("30 Seconds", 30), choice("1 Minute", 60), choice("2 Minutes", 120), choice("5 Minutes", 300)];

const AWAKE: [Choice; 5] = [
    choice("30 Minutes", 1800),
    choice("1 Hour", 3600),
    choice("2 Hours", 7200),
    choice("4 Hours", 14400),
    Choice { label: "Until Stopped", seconds: None },
];

/// The durations offered for `action`; none for commands that run at once.
pub fn choices(action: Action) -> &'static [Choice] {
    match action {
        Action::DisableKeyboard => &KEYBOARD,
        Action::KeepAwake => &AWAKE,
        _ => &[],
    }
}

/// Time left as `m:ss`, rounded up so the countdown reaches 0:00 only when it ends.
pub fn countdown(left: Duration) -> String {
    let secs = left.as_millis().div_ceil(1000);
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// What Keep Awake shows while it runs.
pub fn awake_subtitle(until: Option<DateTime<Local>>) -> String {
    match until {
        Some(t) => format!("On until {}", t.format("%H:%M")),
        None => "On until you stop it".to_string(),
    }
}

/// Arguments for `caffeinate`: `-d` keeps the display on, `-i` prevents idle sleep, and `-w` ends it
/// when Beamstream (`pid`) quits, so it never outlives the app.
pub fn caffeinate_args(pid: u32, seconds: Option<u64>) -> Vec<String> {
    let mut args = vec!["-d".to_string(), "-i".to_string(), "-w".to_string(), pid.to_string()];
    if let Some(s) = seconds {
        args.extend(["-t".to_string(), s.to_string()]);
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn keyboard_choices_end_at_five_minutes() {
        let s: Vec<_> = choices(Action::DisableKeyboard).iter().map(|c| c.seconds).collect();
        assert_eq!(s, [Some(30), Some(60), Some(120), Some(300)]);
        assert_eq!(choices(Action::DisableKeyboard)[0].label, "30 Seconds");
    }

    #[test]
    fn awake_choices_end_with_until_stopped() {
        let s: Vec<_> = choices(Action::KeepAwake).iter().map(|c| c.seconds).collect();
        assert_eq!(s, [Some(1800), Some(3600), Some(7200), Some(14400), None]);
        assert_eq!(choices(Action::KeepAwake)[4].label, "Until Stopped");
        assert!(choices(Action::Sleep).is_empty());
    }

    #[test]
    fn countdown_rounds_up() {
        assert_eq!(countdown(Duration::from_millis(41_200)), "0:42");
        assert_eq!(countdown(Duration::from_secs(300)), "5:00");
        assert_eq!(countdown(Duration::ZERO), "0:00");
    }

    #[test]
    fn awake_subtitle_says_until_when() {
        let t = Local.with_ymd_and_hms(2026, 12, 18, 15, 30, 0).unwrap();
        assert_eq!(awake_subtitle(Some(t)), "On until 15:30");
        assert_eq!(awake_subtitle(None), "On until you stop it");
    }

    #[test]
    fn caffeinate_follows_beamstream() {
        assert_eq!(caffeinate_args(42, Some(1800)), ["-d", "-i", "-w", "42", "-t", "1800"]);
        assert_eq!(caffeinate_args(42, None), ["-d", "-i", "-w", "42"]);
    }
}
