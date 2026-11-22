//! A keyboard launcher that stays running in the background and opens with ⌘Space.
//!
//! Layout: `features/` holds one folder per feature (logic in `mod.rs`, drawing in `view.rs`),
//! `ui/` the shared display pieces, `platform/` the macOS glue, and `app/` ties them together.

mod app;
mod features;
mod platform;
mod storage;
mod text;
mod ui;

use eframe::egui;
use ui::theme::{WINDOW_H, WINDOW_W};

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned());
    let screenshot =
        arg("--screenshot").map(|path| app::ScreenshotRequest { path, view: arg("--view"), query: arg("--query") });
    let quiet = screenshot.is_some();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Beamstream")
        .with_inner_size([WINDOW_W, WINDOW_H])
        .with_resizable(false)
        .with_decorations(false)
        .with_transparent(true)
        .with_window_level(egui::WindowLevel::AlwaysOnTop);
    if quiet {
        viewport = viewport.with_active(false);
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        run_and_return: false,
        event_loop_builder: Some(Box::new(move |builder| {
            // No Dock icon and no menu bar: the launcher lives in the background.
            #[cfg(target_os = "macos")]
            {
                use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
                builder.with_activation_policy(ActivationPolicy::Accessory);
                builder.with_default_menu(false);
                builder.with_activate_ignoring_other_apps(!quiet);
            }
            #[cfg(not(target_os = "macos"))]
            let _ = builder;
        })),
        ..Default::default()
    };
    eframe::run_native(
        "Beamstream",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, screenshot)))),
    )
}
