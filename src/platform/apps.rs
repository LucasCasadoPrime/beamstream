//! macOS application bundles and files: their shown name, their icon, opening and revealing them;
//! and emoji drawn as images.

use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::AnyObject;
use objc2::{class, msg_send, AllocAnyThread};
use objc2_app_kit::{NSBitmapImageRep, NSDeviceRGBColorSpace, NSGraphicsContext, NSWorkspace};
use objc2_foundation::{NSFileManager, NSPoint, NSRect, NSSize, NSString, NSURL};
use std::path::Path;

/// Font size relative to the image, leaving room for the emoji's own margins.
const EMOJI_SCALE: f64 = 0.78;

/// The name Finder shows, localized ("Calculette" for Calculator.app on a French system).
pub fn display_name(path: &Path) -> Option<String> {
    let path = path.to_str()?;
    let name = autoreleasepool(|_| NSFileManager::defaultManager().displayNameAtPath(&NSString::from_str(path)).to_string());
    let name = name.strip_suffix(".app").unwrap_or(&name).trim().to_string();
    (!name.is_empty()).then_some(name)
}

/// The file's icon drawn at `size`×`size` pixels, as premultiplied RGBA rows.
pub fn icon_rgba(path: &Path, size: usize) -> Option<Vec<u8>> {
    let path = path.to_str()?;
    draw_rgba(size, || {
        let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(path));
        image.drawInRect(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size as f64, size as f64)));
        Some(())
    })
}

/// `text` drawn centered in the system font at `size`×`size` pixels; emoji come out in color.
pub fn text_rgba(text: &str, size: usize) -> Option<Vec<u8>> {
    draw_rgba(size, || unsafe {
        let string = NSString::from_str(text);
        let font: Option<Retained<AnyObject>> = msg_send![class!(NSFont), systemFontOfSize: size as f64 * EMOJI_SCALE];
        let attributes: Option<Retained<AnyObject>> = msg_send![class!(NSMutableDictionary), new];
        let (font, attributes) = (font?, attributes?);
        // The value of NSFontAttributeName.
        let key = NSString::from_str("NSFont");
        let _: () = msg_send![&*attributes, setObject: &*font, forKey: &*key];
        // White, for plain text on the dark rows; emoji keep their own colors.
        let white: Option<Retained<AnyObject>> = msg_send![class!(NSColor), whiteColor];
        let color_key = NSString::from_str("NSColor");
        let _: () = msg_send![&*attributes, setObject: &*white?, forKey: &*color_key];
        let measured: NSSize = msg_send![&*string, sizeWithAttributes: &*attributes];
        let at = NSPoint::new((size as f64 - measured.width) / 2.0, (size as f64 - measured.height) / 2.0);
        let _: () = msg_send![&*string, drawAtPoint: at, withAttributes: &*attributes];
        Some(())
    })
}

/// Runs `draw` into a `size`×`size` bitmap and returns its premultiplied RGBA rows.
fn draw_rgba(size: usize, draw: impl FnOnce() -> Option<()>) -> Option<Vec<u8>> {
    autoreleasepool(|_| unsafe {
        let side = size as isize;
        let rep = NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            side,
            side,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )?;
        let ctx = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)?;
        let previous = NSGraphicsContext::currentContext();
        NSGraphicsContext::setCurrentContext(Some(&ctx));
        let drawn = draw();
        ctx.flushGraphics();
        NSGraphicsContext::setCurrentContext(previous.as_deref());
        drawn?;

        let data = rep.bitmapData();
        let stride = rep.bytesPerRow() as usize;
        if data.is_null() || stride < size * 4 {
            return None;
        }
        let mut out = Vec::with_capacity(size * size * 4);
        for row in 0..size {
            out.extend_from_slice(std::slice::from_raw_parts(data.add(row * stride), size * 4));
        }
        Some(out)
    })
}

pub fn open(path: &Path) {
    let _ = std::process::Command::new("open").arg(path).spawn();
}

/// Moves a file or folder to the Trash, as Finder would.
pub fn move_to_trash(path: &Path) -> Result<(), String> {
    let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
    NSFileManager::defaultManager().trashItemAtURL_resultingItemURL_error(&url, None).map_err(|e| e.localizedDescription().to_string())
}

/// Shows the file selected in a Finder window.
pub fn reveal_in_finder(path: &Path) {
    let _ = std::process::Command::new("open").arg("-R").arg(path).spawn();
}
