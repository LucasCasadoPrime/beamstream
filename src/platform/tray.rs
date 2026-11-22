//! Menu bar icon: shows the app is running, opens it and quits it.

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// The menu bar icon; must be kept alive.
pub struct Tray {
    _icon: TrayIcon,
    open: MenuItem,
}

impl Tray {
    /// Shows the current hotkey beside "Open Beamstream".
    pub fn set_hotkey_label(&self, hotkey: &str) {
        self.open.set_text(open_text(hotkey));
    }
}

fn open_text(hotkey: &str) -> String {
    format!("Open Beamstream   {hotkey}")
}

/// Builds the menu bar icon; `on_open` runs when "Open Beamstream" is chosen.
pub fn make(hotkey: &str, on_open: impl Fn() + Send + Sync + 'static) -> Option<Tray> {
    let menu = Menu::new();
    let open = MenuItem::new(open_text(hotkey), true, None);
    let quit = MenuItem::new("Quit Beamstream", true, None);
    let _ = menu.append(&open);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&quit);
    let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        if e.id == quit_id {
            std::process::exit(0);
        }
        if e.id == open_id {
            on_open();
        }
    }));
    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(icon()?)
        .with_icon_as_template(true)
        .with_tooltip("Beamstream")
        .build()
        .ok()?;
    Some(Tray { _icon: icon, open })
}

/// A rounded square outline with a slanted bar inside, drawn in black for a template image.
fn icon() -> Option<Icon> {
    let size = 22u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let inside = |m: f32| fx > m && fx < size as f32 - m && fy > m && fy < size as f32 - m;
            let ring = inside(3.0) && !inside(5.0);
            let bar = inside(7.0) && ((fx - fy).abs() < 2.0);
            if ring || bar {
                let i = ((y * size + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[0, 0, 0, 255]);
            }
        }
    }
    Icon::from_rgba(rgba, size, size).ok()
}
