//! macOS application bundles: their shown name, their icon, opening and revealing them.

use objc2::rc::autoreleasepool;
use objc2::AllocAnyThread;
use objc2_app_kit::{NSBitmapImageRep, NSDeviceRGBColorSpace, NSGraphicsContext, NSWorkspace};
use objc2_foundation::{NSFileManager, NSPoint, NSRect, NSSize, NSString};
use std::path::Path;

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
    autoreleasepool(|_| unsafe {
        let image = NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(path));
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
        image.drawInRect(NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(size as f64, size as f64)));
        ctx.flushGraphics();
        NSGraphicsContext::setCurrentContext(previous.as_deref());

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

/// Shows the file selected in a Finder window.
pub fn reveal_in_finder(path: &Path) {
    let _ = std::process::Command::new("open").arg("-R").arg(path).spawn();
}
