// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-on rows of Settings' Add-ons category (Chat Master D-332, D-345): `Add
//! Stremio add-on`, above the loaded add-ons, and under them each stored add-on (`on`/`off`,
//! OK toggles) and `Remove <name>`.

use egsob_core::{
    Action, Store, StremioAdd, StremioAddon, log, remove_stremio, set_stremio_enabled,
    stremio_at_start,
};

use super::SettingsScreen;
use super::addon_rows::AddonRow;
use crate::screen::entry_screen::EntryScreen;

/// The text-entry screen's name for a Stremio add-on's URL (it is not a secret).
pub const STREMIO_URL: &str = "stremio.url";

/// The text-entry screen's title for a Stremio add-on's URL.
pub const URL_TITLE: &str = "Stremio add-on URL";

/// The first Stremio row.
const ADD_TITLE: &str = "Add Stremio add-on";

/// What OK on a Stremio row asks of the settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StremioOk {
    /// Nothing more.
    Stay,
    /// Open the text-entry screen for a URL.
    Entry,
    /// An add-on was turned on or off or removed.
    Changed,
}

/// The stored Stremio add-ons, the one being added, and whether they changed since Home
/// last asked.
#[derive(Default)]
pub struct StremioRows {
    addons: Vec<StremioAddon>,
    adding: Option<StremioAdd>,
    changed: bool,
}

impl StremioRows {
    /// The add-ons stored in `store`, and the VM's add-on when it is to be added (D-337).
    pub fn load(store: Option<&Store>) -> Self {
        let Some(store) = store else {
            return Self::default();
        };
        let mut rows = Self {
            adding: stremio_at_start(store),
            ..Self::default()
        };
        rows.reload(store);
        rows.changed = false;
        rows
    }

    /// How many add-ons are turned on.
    pub fn enabled_count(&self) -> usize {
        self.addons.iter().filter(|addon| addon.enabled).count()
    }

    /// How many rows there are.
    pub fn len(&self) -> usize {
        1 + 2 * self.addons.len()
    }

    /// The name of row `row`.
    pub fn label(&self, row: usize) -> String {
        match (row.checked_sub(1), self.addon(row)) {
            (Some(index), Some(addon)) if index % 2 == 0 => addon.name.clone(),
            (Some(_), Some(addon)) => format!("Remove {}", addon.name),
            _ => ADD_TITLE.to_owned(),
        }
    }

    /// The value of row `row`: `adding…` on the first row while an add-on is being added,
    /// `on` or `off` on an add-on's row.
    pub fn value(&self, row: usize) -> String {
        match (row.checked_sub(1), self.addon(row)) {
            (None, _) if self.adding.is_some() => "adding…".to_owned(),
            (Some(index), Some(addon)) if index % 2 == 0 => {
                if addon.enabled { "On" } else { "Off" }.to_owned()
            }
            _ => String::new(),
        }
    }

    /// What OK does on row `row`: the first row asks for a URL (not while an add-on is
    /// being added), an add-on's row turns it on or off, `Remove <name>` removes it.
    pub fn ok(&mut self, row: usize, store: &Store) -> StremioOk {
        let changed = match (row.checked_sub(1), self.addon(row)) {
            (None, _) if self.adding.is_none() => return StremioOk::Entry,
            (Some(index), Some(addon)) if index % 2 == 0 => {
                set_stremio_enabled(store, addon, !addon.enabled)
            }
            (Some(_), Some(addon)) => remove_stremio(store, addon),
            _ => false,
        };
        if !changed {
            return StremioOk::Stay;
        }
        self.reload(store);
        StremioOk::Changed
    }

    /// Starts adding the add-on whose manifest is at `url`.
    pub fn add(&mut self, url: &str) {
        self.adding = Some(StremioAdd::start(url));
    }

    /// Takes the add-on being added once its manifest was read: true when it is done
    /// (stored or not), so the rows show again.
    pub fn poll(&mut self, store: &Store) -> bool {
        let Some(done) = self.adding.as_ref().and_then(|adding| adding.poll(store)) else {
            return false;
        };
        self.adding = None;
        if done {
            self.reload(store);
        }
        true
    }

    /// The add-on of row `row`.
    fn addon(&self, row: usize) -> Option<&StremioAddon> {
        self.addons.get(row.checked_sub(1)? / 2)
    }

    /// Whether an add-on was added, turned on or off or removed since the last call.
    pub fn take_changed(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }

    /// Reads the stored add-ons again, after a change.
    fn reload(&mut self, store: &Store) {
        self.changed = true;
        self.addons = store.stremio_addons().unwrap_or_else(|error| {
            log::warn(&format!("stremio add-ons: {error}"));
            Vec::new()
        });
    }
}

impl SettingsScreen {
    /// How many rows the Add-ons category has: the loaded add-ons, then the Stremio rows.
    pub(super) fn addon_rows(&self) -> usize {
        self.addons.names().count() + self.stremio.len()
    }

    /// OK, Left or Right on row `row` of the Add-ons category: on a loaded add-on OK opens its
    /// page and Left and Right enable or disable it (true when it changed, D-372); OK on a
    /// Stremio row acts on it (D-332).
    pub(super) fn on_addon_row(&mut self, row: usize, action: Action) -> bool {
        let row = match self.addon_at(row) {
            AddonRow::Loaded(index) => return self.on_loaded_row(index, action),
            AddonRow::Add => 0,
            AddonRow::Stremio(index) => index + 1,
        };
        let (Action::Ok, Ok(store)) = (action, &self.store) else {
            return false;
        };
        match self.stremio.ok(row, store) {
            StremioOk::Entry => self.entry = Some(EntryScreen::new(STREMIO_URL, URL_TITLE, false)),
            StremioOk::Changed => self.update_rows(),
            StremioOk::Stay => {}
        }
        false
    }

    /// Takes the Stremio add-on being added once its manifest was read; true when the
    /// screen must show again.
    pub fn poll_stremio(&mut self) -> bool {
        let Ok(store) = &self.store else {
            return false;
        };
        let done = self.stremio.poll(store);
        if done {
            self.update_rows();
        }
        done
    }

    /// Whether a Stremio add-on was added, turned on or off or removed since the last call
    /// (Home then loads its rows again).
    pub fn take_stremio_changed(&mut self) -> bool {
        self.stremio.take_changed()
    }

    /// Gives the focus the Add-ons category's new number of rows.
    fn update_rows(&mut self) {
        let rows = self.addon_rows();
        if let Some(focus) = &mut self.focus {
            focus.set_addon_rows(rows);
        }
    }
}

#[cfg(test)]
mod tests;
