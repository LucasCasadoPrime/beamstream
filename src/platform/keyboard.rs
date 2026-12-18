//! Turns the keyboard off for a while with an event tap, so it can be cleaned.
//!
//! The tap is created through CoreGraphics directly rather than `core_graphics::event::CGEventTap`: that
//! wrapper builds its mask from an enum without system-defined events (media, brightness and volume
//! keys), and would hand those events to its callback as an invalid enum value.
//!
//! The end time is checked on the tap's own thread, so the keyboard comes back even if the window or
//! the UI thread is stuck.

use core_foundation::base::TCFType;
use core_foundation::mach_port::{CFMachPort, CFMachPortInvalidate, CFMachPortRef};
use core_foundation::runloop::{kCFRunLoopDefaultMode, CFRunLoop};
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// Key down (10), key up (11), modifier changes (12) and system-defined events (14).
pub const EVENT_MASK: u64 = (1 << 10) | (1 << 11) | (1 << 12) | (1 << 14);

const SESSION_EVENT_TAP: u32 = 1;
const HEAD_INSERT: u32 = 0;
const ACTIVE: u32 = 0;
const TAP_DISABLED_BY_TIMEOUT: u32 = 0xFFFF_FFFE;
const TAP_DISABLED_BY_USER_INPUT: u32 = 0xFFFF_FFFF;
/// How often the thread wakes to check the end time and the stop flag.
const SLICE: Duration = Duration::from_millis(200);

pub const NEEDS_ACCESS: &str = "Beamstream needs Accessibility to turn the keyboard off";

type TapCallback = extern "C" fn(*const c_void, u32, *mut c_void, *mut c_void) -> *mut c_void;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn CGEventTapCreate(
        tap: u32,
        place: u32,
        options: u32,
        mask: u64,
        callback: TapCallback,
        info: *mut c_void,
    ) -> CFMachPortRef;
    fn CGEventTapEnable(tap: CFMachPortRef, enable: bool);
}

/// A keyboard that is off; `turn_back_on` ends it early. Cloning shares the same run.
#[derive(Clone)]
pub struct KeyboardOff {
    stop: Arc<AtomicBool>,
    ends_at: Instant,
}

impl KeyboardOff {
    /// When the keyboard comes back on by itself.
    pub fn ends_at(&self) -> Instant {
        self.ends_at
    }

    /// Stopped or past its end: the keyboard is on, or will be within a fraction of a second.
    pub fn is_over(&self) -> bool {
        over(self.stop.load(Ordering::SeqCst), self.ends_at, Instant::now())
    }

    /// Ends the run within a fraction of a second; `on_end` is then called as usual.
    pub fn turn_back_on(&self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

fn over(stopped: bool, ends_at: Instant, now: Instant) -> bool {
    stopped || now >= ends_at
}

/// Drops key events until `duration` has passed or `turn_back_on` is called, then calls `on_end` on
/// the tap's thread. Fails, without turning anything off, when macOS refuses the tap (no
/// Accessibility).
pub fn turn_off(duration: Duration, on_end: impl FnOnce() + Send + 'static) -> Result<KeyboardOff, String> {
    let stop = Arc::new(AtomicBool::new(false));
    let ends_at = Instant::now() + duration;
    let (tx, rx) = mpsc::channel::<Result<(), String>>();
    let flag = stop.clone();
    std::thread::spawn(move || {
        // The callback reads the tap from here to turn it back on; it is only called while this
        // thread runs its run loop, so the reference stays valid.
        let holder = AtomicPtr::new(null_mut::<c_void>());
        let info = &holder as *const AtomicPtr<c_void> as *mut c_void;
        let raw = unsafe { CGEventTapCreate(SESSION_EVENT_TAP, HEAD_INSERT, ACTIVE, EVENT_MASK, drop_keys, info) };
        if raw.is_null() {
            let _ = tx.send(Err(NEEDS_ACCESS.to_string()));
            return;
        }
        holder.store(raw as *mut c_void, Ordering::SeqCst);
        let port = unsafe { CFMachPort::wrap_under_create_rule(raw) };
        let Ok(source) = port.create_runloop_source(0) else {
            unsafe { CFMachPortInvalidate(raw) };
            let _ = tx.send(Err("Could not turn the keyboard off".to_string()));
            return;
        };
        let run_loop = CFRunLoop::get_current();
        let mode = unsafe { kCFRunLoopDefaultMode };
        run_loop.add_source(&source, mode);
        unsafe { CGEventTapEnable(raw, true) };
        let _ = tx.send(Ok(()));
        while !flag.load(Ordering::SeqCst) {
            let left = ends_at.saturating_duration_since(Instant::now());
            if left.is_zero() {
                break;
            }
            CFRunLoop::run_in_mode(mode, left.min(SLICE), false);
            // macOS may have disabled the tap between two events; keys must not leak until the end.
            unsafe { CGEventTapEnable(raw, true) };
        }
        run_loop.remove_source(&source, mode);
        unsafe { CFMachPortInvalidate(raw) };
        on_end();
    });
    rx.recv().map_err(|_| "Could not turn the keyboard off".to_string())??;
    Ok(KeyboardOff { stop, ends_at })
}

/// Drops every key event; when macOS disables the tap, turns it back on and lets that notice through.
extern "C" fn drop_keys(_proxy: *const c_void, kind: u32, event: *mut c_void, info: *mut c_void) -> *mut c_void {
    if kind == TAP_DISABLED_BY_TIMEOUT || kind == TAP_DISABLED_BY_USER_INPUT {
        let tap = unsafe { &*(info as *const AtomicPtr<c_void>) }.load(Ordering::SeqCst);
        if !tap.is_null() {
            unsafe { CGEventTapEnable(tap as CFMachPortRef, true) };
        }
        return event;
    }
    null_mut()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mask_covers_keys_modifiers_and_media_keys() {
        assert_eq!(EVENT_MASK, 0b0101_1100_0000_0000);
    }

    #[test]
    fn run_is_over_when_stopped_or_past_its_end() {
        let now = Instant::now();
        let later = now + Duration::from_secs(30);
        assert!(!over(false, later, now));
        assert!(over(true, later, now));
        assert!(over(false, now, later));
    }
}
