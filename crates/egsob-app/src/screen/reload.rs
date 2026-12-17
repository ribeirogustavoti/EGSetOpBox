// SPDX-License-Identifier: GPL-3.0-only
//! The add-ons loaded again after the daily update put a newer copy in place (Chat Master
//! D-371): egsob looks once a minute and loads them again as soon as nothing plays.

use std::path::Path;
use std::time::{Duration, Instant};

use egsob_core::{ADDONS_DIR, AddonUpdates, LoadedAddons, UPDATES_DIR, log};

use super::{State, list_screen, relist};

/// How often egsob looks for an update put in place.
const EVERY: Duration = Duration::from_mins(1);

/// Whether an update waits to be loaded, and when egsob last looked.
pub(super) struct Reload {
    updates: AddonUpdates,
    looked: Option<Instant>,
    waiting: bool,
}

impl Reload {
    /// Watches the updates in `updates`.
    pub(super) fn watch(updates: &Path) -> Self {
        Self {
            updates: AddonUpdates::watch(updates),
            looked: None,
            waiting: false,
        }
    }

    /// Whether the add-ons must be loaded again at `now`: an update was put in place, seen at
    /// most a minute ago, and nothing plays (`idle`).
    pub(super) fn due(&mut self, idle: bool, now: Instant) -> bool {
        if self.looked.is_none_or(|at| now.duration_since(at) >= EVERY) {
            self.looked = Some(now);
            self.waiting |= self.updates.changed();
        }
        let due = self.waiting && idle;
        self.waiting &= !due;
        due
    }
}

impl Default for Reload {
    fn default() -> Self {
        Self::watch(Path::new(UPDATES_DIR))
    }
}

/// Loads the add-ons again when due and makes the channel list again, keeping the group
/// shown, and writes `add-ons reloaded`.
pub(super) fn tick(state: &mut State, idle: bool, now: Instant) {
    if !state.reload.due(idle, now) {
        return;
    }
    let updates = Some(Path::new(UPDATES_DIR));
    let store = state.settings.store();
    let addons = LoadedAddons::load_updated(Path::new(ADDONS_DIR), updates, store);
    state.settings.set_addons(addons);
    state.channels = state.settings.channels();
    (state.autoplay).replace_after(0, relist::items(&state.channels));
    list_screen::reset(state);
    log::info("add-ons reloaded");
}

#[cfg(test)]
mod tests;
