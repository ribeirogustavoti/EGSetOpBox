// SPDX-License-Identifier: GPL-3.0-only
//! The rows of the Add-ons section (Chat Master D-289, D-402): `Add Stremio add-on`, the
//! loaded add-ons, then the Stremio add-ons; each loaded add-on's state, and turning it on or
//! off.

use egsob_core::log;

use super::SettingsScreen;

/// The first row.
const ADD_TITLE: &str = "Add Stremio add-on";

/// A row of the Add-ons section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddonRow {
    /// `Add Stremio add-on`.
    Add,
    /// The loaded add-on at this index.
    Loaded(usize),
    /// The stored Stremio add-on at this index.
    Stremio(usize),
}

impl AddonRow {
    /// Row `row` of the section with `loaded` loaded add-ons.
    pub fn at(row: usize, loaded: usize) -> Self {
        match row.checked_sub(1) {
            None => Self::Add,
            Some(index) if index < loaded => Self::Loaded(index),
            Some(index) => Self::Stremio(index - loaded),
        }
    }
}

impl SettingsScreen {
    /// What row `row` of the section is.
    pub(super) fn addon_at(&self, row: usize) -> AddonRow {
        AddonRow::at(row, self.addons.names().count())
    }

    /// The label of row `row` of the section.
    pub(super) fn addon_label(&self, row: usize) -> String {
        match self.addon_at(row) {
            AddonRow::Loaded(index) => (self.addons.names().nth(index))
                .map_or_else(String::new, |(_, name)| name.to_owned()),
            AddonRow::Add => ADD_TITLE.to_owned(),
            AddonRow::Stremio(index) => self.stremio.name(index).to_owned(),
        }
    }

    /// How many add-ons are on: the box's enabled add-ons and the Stremio add-ons turned
    /// on (the Sources box, M11).
    pub fn addons_on(&self) -> usize {
        self.addons.enabled_count(self.store()) + self.stremio.enabled_count()
    }

    /// Enables loaded add-on `index` when it is disabled, else disables it, and writes `add-on
    /// <id> enabled|disabled` (D-289); with a database only. True when it changed.
    pub(super) fn toggle_addon(&self, index: usize) -> bool {
        let (Some((id, _)), Ok(store)) = (self.addons.names().nth(index), &self.store) else {
            return false;
        };
        // Enabled unless the table says disabled, as for the list (D-288).
        let enabled = matches!(store.addon_enabled(id), Ok(Some(false)));
        match store.set_addon_enabled(id, enabled) {
            Ok(()) => {
                let state = if enabled { "enabled" } else { "disabled" };
                log::info(&format!("add-on {id} {state}"));
                true
            }
            Err(error) => {
                log::warn(&format!("add-on {id}: {error}"));
                false
            }
        }
    }

    /// The value of row `row` of the section (D-289, D-332): `adding…` on the first row while
    /// an add-on is being added, an add-on's state, or `Remove` while the focus is on a
    /// Stremio add-on's trash (D-402).
    pub(super) fn addon_value(&self, row: usize) -> String {
        match self.addon_at(row) {
            AddonRow::Loaded(index) => self.enabled_value(index),
            AddonRow::Add if self.stremio.is_adding() => "adding…".to_owned(),
            AddonRow::Add => String::new(),
            AddonRow::Stremio(_) if self.is_trash(row) => "Remove".to_owned(),
            AddonRow::Stremio(index) if self.stremio.is_on(index) => "On".to_owned(),
            AddonRow::Stremio(_) => "Off".to_owned(),
        }
    }

    /// Whether the focus is on the trash of row `row`.
    fn is_trash(&self, row: usize) -> bool {
        (self.focus.as_ref()).is_some_and(|focus| focus.on_trash() && focus.row() == Some(row))
    }

    /// Loaded add-on `index`'s state: `enabled` or `disabled`; `unavailable` without a
    /// database, where every add-on is enabled.
    pub(super) fn enabled_value(&self, index: usize) -> String {
        let (Some((id, _)), Ok(store)) = (self.addons.names().nth(index), &self.store) else {
            return "unavailable".to_owned();
        };
        match store.addon_enabled(id) {
            Ok(Some(false)) => "disabled".to_owned(),
            Ok(_) => "enabled".to_owned(),
            Err(error) => {
                log::warn(&format!("add-on {id}: {error}"));
                "unreadable".to_owned()
            }
        }
    }
}

#[cfg(test)]
mod tests;
