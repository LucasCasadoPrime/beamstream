//! Menu bar icon: shows the app is running, opens it and quits it, and while they run, turns the
//! keyboard back on and stops Keep Awake.

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use std::cell::Cell;
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

/// The menu bar icon; must be kept alive.
pub struct Tray {
    _icon: TrayIcon,
    menu: Menu,
    open: MenuItem,
    keyboard: MenuItem,
    awake: MenuItem,
    keyboard_shown: Cell<bool>,
    awake_shown: Cell<bool>,
}

impl Tray {
    /// Shows the current hotkey beside "Open Beamstream".
    pub fn set_hotkey_label(&self, hotkey: &str) {
        self.open.set_text(open_text(hotkey));
    }

    /// While the keyboard is off, offers to turn it back on, with the time `left`; hides it otherwise.
    pub fn set_keyboard_off(&self, left: Option<&str>) {
        let text = left.map(|l| format!("Turn Keyboard Back On ({l})"));
        self.show(&self.keyboard, &self.keyboard_shown, 1, text);
    }

    /// While Keep Awake runs, offers to stop it, with until when (`subtitle`); hides it otherwise.
    pub fn set_awake(&self, subtitle: Option<&str>) {
        let text = subtitle.map(|s| format!("Stop Keeping Awake ({s})"));
        // Below the keyboard item when both are there.
        let position = 1 + usize::from(self.keyboard_shown.get());
        self.show(&self.awake, &self.awake_shown, position, text);
    }

    fn show(&self, item: &MenuItem, shown: &Cell<bool>, position: usize, text: Option<String>) {
        match text {
            Some(t) => {
                item.set_text(t);
                if !shown.get() && self.menu.insert(item, position).is_ok() {
                    shown.set(true);
                }
            }
            None if shown.get() => {
                let _ = self.menu.remove(item);
                shown.set(false);
            }
            None => {}
        }
    }
}

fn open_text(hotkey: &str) -> String {
    format!("Open Beamstream   {hotkey}")
}

/// Builds the menu bar icon; `on_open` runs when "Open Beamstream" is chosen, `on_keyboard_on` and
/// `on_stop_awake` when their items, shown only while those run, are.
pub fn make(
    hotkey: &str,
    on_open: impl Fn() + Send + Sync + 'static,
    on_keyboard_on: impl Fn() + Send + Sync + 'static,
    on_stop_awake: impl Fn() + Send + Sync + 'static,
) -> Option<Tray> {
    let menu = Menu::new();
    let open = MenuItem::new(open_text(hotkey), true, None);
    let quit = MenuItem::new("Quit Beamstream", true, None);
    let _ = menu.append(&open);
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&quit);
    let keyboard = MenuItem::new("Turn Keyboard Back On", true, None);
    let awake = MenuItem::new("Stop Keeping Awake", true, None);
    let (open_id, quit_id) = (open.id().clone(), quit.id().clone());
    let (keyboard_id, awake_id) = (keyboard.id().clone(), awake.id().clone());
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
        if e.id == quit_id {
            std::process::exit(0);
        }
        if e.id == open_id {
            on_open();
        }
        if e.id == keyboard_id {
            on_keyboard_on();
        }
        if e.id == awake_id {
            on_stop_awake();
        }
    })));
    let icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu.clone()))
        .with_icon_templated(icon()?)
        .with_tooltip("Beamstream")
        .build()
        .ok()?;
    Some(Tray {
        _icon: icon,
        menu,
        open,
        keyboard,
        awake,
        keyboard_shown: Cell::new(false),
        awake_shown: Cell::new(false),
    })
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
