//! macOS system actions: locking, sleeping, the Trash, appearance, sound and disks.
//!
//! Finder and System Events are driven through AppleScript, so macOS asks once for
//! permission to control them (Privacy & Security › Automation).

use std::process::Command;

/// AppleScript's "not allowed to send Apple events" error.
const NOT_AUTHORIZED: &str = "-1743";
const KEY_Q: u16 = 12;

/// Presses ⌃⌘Q, the system shortcut that locks the screen. Needs Accessibility access.
pub fn lock_screen() {
    use core_graphics::event::CGEventFlags;
    super::macos::send_key(KEY_Q, CGEventFlags::CGEventFlagCommand | CGEventFlags::CGEventFlagControl);
}

pub fn sleep() -> Result<(), String> {
    run(Command::new("pmset").arg("sleepnow")).map(|_| ())
}

pub fn empty_trash() -> Result<(), String> {
    osascript(r#"tell application "Finder" to empty trash"#, "Finder").map(|_| ())
}

pub fn toggle_dark_mode() -> Result<(), String> {
    osascript(
        r#"tell application "System Events" to tell appearance preferences to set dark mode to not dark mode"#,
        "System Events",
    )
    .map(|_| ())
}

/// Returns whether the sound is now muted.
pub fn toggle_mute() -> Result<bool, String> {
    let out = osascript(
        "set muted to not (output muted of (get volume settings))\nset volume output muted muted\nreturn muted",
        "",
    )?;
    Ok(out.trim() == "true")
}

/// Ejects every ejectable disk and returns how many there were.
pub fn eject_disks() -> Result<usize, String> {
    let out = osascript(
        r#"tell application "Finder"
    set ejectable to every disk whose ejectable is true
    repeat with d in ejectable
        eject d
    end repeat
    return count of ejectable
end tell"#,
        "Finder",
    )?;
    Ok(out.trim().parse().unwrap_or(0))
}

/// Runs an AppleScript and returns what it printed. `controls` names the app it drives, for the
/// message shown when Beamstream is not allowed to.
fn osascript(script: &str, controls: &str) -> Result<String, String> {
    run(Command::new("osascript").arg("-e").arg(script)).map_err(|e| {
        if e.contains(NOT_AUTHORIZED) {
            format!("Allow Beamstream to control {controls} in Privacy & Security › Automation")
        } else {
            e
        }
    })
}

fn run(command: &mut Command) -> Result<String, String> {
    let out = command.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(if err.is_empty() { format!("Failed ({})", out.status) } else { err })
    }
}
