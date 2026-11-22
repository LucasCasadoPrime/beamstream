//! Window layouts for the window in front: halves, quarters, maximize, center, next display.
//! Each has a global shortcut (⌃⌥ plus an arrow or a letter), which can be turned off in Settings.

pub mod view;

use super::preferences::Hotkey;
use crate::text::matches;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    LeftHalf,
    RightHalf,
    TopHalf,
    BottomHalf,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Maximize,
    Center,
    NextDisplay,
}

pub const ACTIONS: [Action; 11] = [
    Action::LeftHalf,
    Action::RightHalf,
    Action::TopHalf,
    Action::BottomHalf,
    Action::TopLeft,
    Action::TopRight,
    Action::BottomLeft,
    Action::BottomRight,
    Action::Maximize,
    Action::Center,
    Action::NextDisplay,
];

impl Action {
    pub fn title(self) -> &'static str {
        match self {
            Action::LeftHalf => "Left Half",
            Action::RightHalf => "Right Half",
            Action::TopHalf => "Top Half",
            Action::BottomHalf => "Bottom Half",
            Action::TopLeft => "Top Left Quarter",
            Action::TopRight => "Top Right Quarter",
            Action::BottomLeft => "Bottom Left Quarter",
            Action::BottomRight => "Bottom Right Quarter",
            Action::Maximize => "Maximize Window",
            Action::Center => "Center Window",
            Action::NextDisplay => "Move to Next Display",
        }
    }

    /// Extra words that should find this layout when searching.
    fn keywords(self) -> &'static str {
        match self {
            Action::LeftHalf => "window left half fenetre gauche moitie",
            Action::RightHalf => "window right half fenetre droite moitie",
            Action::TopHalf => "window top half fenetre haut moitie",
            Action::BottomHalf => "window bottom half fenetre bas moitie",
            Action::TopLeft => "window quarter corner fenetre quart coin haut gauche",
            Action::TopRight => "window quarter corner fenetre quart coin haut droite",
            Action::BottomLeft => "window quarter corner fenetre quart coin bas gauche",
            Action::BottomRight => "window quarter corner fenetre quart coin bas droite",
            Action::Maximize => "window maximize fill full fenetre agrandir plein ecran",
            Action::Center => "window center middle fenetre centrer milieu",
            Action::NextDisplay => "window display screen monitor next fenetre ecran suivant moniteur",
        }
    }

    /// Its global shortcut, as in common window managers: ⌃⌥ with arrows, U I J K, ↩ and C.
    pub fn hotkey(self) -> Hotkey {
        let key = match self {
            Action::LeftHalf | Action::NextDisplay => "Left",
            Action::RightHalf => "Right",
            Action::TopHalf => "Up",
            Action::BottomHalf => "Down",
            Action::TopLeft => "U",
            Action::TopRight => "I",
            Action::BottomLeft => "J",
            Action::BottomRight => "K",
            Action::Maximize => "Enter",
            Action::Center => "C",
        };
        let command = self == Action::NextDisplay;
        Hotkey { command, option: true, control: true, shift: false, key: key.into() }
    }
}

/// The layouts matching `query`; none for an empty query, so the root list stays short.
pub fn search(query: &str) -> Vec<Action> {
    let q = query.trim();
    if q.is_empty() {
        return Vec::new();
    }
    ACTIONS.into_iter().filter(|a| matches(q, &format!("{} {}", a.title(), a.keywords()))).collect()
}

/// A rectangle in screen points, with y growing downward from the top of the main display.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    fn overlap(&self, other: &Rect) -> f64 {
        let w = (self.x + self.w).min(other.x + other.w) - self.x.max(other.x);
        let h = (self.y + self.h).min(other.y + other.h) - self.y.max(other.y);
        w.max(0.0) * h.max(0.0)
    }
}

