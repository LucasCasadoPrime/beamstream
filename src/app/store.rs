//! Extension Store actions: reading the catalog, installing, updating and uninstalling.

use super::{App, Confirm, Drawn, View};
use crate::features::extensions;
use crate::features::store::{self, install, Row, State};

impl App {
    pub(super) fn open_store(&mut self) {
        if self.screenshot.is_none() {
            store::refresh(self.shared.clone(), self.ctx.clone());
        }
        self.go(View::Store);
    }

    pub(super) fn store_items(&self) -> Vec<Row> {
        let installed: Vec<&str> = self.extensions.iter().map(|e| e.id.as_str()).collect();
        store::rows(&self.shared.store.lock().unwrap(), &installed, &self.query)
    }

    pub(super) fn shown_store(&self) -> Vec<Row> {
        if let Drawn::Store(rows) = &self.drawn { rows.clone() } else { self.store_items() }
    }

    /// ↩ installs or updates the extension, ⌘↩ shows its code on GitHub.
    pub(super) fn use_listing(&mut self, row: &Row, alternate: bool) {
        if alternate {
            self.open_url(&row.listing.page_url());
            return;
        }
        if row.state == State::Installing || self.screenshot.is_some() {
            return;
        }
        let Some(root) = extensions::dir() else { return };
        self.say(format!("Downloading {}…", row.listing.name));
        install::start(self.shared.clone(), self.ctx.clone(), row.listing.clone(), root);
    }

    /// ⌃X asks before uninstalling the selected extension; ↩ then confirms.
    pub(super) fn confirm_uninstall(&mut self) {
        let Some(row) = self.shown_store().get(self.list.selected).cloned() else { return };
        if row.state == State::Installed {
            self.confirm = Some(Confirm::Uninstall { id: row.listing.id, name: row.listing.name });
        }
    }

    /// Moves an installed extension's folder to the Trash, from where it can be put back.
    pub(super) fn uninstall(&mut self, id: &str) {
        if self.screenshot.is_some() {
            return;
        }
        let Some(ext) = self.extensions.iter().find(|e| e.id == id).cloned() else { return };
        #[cfg(target_os = "macos")]
        match crate::platform::apps::move_to_trash(&ext.dir) {
            Ok(()) => self.say(format!("Moved {} to the Trash", ext.manifest.name)),
            Err(e) => self.say(format!("Could not uninstall {}: {e}", ext.manifest.name)),
        }
        self.load_extensions();
    }

    /// Reads the extensions folder again after an install finished in the background.
    pub(super) fn load_installed_extensions(&mut self) {
        let changed = std::mem::take(&mut self.shared.store.lock().unwrap().changed);
        if changed {
            self.load_extensions();
        }
    }
}
