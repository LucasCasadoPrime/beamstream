//! Watches the pasteboard in the background and records each new text copy.

use crate::app::shared::Shared;
use eframe::egui;
use std::sync::Arc;

/// How often the pasteboard change count is checked.
#[cfg(target_os = "macos")]
const POLL_MS: u64 = 500;
/// How often entries past "Keep History For" are dropped.
#[cfg(target_os = "macos")]
const PRUNE_EVERY_SECS: u64 = 60;

pub fn start(shared: Arc<Shared>, ctx: egui::Context) {
    #[cfg(target_os = "macos")]
    std::thread::spawn(move || {
        use crate::platform;
        use std::sync::atomic::Ordering;
        use std::time::{Duration, Instant};

        let mut last = platform::change_count();
        let mut last_prune = Instant::now();
        loop {
            std::thread::sleep(Duration::from_millis(POLL_MS));
            if last_prune.elapsed() > Duration::from_secs(PRUNE_EVERY_SECS) {
                shared.history.lock().unwrap().prune();
                last_prune = Instant::now();
            }
            let cc = platform::change_count();
            if cc == last {
                continue;
            }
            last = cc;
            if shared.is_ignored(cc) {
                continue;
            }
            let clip = platform::read_clipboard();
            let Some(text) = clip.text else { continue };
            // Our own writes (pasting from history, case results) are recorded without a source app.
            let own = shared.own_change.load(Ordering::SeqCst) == cc;
            let source = if own { None } else { platform::frontmost_app().map(|a| a.0) };
            let mut h = shared.history.lock().unwrap();
            if own || h.rejection(&text, &clip.types, source.as_deref()).is_none() {
                h.add(text, source);
            }
            drop(h);
            ctx.request_repaint();
        }
    });
    #[cfg(not(target_os = "macos"))]
    let _ = (shared, ctx);
}
