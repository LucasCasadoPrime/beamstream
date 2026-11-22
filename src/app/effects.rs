//! Actions with side effects outside the window: hiding, writing the clipboard,
//! pasting into the app in front and converting its selected text.

use super::App;
use crate::features::apps;
use crate::features::change_case::Case;
use crate::features::clipboard::Entry;
use std::sync::atomic::Ordering;

/// Pause after hiding before sending keys to the app in front.
#[cfg(target_os = "macos")]
const HAND_BACK_DELAY_MS: u64 = 150;
/// Pause after ⌘V before putting the clipboard back, so the app has read what was pasted.
#[cfg(target_os = "macos")]
const RESTORE_DELAY_MS: u64 = 500;

impl App {
    pub(super) fn hide(&mut self) {
        self.cancel_recording();
        self.shared.visible.store(false, Ordering::SeqCst);
        self.was_focused = false;
        #[cfg(target_os = "macos")]
        if let Some(mtm) = objc2::MainThreadMarker::new() {
            crate::platform::hide_app(mtm);
        }
    }

    /// Opens the application and counts the launch, or with `reveal` shows it in Finder.
    pub(super) fn open_app(&mut self, app: &apps::App, reveal: bool) {
        self.hide();
        #[cfg(target_os = "macos")]
        if reveal {
            crate::platform::apps::reveal_in_finder(&app.path);
        } else {
            crate::platform::apps::open(&app.path);
            self.shared.apps.lock().unwrap().record_launch(&app.path);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (app, reveal);
    }

    /// Puts an entry back on the clipboard, then pastes it into the app in front (or only copies).
    pub(super) fn use_entry(&mut self, entry: &Entry, paste: bool) {
        self.shared.history.lock().unwrap().touch(entry.id);
        self.put_text(&entry.text, paste);
    }

    /// Writes text to the clipboard and hides, then pastes it into the app in front (or only copies).
    /// The text stays on the clipboard and in the history.
    pub(super) fn put_text(&mut self, text: &str, paste: bool) {
        #[cfg(target_os = "macos")]
        {
            let cc = crate::platform::write_clipboard(text);
            self.shared.own_change.store(cc, Ordering::SeqCst);
            self.hide();
            if paste {
                mac::hand_back(self.shared.clone());
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (text, paste);
    }

    /// Pastes text into the app in front, then puts back what the clipboard held before.
    pub(super) fn paste_text(&mut self, text: &str) {
        #[cfg(target_os = "macos")]
        {
            self.hide();
            mac::paste_text(self.shared.clone(), text.to_string());
        }
        #[cfg(not(target_os = "macos"))]
        let _ = text;
    }

    /// Converts the selected text of the app in front, then pastes the result there, leaving the
    /// clipboard as it was (or only copies the result). Uses the selection captured by the hotkey,
    /// else reads it once the app is back in front.
    pub(super) fn use_case(&mut self, case: Case, paste: bool) {
        #[cfg(target_os = "macos")]
        {
            let captured = self.selection.clone();
            self.hide();
            mac::convert_selection(self.shared.clone(), case, captured, paste);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (case, paste);
    }
}

#[cfg(target_os = "macos")]
mod mac {
    use super::{HAND_BACK_DELAY_MS, RESTORE_DELAY_MS};
    use crate::app::shared::Shared;
    use crate::features::change_case::Case;
    use crate::platform::{self, ClipboardSnapshot};
    use std::sync::atomic::Ordering;
    use std::sync::Arc;
    use std::time::Duration;

    const NEEDS_ACCESS: &str = "Copied. Allow Accessibility access to paste automatically";

    /// The previous app is in front again once we are hidden: press ⌘V there.
    pub fn hand_back(shared: Arc<Shared>) {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(HAND_BACK_DELAY_MS));
            if platform::accessibility_trusted(false) {
                platform::send_key_with_command(platform::KEY_V);
            } else {
                platform::accessibility_trusted(true);
                shared.notify(NEEDS_ACCESS);
            }
        });
    }

    pub fn paste_text(shared: Arc<Shared>, text: String) {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(HAND_BACK_DELAY_MS));
            let before = platform::save_clipboard();
            paste_temporarily(&shared, &text, &before);
        });
    }

    pub fn convert_selection(shared: Arc<Shared>, case: Case, captured: Option<String>, paste: bool) {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(HAND_BACK_DELAY_MS));
            // Saved before the ⌘C fallback can replace it with the selection.
            let before = platform::save_clipboard();
            let Some(text) = captured.or_else(|| read_selection(&shared)) else {
                let trusted = platform::accessibility_trusted(true);
                shared.notify(if trusted {
                    "No selected text found"
                } else {
                    "Allow Accessibility access to read the selected text"
                });
                shared.visible.store(true, Ordering::SeqCst);
                platform::on_main(platform::show_app);
                return;
            };
            let result = case.apply(&text);
            if paste {
                paste_temporarily(&shared, &result, &before);
            } else {
                let cc = platform::write_clipboard(&result);
                shared.own_change.store(cc, Ordering::SeqCst);
            }
        });
    }

    /// Reads the selection through Accessibility, else by pressing ⌘C; that copy is kept out of the history.
    fn read_selection(shared: &Shared) -> Option<String> {
        if !platform::accessibility_trusted(false) {
            return None;
        }
        platform::selected_text_ax().or_else(|| {
            let text = platform::selected_text_by_copy()?;
            shared.ignore_change(platform::change_count());
            Some(text)
        })
    }

    /// Writes `text`, presses ⌘V in the app in front, then puts `before` back on the clipboard.
    /// Without Accessibility access nothing can be pressed, so the text is left copied instead.
    fn paste_temporarily(shared: &Shared, text: &str, before: &ClipboardSnapshot) {
        if !platform::accessibility_trusted(false) {
            let cc = platform::write_clipboard(text);
            shared.own_change.store(cc, Ordering::SeqCst);
            platform::accessibility_trusted(true);
            shared.notify(NEEDS_ACCESS);
            return;
        }
        shared.ignore_change(platform::write_clipboard(text));
        platform::send_key_with_command(platform::KEY_V);
        std::thread::sleep(Duration::from_millis(RESTORE_DELAY_MS));
        shared.ignore_change(platform::restore_clipboard(before));
    }
}