/// Where `window` goes for `action`, given the usable area of each display (without the menu bar
/// and Dock). None when there is no display.
pub fn place(action: Action, window: Rect, screens: &[Rect]) -> Option<Rect> {
    let current = (0..screens.len()).max_by(|&a, &b| window.overlap(&screens[a]).total_cmp(&window.overlap(&screens[b])))?;
    let s = screens[current];
    let (half_w, half_h) = ((s.w / 2.0).round(), (s.h / 2.0).round());
    Some(match action {
        Action::LeftHalf => Rect::new(s.x, s.y, half_w, s.h),
        Action::RightHalf => Rect::new(s.x + half_w, s.y, s.w - half_w, s.h),
        Action::TopHalf => Rect::new(s.x, s.y, s.w, half_h),
        Action::BottomHalf => Rect::new(s.x, s.y + half_h, s.w, s.h - half_h),
        Action::TopLeft => Rect::new(s.x, s.y, half_w, half_h),
        Action::TopRight => Rect::new(s.x + half_w, s.y, s.w - half_w, half_h),
        Action::BottomLeft => Rect::new(s.x, s.y + half_h, half_w, s.h - half_h),
        Action::BottomRight => Rect::new(s.x + half_w, s.y + half_h, s.w - half_w, s.h - half_h),
        Action::Maximize => s,
        Action::Center => {
            let (w, h) = (window.w.min(s.w), window.h.min(s.h));
            Rect::new((s.x + (s.w - w) / 2.0).round(), (s.y + (s.h - h) / 2.0).round(), w, h)
        }
        Action::NextDisplay => {
            // Same place and share of the display on the next one.
            let next = screens[(current + 1) % screens.len()];
            let (sx, sy) = (next.w / s.w, next.h / s.h);
            let (w, h) = ((window.w * sx).min(next.w).round(), (window.h * sy).min(next.h).round());
            let x = (next.x + (window.x - s.x) * sx).clamp(next.x, next.x + next.w - w).round();
            let y = (next.y + (window.y - s.y) * sy).clamp(next.y, next.y + next.h - h).round();
            Rect::new(x, y, w, h)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 1440×875 display under a 25-point menu bar, and a 1920×1080 one to its right.
    const SCREENS: [Rect; 2] = [Rect { x: 0.0, y: 25.0, w: 1440.0, h: 875.0 }, Rect { x: 1440.0, y: 0.0, w: 1920.0, h: 1080.0 }];

    #[test]
    fn halves_quarters_and_center() {
        let window = Rect::new(100.0, 100.0, 600.0, 400.0);
        assert_eq!(place(Action::LeftHalf, window, &SCREENS), Some(Rect::new(0.0, 25.0, 720.0, 875.0)));
        assert_eq!(place(Action::BottomRight, window, &SCREENS), Some(Rect::new(720.0, 463.0, 720.0, 437.0)));
        assert_eq!(place(Action::Maximize, window, &SCREENS), Some(SCREENS[0]));
        assert_eq!(place(Action::Center, window, &SCREENS), Some(Rect::new(420.0, 263.0, 600.0, 400.0)));
        // A window mostly on the second display is laid out there.
        let right = Rect::new(1400.0, 100.0, 800.0, 600.0);
        assert_eq!(place(Action::TopHalf, right, &SCREENS), Some(Rect::new(1440.0, 0.0, 1920.0, 540.0)));
        assert_eq!(place(Action::Maximize, window, &[]), None);
    }

    #[test]
    fn next_display_keeps_the_share_and_wraps() {
        let left_half = Rect::new(0.0, 25.0, 720.0, 875.0);
        assert_eq!(place(Action::NextDisplay, left_half, &SCREENS), Some(Rect::new(1440.0, 0.0, 960.0, 1080.0)));
        let on_second = Rect::new(1440.0, 0.0, 960.0, 1080.0);
        assert_eq!(place(Action::NextDisplay, on_second, &SCREENS), Some(Rect::new(0.0, 25.0, 720.0, 875.0)));
    }

    #[test]
    fn search_and_shortcuts() {
        assert_eq!(search("gauche moitie"), [Action::LeftHalf]);
        assert_eq!(search("maximize"), [Action::Maximize]);
        assert!(search("").is_empty());
        for action in ACTIONS {
            assert!(crate::platform::hotkeys::is_valid(&action.hotkey().spec()), "{}", action.title());
        }
        assert_eq!(Action::NextDisplay.hotkey().label(), "⌃⌥⌘ ←");
    }
}
