//! Keeps the Mac awake with `caffeinate`, which macOS includes.

use crate::features::system::durations::caffeinate_args;
use std::process::{Child, Command, Stdio};

/// Starts `caffeinate` for `seconds`, or until it is killed when `None`. It watches Beamstream's
/// process, so quitting Beamstream ends it too.
pub fn start(seconds: Option<u64>) -> Result<Child, String> {
    Command::new("/usr/bin/caffeinate")
        .args(caffeinate_args(std::process::id(), seconds))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Could not start caffeinate: {e}"))
}
