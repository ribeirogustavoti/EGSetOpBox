// SPDX-License-Identifier: GPL-3.0-only
//! The loaded add-ons' rows of Settings' Add-ons category (Chat Master D-289): each one's
//! state, and turning it on or off.

use egsob_core::log;

use super::SettingsScreen;

impl SettingsScreen {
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

    /// The Add-ons category's row value (D-289, D-332): a loaded add-on's, else a Stremio
    /// row's.
    pub(super) fn addon_value(&self, row: usize) -> String {
        match row.checked_sub(self.addons.names().count()) {
            Some(row) => self.stremio.value(row),
            None => self.enabled_value(row),
        }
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
