// SPDX-License-Identifier: GPL-3.0-only
//! The loaded add-ons' rows of Settings' Add-ons category (Chat Master D-289): each one's
//! state, and turning it on or off.

use egsob_core::log;

use super::SettingsScreen;

impl SettingsScreen {
    /// Enables add-on `row` when it is disabled, else disables it, and writes `add-on <id>
    /// enabled|disabled` (D-289); with a database only. True when it changed.
    pub(super) fn toggle_addon(&self, row: usize) -> bool {
        let (Some((id, _)), Ok(store)) = (self.addons.names().nth(row), &self.store) else {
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

    /// An add-on's row value (D-289): `enabled` or `disabled`; `unavailable` without a
    /// database, where every add-on is enabled; a Stremio row's value (D-332).
    pub(super) fn addon_value(&self, row: usize) -> String {
        if let Some(row) = row.checked_sub(self.addons.names().count()) {
            return self.stremio.value(row);
        }
        let (Some((id, _)), Ok(store)) = (self.addons.names().nth(row), &self.store) else {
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
