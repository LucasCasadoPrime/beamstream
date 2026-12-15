//! Extension actions: loading the installed ones, running them as the query changes, and doing
//! what their results ask.

use super::{App, View};
use crate::features::extensions::{self, runner, Extension, Item, Kind};
use std::path::PathBuf;

impl App {
    /// Rereads the extensions folder; a newly broken extension.json is reported once in the footer.
    /// Screenshot runs use the examples in the repository's extensions/ folder.
    pub(super) fn load_extensions(&mut self) {
        let dir = if self.screenshot.is_some() { Some(PathBuf::from("extensions")) } else { extensions::dir() };
        let Some(dir) = dir else { return };
        let (found, problems) = extensions::manifest::load_all(&dir);
        if problems != self.extension_problems {
            if let Some(first) = problems.first() {
                self.say(format!("Extension not loaded: {first}"));
            }
            self.extension_problems = problems;
        }
        self.extensions = found;
        self.shared.extension_results.lock().unwrap().forget_all();
    }

    pub(super) fn open_extension(&mut self, ext: Extension) {
        self.shared.extension_results.lock().unwrap().forget(&ext.id);
        self.active_extension = Some(ext);
        self.go(View::Extension);
    }

    /// Runs the extension the screen is showing results of, for what is typed now.
    pub(super) fn run_visible_extension(&self) {
        let (ext, query) = match self.view {
            View::Extension => match &self.active_extension {
                Some(ext) => (ext, self.query.trim()),
                None => return,
            },
            View::Root => match extensions::route(&self.query, &self.extensions) {
                Some(found) => found,
                None => return,
            },
            _ => return,
        };
        runner::request(self.shared.clone(), self.ctx.clone(), ext, query);
    }

    pub(super) fn extension_items(&self) -> Vec<Item> {
        let Some(ext) = &self.active_extension else { return Vec::new() };
        self.shared.extension_results.lock().unwrap().latest(&ext.id).items.to_vec()
    }

    /// Does what the result's ↩ action asks, or with `alternate` its ⌘↩ one.
    pub(super) fn use_extension_item(&mut self, ext: &Extension, item: &Item, alternate: bool) {
        let action = if alternate { &item.alt } else { &item.action };
        match action.clone().map(|a| a.kind) {
            Some(Kind::Open { target }) => self.open_url(&expand_home(&target)),
            Some(Kind::Copy { text }) => self.put_text(&text, false),
            Some(Kind::Paste { text }) => self.paste_text(&text),
            Some(Kind::Run { args }) => runner::run_action(self.shared.clone(), self.ctx.clone(), ext, args),
            None => {}
        }
    }

    /// Shows the extensions folder in Finder, creating it the first time.
    pub(super) fn open_extensions_folder(&mut self) {
        let Some(dir) = extensions::dir() else { return };
        if let Err(e) = std::fs::create_dir_all(&dir) {
            self.say(format!("Could not create the extensions folder: {e}"));
            return;
        }
        self.hide();
        #[cfg(target_os = "macos")]
        crate::platform::open_url(&dir.to_string_lossy());
    }
}

/// "~/Documents" as a full path; other targets unchanged.
fn expand_home(target: &str) -> String {
    match (target.strip_prefix("~/"), dirs::home_dir()) {
        (Some(rest), Some(home)) => home.join(rest).to_string_lossy().into_owned(),
        _ => target.to_string(),
    }
}
