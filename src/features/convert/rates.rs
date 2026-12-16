//! Currency exchange rates: the European Central Bank's daily reference rates, fetched from
//! frankfurter.dev only when a currency conversion is typed, at most every few hours, and kept in
//! rates.json for offline use. Nothing is fetched for someone who never converts money.

use crate::app::shared::Shared;
use crate::storage;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use eframe::egui;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::Arc;

const FILE: &str = "rates.json";
const SOURCE: &str = "https://api.frankfurter.dev/v1/latest";
/// The ECB publishes once a working day; checking more often than this is pointless.
const REFRESH_AFTER_SECS: i64 = 6 * 3600;
const TIMEOUT_SECS: &str = "10";

/// After a failed fetch (offline, say), the next try waits this long, so typing doesn't retry on every key.
const RETRY_AFTER_SECS: i64 = 60;

static FETCHING: AtomicBool = AtomicBool::new(false);
static LAST_TRY: AtomicI64 = AtomicI64::new(0);

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rates {
    /// The day the rates were published, as "2026-11-20".
    pub date: String,
    /// Units of each currency for one euro, by ISO code.
    per_euro: HashMap<String, f64>,
    /// When they were last fetched, in Unix seconds.
    fetched_at: i64,
}

/// What the rate service answers.
#[derive(Deserialize)]
struct Answer {
    date: String,
    rates: HashMap<String, f64>,
}

impl Rates {
    pub fn load() -> Rates {
        storage::dir().and_then(|d| storage::read(&d, FILE)).unwrap_or_default()
    }

    #[cfg(test)]
    pub fn with(per_euro: &[(&str, f64)]) -> Rates {
        let per_euro = per_euro.iter().map(|(c, r)| (c.to_string(), *r)).collect();
        Rates { date: "2026-01-02".into(), per_euro, fetched_at: 0 }
    }

    /// Units of `code` for one euro; None for a currency without a rate.
    pub fn per_euro(&self, code: &str) -> Option<f64> {
        if code == "EUR" {
            return Some(1.0);
        }
        self.per_euro.get(code).copied()
    }

    fn is_stale(&self) -> bool {
        chrono::Utc::now().timestamp() - self.fetched_at > REFRESH_AFTER_SECS
    }
}

/// Fetches new rates in the background when the saved ones are old; does nothing if a fetch is
/// running or one was tried less than a minute ago. Called when a currency conversion is typed.
pub fn refresh(shared: Arc<Shared>, ctx: egui::Context) {
    let now = chrono::Utc::now().timestamp();
    if !shared.rates.lock().unwrap().is_stale() || now - LAST_TRY.load(Ordering::SeqCst) < RETRY_AFTER_SECS {
        return;
    }
    if FETCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    LAST_TRY.store(now, Ordering::SeqCst);
    std::thread::spawn(move || {
        if let Some(rates) = fetch() {
            if let Some(dir) = storage::dir() {
                storage::write(&dir, FILE, &rates, false);
            }
            *shared.rates.lock().unwrap() = rates;
            ctx.request_repaint();
        }
        FETCHING.store(false, Ordering::SeqCst);
    });
}

fn fetch() -> Option<Rates> {
    let out = std::process::Command::new("curl").args(["-fsSL", "--max-time", TIMEOUT_SECS, SOURCE]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let answer: Answer = serde_json::from_slice(&out.stdout).ok()?;
    Some(Rates { date: answer.date, per_euro: answer.rates, fetched_at: chrono::Utc::now().timestamp() })
}
