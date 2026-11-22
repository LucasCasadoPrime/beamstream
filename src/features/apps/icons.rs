//! App and file icons, rendered one at a time on a worker thread and kept as textures.

use eframe::egui::{self, ColorImage, TextureHandle, TextureId, TextureOptions};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};

/// Rendered size in pixels: sharp at the row's 24 points on a Retina screen.
const SIZE: usize = 64;

pub struct Icons {
    /// Finished renders; None when the icon could not be read.
    /// By key: a bundle's path, or a name shared by files of one type.
    textures: HashMap<String, Option<TextureHandle>>,
    pending: HashSet<String>,
    requests: Sender<(String, PathBuf)>,
    results: Receiver<(String, Option<ColorImage>)>,
}

impl Icons {
    pub fn new(ctx: &egui::Context) -> Icons {
        let (requests, todo) = channel::<(String, PathBuf)>();
        let (done, results) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            for (key, path) in todo {
                let image = render(&path);
                if done.send((key, image)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Icons { textures: HashMap::new(), pending: HashSet::new(), requests, results }
    }

    /// The icon of the bundle at `path`, or None while it is being rendered.
    pub fn get(&mut self, ctx: &egui::Context, path: &Path) -> Option<TextureId> {
        self.get_shared(ctx, &path.to_string_lossy(), path)
    }

    /// The icon stored under `key`, rendered from `path` the first time, so that files of one
    /// type can share a single texture. None while it is being rendered.
    pub fn get_shared(&mut self, ctx: &egui::Context, key: &str, path: &Path) -> Option<TextureId> {
        while let Ok((k, image)) = self.results.try_recv() {
            self.pending.remove(&k);
            let texture = image.map(|img| ctx.load_texture(k.as_str(), img, TextureOptions::LINEAR));
            self.textures.insert(k, texture);
        }
        if let Some(texture) = self.textures.get(key) {
            return texture.as_ref().map(|t| t.id());
        }
        if self.pending.insert(key.to_string()) {
            let _ = self.requests.send((key.to_string(), path.to_path_buf()));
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
