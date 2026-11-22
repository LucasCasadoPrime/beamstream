//! macOS glue: showing and hiding the app, the pasteboard, the frontmost app,
//! reading the selected text and sending ⌘C / ⌘V to the app in front.

#![allow(unused_unsafe, deprecated)]

use core_foundation::base::{CFGetTypeID, CFRelease, CFTypeRef, TCFType};
use core_foundation::boolean::CFBoolean;
use core_foundation::dictionary::CFDictionary;
use core_foundation::string::{CFString, CFStringRef};
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::ProtocolObject;
use objc2::MainThreadMarker;
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSPasteboard, NSPasteboardItem, NSPasteboardTypeString,
    NSPasteboardWriting, NSRunningApplication, NSWorkspace,
};
use objc2_foundation::{NSArray, NSData, NSString};
use std::ffi::c_void;
use std::time::Duration;

/// Accessibility messaging timeout when reading the selected text.
const AX_TIMEOUT_SECS: f32 = 0.3;
/// Copy fallback: wait step and number of tries after pressing ⌘C.
const COPY_WAIT_STEP_MS: u64 = 20;
const COPY_WAIT_TRIES: u32 = 15;

type AXUIElementRef = *const c_void;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementCreateSystemWide() -> AXUIElementRef;
    fn AXUIElementCopyAttributeValue(element: AXUIElementRef, attribute: CFStringRef, value: *mut CFTypeRef) -> i32;
    fn AXUIElementSetMessagingTimeout(element: AXUIElementRef, timeout: f32) -> i32;
    fn AXIsProcessTrusted() -> bool;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> bool;
    static kAXTrustedCheckOptionPrompt: CFStringRef;
}

// ---------- the app's own window ----------

pub fn show_app(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    unsafe {
        app.unhide(None);
        app.activateIgnoringOtherApps(true);
        for w in app.windows().iter() {
            w.makeKeyAndOrderFront(None);
        }
    }
}

pub fn hide_app(mtm: MainThreadMarker) {
    let app = NSApplication::sharedApplication(mtm);
    unsafe { app.hide(None) };
}

/// Runs `f` on the main thread (now if we are on it).
pub fn on_main(f: impl FnOnce(MainThreadMarker) + Send + 'static) {
    if let Some(mtm) = MainThreadMarker::new() {
        f(mtm);
    } else {
        dispatch::Queue::main().exec_async(move || {
            if let Some(mtm) = MainThreadMarker::new() {
                f(mtm);
            }
        });
    }
}

// ---------- pasteboard ----------

pub fn change_count() -> isize {
    unsafe { NSPasteboard::generalPasteboard().changeCount() }
}

pub struct Clip {
    pub text: Option<String>,
    pub types: Vec<String>,
}

pub fn read_clipboard() -> Clip {
    unsafe {
        let pb = NSPasteboard::generalPasteboard();
        let types = pb
            .types()
            .map(|a| a.iter().map(|t| t.to_string()).collect())
            .unwrap_or_default();
        let text = pb.stringForType(NSPasteboardTypeString).map(|s| s.to_string());
        Clip { text, types }
    }
}

pub fn write_clipboard(text: &str) -> isize {
    unsafe {
        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        pb.setString_forType(&NSString::from_str(text), NSPasteboardTypeString);
        pb.changeCount()
    }
}

/// Everything on the pasteboard (each item with all its types), to put back after a temporary write.
pub struct ClipboardSnapshot(Vec<Vec<(String, Vec<u8>)>>);

pub fn save_clipboard() -> ClipboardSnapshot {
    autoreleasepool(|_| unsafe {
        let items = NSPasteboard::generalPasteboard().pasteboardItems().map(|items| {
            items
                .iter()
                .map(|item| {
                    item.types()
                        .iter()
                        .filter_map(|t| Some((t.to_string(), item.dataForType(&t)?.to_vec())))
                        .collect()
                })
                .collect()
        });
        ClipboardSnapshot(items.unwrap_or_default())
    })
}

/// Puts the saved items back and returns the new change count.
pub fn restore_clipboard(snapshot: &ClipboardSnapshot) -> isize {
    autoreleasepool(|_| unsafe {
        let pb = NSPasteboard::generalPasteboard();
        pb.clearContents();
        let items: Vec<Retained<ProtocolObject<dyn NSPasteboardWriting>>> = snapshot
            .0
            .iter()
            .map(|types| {
                let item = NSPasteboardItem::new();
                for (t, bytes) in types {
                    item.setData_forType(&NSData::with_bytes(bytes), &NSString::from_str(t));
                }
                ProtocolObject::from_retained(item)
            })
            .collect();
        if !items.is_empty() {
            pb.writeObjects(&NSArray::from_retained_slice(&items));
        }
        pb.changeCount()
    })
}

// ---------- other apps ----------

pub fn frontmost_app() -> Option<(String, i32)> {
    unsafe {
        let app = NSWorkspace::sharedWorkspace().frontmostApplication()?;
        let name = app.localizedName().map(|n| n.to_string()).unwrap_or_default();
        Some((name, app.processIdentifier()))
    }
}

