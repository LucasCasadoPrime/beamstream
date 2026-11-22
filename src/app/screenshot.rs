//! `--screenshot <path>`: renders a few frames, saves the window as PNG and exits.

use eframe::egui;

/// Frames to render first, so fonts and layout have settled.
const WARMUP_FRAMES: u32 = 120;

pub struct Run {
    path: String,
    frames: u32,
    requested: bool,
}

impl Run {
    pub fn new(path: String) -> Run {
        Run { path, frames: 0, requested: false }
    }

    /// Called every frame; exits the process once the picture is saved.
    pub fn tick(&mut self, ctx: &egui::Context) {
        self.frames += 1;
        ctx.request_repaint();
        if self.frames >= WARMUP_FRAMES && !self.requested {
            self.requested = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let shot = ctx.input(|i| {
            i.raw.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(image) = shot {
            self.save(&image);
        }
    }

    fn save(&self, image: &egui::ColorImage) -> ! {
        let [w, h] = image.size;
        let mut bytes = Vec::with_capacity(w * h * 4);
        for c in &image.pixels {
            bytes.extend_from_slice(&c.to_srgba_unmultiplied());
        }
        if let Some(parent) = std::path::Path::new(&self.path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match image::save_buffer(&self.path, &bytes, w as u32, h as u32, image::ColorType::Rgba8) {
            Ok(()) => std::process::exit(0),
            Err(e) => {
                eprintln!("could not save screenshot: {e}");
                std::process::exit(1);
            }
        }
    }
}
