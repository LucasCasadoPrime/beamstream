//! App icons, rendered one at a time on a worker thread and kept as textures.

use eframe::egui::{self, ColorImage, TextureHandle, TextureId, TextureOptions};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};

/// Rendered size in pixels: sharp at the row's 24 points on a Retina screen.
const SIZE: usize = 64;

pub struct Icons {
    /// Finished renders; None when the icon could not be read.
    textures: HashMap<PathBuf, Option<TextureHandle>>,
    pending: HashSet<PathBuf>,
    requests: Sender<PathBuf>,
    results: Receiver<(PathBuf, Option<ColorImage>)>,
}

impl Icons {
    pub fn new(ctx: &egui::Context) -> Icons {
        let (requests, todo) = channel::<PathBuf>();
        let (done, results) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            for path in todo {
                let image = render(&path);
                if done.send((path, image)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Icons { textures: HashMap::new(), pending: HashSet::new(), requests, results }
    }

    /// The icon of the bundle at `path`, or None while it is being rendered.
    pub fn get(&mut self, ctx: &egui::Context, path: &Path) -> Option<TextureId> {
        while let Ok((p, image)) = self.results.try_recv() {
            self.pending.remove(&p);
            let texture = image.map(|img| ctx.load_texture(p.to_string_lossy(), img, TextureOptions::LINEAR));
            self.textures.insert(p, texture);
        }
        if let Some(texture) = self.textures.get(path) {
            return texture.as_ref().map(|t| t.id());
        }
        if self.pending.insert(path.to_path_buf()) {
            let _ = self.requests.send(path.to_path_buf());
        }
        None
    }
}

fn render(path: &Path) -> Option<ColorImage> {
    #[cfg(target_os = "macos")]
    return crate::platform::apps::icon_rgba(path, SIZE).map(|rgba| ColorImage::from_rgba_premultiplied([SIZE, SIZE], &rgba));
    #[cfg(not(target_os = "macos"))]
    {
        let _ = path;
        None
    }
}
