//! State shared between the UI and the background threads (hotkey, tray, clipboard watcher).

use crate::features::ai::{Conversation, Models};
use crate::features::apps::Catalog;
use crate::features::clipboard::History;
use crate::features::convert::Rates;
use crate::features::extensions::runner::Results;
use crate::features::files;
use crate::features::processes::Processes;
use crate::features::store::Store;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicIsize};
use std::sync::Mutex;

/// How many recent temporary writes are remembered; a paste makes two.
const IGNORED_KEPT: usize = 8;

/// What the hotkey saw when it opened the window: the app that was in front and its selected text.
#[derive(Default)]
pub struct Summon {
    pub generation: u64,
    pub selection: Option<String>,
    pub prev_app: Option<String>,
}

pub struct Shared {
    pub history: Mutex<History>,
    pub apps: Mutex<Catalog>,
    pub files: Mutex<files::Index>,
    pub rates: Mutex<Rates>,
    pub processes: Mutex<Processes>,
    /// The latest results of each extension.
    pub extension_results: Mutex<Results>,
    /// The Extension Store's catalog and the installs in progress.
    pub store: Mutex<Store>,
    /// The conversation in the AI view, written to as answers stream in.
    pub ai: Mutex<Conversation>,
    /// The models Ollama has installed, as last checked.
    pub ai_models: Mutex<Models>,
    pub summon: Mutex<Summon>,
    pub visible: AtomicBool,
    /// Pasteboard change count of our own last write.
    pub own_change: AtomicIsize,
    /// Change counts of temporary writes (a paste, then the clipboard put back), which the history skips.
    ignored_changes: Mutex<VecDeque<isize>>,
    /// A message for the footer, sent from a background thread.
    pub toast: Mutex<Option<String>>,
    /// The `caffeinate` process of Keep Awake, while it runs.
    pub awake: Mutex<Option<super::stay_on::Awake>>,
    /// The keyboard, while Disable Keyboard has it off.
    #[cfg(target_os = "macos")]
    pub keyboard_off: Mutex<Option<crate::platform::keyboard::KeyboardOff>>,
}

impl Shared {
    pub fn new(history: History, apps: Catalog, rates: Rates) -> Shared {
        Shared {
            history: Mutex::new(history),
            apps: Mutex::new(apps),
            files: Mutex::new(files::Index::default()),
            rates: Mutex::new(rates),
            processes: Mutex::new(Processes::default()),
            extension_results: Mutex::new(Results::default()),
            store: Mutex::new(Store::default()),
            ai: Mutex::new(Conversation::default()),
            ai_models: Mutex::new(Models::default()),
            summon: Mutex::new(Summon::default()),
            visible: AtomicBool::new(true),
            own_change: AtomicIsize::new(-1),
            ignored_changes: Mutex::new(VecDeque::new()),
            toast: Mutex::new(None),
            awake: Mutex::new(None),
            #[cfg(target_os = "macos")]
            keyboard_off: Mutex::new(None),
        }
    }

    pub fn ignore_change(&self, change_count: isize) {
        let mut ignored = self.ignored_changes.lock().unwrap();
        ignored.push_back(change_count);
        if ignored.len() > IGNORED_KEPT {
            ignored.pop_front();
        }
    }

    pub fn is_ignored(&self, change_count: isize) -> bool {
        self.ignored_changes.lock().unwrap().contains(&change_count)
    }

    pub fn notify(&self, text: impl Into<String>) {
        *self.toast.lock().unwrap() = Some(text.into());
    }
}

#[cfg(target_os = "macos")]
mod summon {
    use super::Shared;
    use crate::platform;
    use eframe::egui;
    use objc2::MainThreadMarker;
    use std::sync::atomic::Ordering;

    impl Shared {
        /// Shows the launcher, remembering what was in front so the UI starts fresh at the root.
        pub fn open(&self, ctx: &egui::Context, mtm: MainThreadMarker, prev_app: Option<String>, selection: Option<String>) {
            {
                let mut s = self.summon.lock().unwrap();
                s.generation += 1;
                s.prev_app = prev_app;
                s.selection = selection;
            }
            self.visible.store(true, Ordering::SeqCst);
            platform::show_app(mtm);
            ctx.request_repaint();
        }

        /// Hotkey pressed: hide if we are in front, otherwise capture the app in front
        /// and its selected text, then show the launcher.
        pub fn toggle(&self, ctx: &egui::Context, mtm: MainThreadMarker) {
            let our_pid = std::process::id() as i32;
            let front = platform::frontmost_app();
            let we_are_front = front.as_ref().map(|f| f.1 == our_pid).unwrap_or(false);
            if self.visible.load(Ordering::SeqCst) && we_are_front {
                self.visible.store(false, Ordering::SeqCst);
                platform::hide_app(mtm);
                return;
            }
            let (prev_app, selection) = match front {
                Some((name, pid)) if pid != our_pid => (Some(name), platform::selected_text_ax()),
                _ => (None, None),
            };
            self.open(ctx, mtm, prev_app, selection);
        }
    }
}