/// An app with a Dock icon, as Running Processes shows it.
pub struct RunningApp {
    pub pid: i32,
    pub name: String,
    pub bundle: Option<std::path::PathBuf>,
}

pub fn running_apps() -> Vec<RunningApp> {
    autoreleasepool(|_| unsafe {
        NSWorkspace::sharedWorkspace()
            .runningApplications()
            .iter()
            .filter(|app| app.activationPolicy() == NSApplicationActivationPolicy::Regular)
            .map(|app| RunningApp {
                pid: app.processIdentifier(),
                name: app.localizedName().map(|n| n.to_string()).unwrap_or_default(),
                bundle: app.bundleURL().and_then(|url| url.path()).map(|p| p.to_string().into()),
            })
            .collect()
    })
}

/// Asks the process to quit (an app can still ask to save first), or with `force` stops it at once.
pub fn stop_process(pid: i32, force: bool) -> Result<(), String> {
    let asked = unsafe {
        NSRunningApplication::runningApplicationWithProcessIdentifier(pid)
            .map(|app| if force { app.forceTerminate() } else { app.terminate() })
    };
    if asked == Some(true) {
        return Ok(());
    }
    let signal = if force { "-KILL" } else { "-TERM" };
    let out = std::process::Command::new("kill").arg(signal).arg(pid.to_string()).output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().trim_start_matches("kill: ").to_string())
    }
}

pub fn accessibility_trusted(prompt: bool) -> bool {
    unsafe {
        if !prompt {
            return AXIsProcessTrusted();
        }
        let key = CFString::wrap_under_get_rule(kAXTrustedCheckOptionPrompt);
        let dict = CFDictionary::from_CFType_pairs(&[(key, CFBoolean::true_value())]);
        AXIsProcessTrustedWithOptions(dict.as_concrete_TypeRef() as *const c_void)
    }
}

unsafe fn copy_attr(element: AXUIElementRef, name: &str) -> Option<CFTypeRef> {
    let attr = CFString::new(name);
    let mut value: CFTypeRef = std::ptr::null();
    let err = AXUIElementCopyAttributeValue(element, attr.as_concrete_TypeRef(), &mut value);
    if err == 0 && !value.is_null() {
        Some(value)
    } else {
        None
    }
}

/// Selected text of the focused element, read through Accessibility.
/// Needs Accessibility permission.
pub fn selected_text_ax() -> Option<String> {
    if !accessibility_trusted(false) {
        return None;
    }
    unsafe {
        let system = AXUIElementCreateSystemWide();
        AXUIElementSetMessagingTimeout(system, AX_TIMEOUT_SECS);
        let focused = match copy_attr(system, "AXFocusedApplication") {
            Some(app) => {
                AXUIElementSetMessagingTimeout(app, AX_TIMEOUT_SECS);
                let el = copy_attr(app, "AXFocusedUIElement");
                CFRelease(app);
                el
            }
            None => copy_attr(system, "AXFocusedUIElement"),
        };
        CFRelease(system);
        let focused = focused?;
        let value = copy_attr(focused, "AXSelectedText");
        CFRelease(focused);
        let value = value?;
        if CFGetTypeID(value) != CFString::type_id() {
            CFRelease(value);
            return None;
        }
        let s = CFString::wrap_under_create_rule(value as CFStringRef).to_string();
        if s.is_empty() {
            None
        } else {
            Some(s)
        }
    }
}

/// Fallback: press ⌘C in the app in front and wait for the pasteboard to change.
pub fn selected_text_by_copy() -> Option<String> {
    let before = change_count();
    send_key_with_command(KEY_C);
    for _ in 0..COPY_WAIT_TRIES {
        std::thread::sleep(Duration::from_millis(COPY_WAIT_STEP_MS));
        if change_count() != before {
            return read_clipboard().text.filter(|t| !t.is_empty());
        }
    }
    None
}

pub const KEY_C: u16 = 8;
pub const KEY_V: u16 = 9;

pub fn send_key_with_command(key: u16) {
    send_key(key, core_graphics::event::CGEventFlags::CGEventFlagCommand);
}

/// Presses and releases `key` with the `flags` modifiers held.
pub(super) fn send_key(key: u16, flags: core_graphics::event::CGEventFlags) {
    use core_graphics::event::{CGEvent, CGEventTapLocation};
    use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
    let Ok(source) = CGEventSource::new(CGEventSourceStateID::HIDSystemState) else { return };
    for down in [true, false] {
        if let Ok(ev) = CGEvent::new_keyboard_event(source.clone(), key, down) {
            ev.set_flags(flags);
            ev.post(CGEventTapLocation::HID);
        }
    }
}

/// Opens a web address in the default browser.
pub fn open_url(url: &str) {
    let _ = std::process::Command::new("open").arg(url).spawn();
}

/// Opens System Settings at the keyboard shortcuts, where Spotlight's ⌘Space can be turned off.
pub fn open_shortcut_settings() {
    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.Keyboard-Settings.extension")
        .spawn();
}

pub fn open_accessibility_settings() {
    let _ = std::process::Command::new("open")
        .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
        .spawn();
}
