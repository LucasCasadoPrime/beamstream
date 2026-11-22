//! The window in front, moved and resized through Accessibility, and the displays' usable areas.

use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
use core_foundation::string::{CFString, CFStringRef};
use core_graphics::geometry::{CGPoint, CGSize};
use objc2::MainThreadMarker;
use objc2_app_kit::NSScreen;
use std::ffi::c_void;

type AXUIElementRef = *const c_void;

/// AXValue kinds, from AXValue.h.
const AX_VALUE_CG_POINT: u32 = 1;
const AX_VALUE_CG_SIZE: u32 = 2;
/// Don't wait long on an app that is not responding.
const AX_TIMEOUT_SECS: f32 = 0.5;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
    fn AXUIElementCopyAttributeValue(element: AXUIElementRef, attribute: CFStringRef, value: *mut CFTypeRef) -> i32;
    fn AXUIElementSetAttributeValue(element: AXUIElementRef, attribute: CFStringRef, value: CFTypeRef) -> i32;
    fn AXUIElementSetMessagingTimeout(element: AXUIElementRef, timeout: f32) -> i32;
    fn AXValueCreate(kind: u32, value: *const c_void) -> CFTypeRef;
    fn AXValueGetValue(value: CFTypeRef, kind: u32, out: *mut c_void) -> bool;
}

/// x, y, width, height in points, with y growing downward from the top of the main display,
/// as Accessibility counts.
pub type Frame = [f64; 4];

/// A window of another app, released when dropped.
pub struct Window(AXUIElementRef);

impl Drop for Window {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}

/// The focused window of the app in front, unless that app is Beamstream. Needs Accessibility access.
pub fn focused() -> Option<Window> {
    let (_, pid) = super::frontmost_app()?;
    if pid == std::process::id() as i32 {
        return None;
    }
    unsafe {
        let app = AXUIElementCreateApplication(pid);
        if app.is_null() {
            return None;
        }
        AXUIElementSetMessagingTimeout(app, AX_TIMEOUT_SECS);
        let window = copy_attr(app, "AXFocusedWindow");
        CFRelease(app);
        window.map(|w| Window(w as AXUIElementRef))
    }
}

impl Window {
    pub fn frame(&self) -> Option<Frame> {
        unsafe {
            let mut origin = CGPoint::new(0.0, 0.0);
            let mut size = CGSize::new(0.0, 0.0);
            read_value(self.0, "AXPosition", AX_VALUE_CG_POINT, &mut origin as *mut CGPoint as *mut c_void)?;
            read_value(self.0, "AXSize", AX_VALUE_CG_SIZE, &mut size as *mut CGSize as *mut c_void)?;
            Some([origin.x, origin.y, size.width, size.height])
        }
    }

    /// Sizes, moves, then sizes again: a window moved to a smaller display is first held back by
    /// its old size, and one moved to a bigger display by its old position.
    pub fn set_frame(&self, [x, y, w, h]: Frame) {
        let size = CGSize::new(w, h);
        let origin = CGPoint::new(x, y);
        unsafe {
            write_value(self.0, "AXSize", AX_VALUE_CG_SIZE, &size as *const CGSize as *const c_void);
            write_value(self.0, "AXPosition", AX_VALUE_CG_POINT, &origin as *const CGPoint as *const c_void);
            write_value(self.0, "AXSize", AX_VALUE_CG_SIZE, &size as *const CGSize as *const c_void);
        }
    }
}

/// Each display's area without the menu bar and the Dock, the main display first.
pub fn screens(mtm: MainThreadMarker) -> Vec<Frame> {
    let screens = NSScreen::screens(mtm);
    // Cocoa counts y upward from the bottom of the main display; Accessibility downward from its top.
    let Some(main_height) = screens.iter().next().map(|s| s.frame().size.height) else { return Vec::new() };
    screens
        .iter()
        .map(|s| {
            let v = s.visibleFrame();
            [v.origin.x, main_height - v.origin.y - v.size.height, v.size.width, v.size.height]
        })
        .collect()
}

unsafe fn copy_attr(element: AXUIElementRef, name: &str) -> Option<CFTypeRef> {
    let attr = CFString::new(name);
    let mut value: CFTypeRef = std::ptr::null();
    let err = AXUIElementCopyAttributeValue(element, attr.as_concrete_TypeRef(), &mut value);
    (err == 0 && !value.is_null()).then_some(value)
}

unsafe fn read_value(element: AXUIElementRef, name: &str, kind: u32, out: *mut c_void) -> Option<()> {
    let value = copy_attr(element, name)?;
    let ok = AXValueGetValue(value, kind, out);
    CFRelease(value);
    ok.then_some(())
}

unsafe fn write_value(element: AXUIElementRef, name: &str, kind: u32, input: *const c_void) {
    let value = AXValueCreate(kind, input);
    if value.is_null() {
        return;
    }
    let attr = CFString::new(name);
    AXUIElementSetAttributeValue(element, attr.as_concrete_TypeRef(), value);
    CFRelease(value);
}
