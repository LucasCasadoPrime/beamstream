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

impl App {
    pub(super) fn hide(&mut self) {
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
    pub(super) fn put_text(&mut self, text: &str, paste: bool) {
        #[cfg(target_os = "macos")]
        {
            let cc = crate::platform::write_clipboard(text);
            self.shared.own_change.store(cc, Ordering::SeqCst);
            self.hide();
            if paste {
                mac::hand_back(self.shared.clone(), mac::HandBack::AfterHide);
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (text, paste);
    }

    /// Converts the selected text of the app in front, then pastes the result there (or only copies).
    /// Uses the selection captured by the hotkey, else reads it once the app is back in front.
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
    use super::HAND_BACK_DELAY_MS;
    use crate::app::shared::Shared;
    use crate::features::change_case::Case;
    use crate::platform;
    use std::sync::atomic::Ordering;
    use std::sync::Arc;
    use std::time::Duration;

    pub enum HandBack {
        /// Wait for the app in front to take focus back.
        AfterHide,
        /// It already has focus.
        Now,
    }

    /// The previous app is in front again: press ⌘V there.
    pub fn hand_back(shared: Arc<Shared>, when: HandBack) {
        std::thread::spawn(move || {
            if let HandBack::AfterHide = when {
                std::thread::sleep(Duration::from_millis(HAND_BACK_DELAY_MS));
            }
            if platform::accessibility_trusted(false) {
                platform::send_key_with_command(platform::KEY_V);
            } else {
                platform::accessibility_trusted(true);
                shared.notify("Copied. Allow Accessibility access to paste automatically");
            }
        });
    }

    pub fn convert_selection(shared: Arc<Shared>, case: Case, captured: Option<String>, paste: bool) {
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(HAND_BACK_DELAY_MS));
            let text = captured.or_else(|| {
                if platform::accessibility_trusted(false) {
                    platform::selected_text_ax().or_else(platform::selected_text_by_copy)
                } else {
                    None
                }
            });
            let Some(text) = text else {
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
            let cc = platform::write_clipboard(&case.apply(&text));
            shared.own_change.store(cc, Ordering::SeqCst);
            if paste {
                hand_back(shared, HandBack::Now);
            }
        });
    }
}
