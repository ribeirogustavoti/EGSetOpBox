// SPDX-License-Identifier: GPL-3.0-only
//! The stored Stremio add-ons of the Add-ons section (Chat Master D-332, D-345, D-402,
//! D-483): adding one from its URL, turning one on or off, removing one with the trash on its
//! row, and the Stremio account's state and sign-out.

use egsob_core::{
    Action, STREMIO_API, Store, StremioAdd, StremioAddon, log, remove_stremio, set_stremio_enabled,
    stremio_account, stremio_at_start, stremio_sign_out,
};

use super::SettingsScreen;
use super::addon_rows::AddonRow;
use crate::screen::entry_screen::EntryScreen;

/// The text-entry screen's name for a Stremio add-on's URL (it is not a secret).
pub const STREMIO_URL: &str = "stremio.url";

/// The text-entry screen's title for a Stremio add-on's URL.
pub const URL_TITLE: &str = "Stremio add-on URL";

/// The stored Stremio add-ons, the one being added, the account, and whether the add-ons
/// changed since Home last asked.
#[derive(Default)]
pub struct StremioRows {
    addons: Vec<StremioAddon>,
    adding: Option<StremioAdd>,
    changed: bool,
    account: Option<String>,
    /// Stremio's API ([`STREMIO_API`]; a test's own server).
    api: String,
}

impl StremioRows {
    /// The add-ons stored in `store`, and the VM's add-on when it is to be added (D-337).
    pub fn load(store: Option<&Store>) -> Self {
        let Some(store) = store else {
            return Self::default();
        };
        let mut rows = Self {
            adding: stremio_at_start(store),
            account: stremio_account(store),
            api: STREMIO_API.to_owned(),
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

    /// How many add-ons are stored.
    pub fn len(&self) -> usize {
        self.addons.len()
    }

    /// The name of add-on `index`.
    pub fn name(&self, index: usize) -> &str {
        (self.addons.get(index)).map_or("", |addon| addon.name.as_str())
    }

    /// Whether add-on `index` is turned on.
    pub fn is_on(&self, index: usize) -> bool {
        self.addons.get(index).is_some_and(|addon| addon.enabled)
    }

    /// Whether an add-on is being added.
    pub fn is_adding(&self) -> bool {
        self.adding.is_some()
    }

    /// Turns add-on `index` on when it is off, else off; true when it changed.
    pub fn toggle(&mut self, index: usize, store: &Store) -> bool {
        let changed = (self.addons.get(index))
            .is_some_and(|addon| set_stremio_enabled(store, addon, !addon.enabled));
        self.reload_if(changed, store)
    }

    /// Removes add-on `index`; true when it is gone.
    pub fn remove(&mut self, index: usize, store: &Store) -> bool {
        let changed = (self.addons.get(index)).is_some_and(|addon| remove_stremio(store, addon));
        self.reload_if(changed, store)
    }

    fn reload_if(&mut self, changed: bool, store: &Store) -> bool {
        if changed {
            self.reload(store);
        }
        changed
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

    /// What the account's row shows (D-483): `Sign in`, the question before a sign-out, or
    /// the e-mail and how many add-ons came from the account.
    pub fn account_state(&self, confirming: bool) -> String {
        match &self.account {
            None => "Sign in".to_owned(),
            Some(_) if confirming => "Sign out? Press OK again".to_owned(),
            Some(email) => {
                let count = self
                    .addons
                    .iter()
                    .filter(|addon| addon.from_account)
                    .count();
                format!("{email} · {count} add-ons")
            }
        }
    }

    /// Whether the box is signed in to the account.
    pub fn signed_in(&self) -> bool {
        self.account.is_some()
    }

    /// Signs out (D-483): the imported add-ons stay.
    fn sign_out(&mut self, store: &Store) {
        stremio_sign_out(&self.api, store);
        self.account = None;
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
    /// How many rows the Add-ons section has: the account, `Add Stremio add-on`, the loaded
    /// add-ons and the Stremio add-ons.
    pub(super) fn addon_rows(&self) -> usize {
        2 + self.addons.names().count() + self.stremio.len()
    }

    /// OK, Left or Right on row `row` of the Add-ons section (D-402): on the first row OK asks
    /// for a URL, not while an add-on is being added; on a loaded add-on OK opens its page and
    /// Left and Right enable or disable it (true when it changed, D-372); on a Stremio add-on
    /// OK turns it on or off, Right goes to its trash, where OK removes it, and Left back.
    pub(super) fn on_addon_row(&mut self, row: usize, action: Action) -> bool {
        match self.addon_at(row) {
            AddonRow::Account => self.on_account_row(action),
            AddonRow::Loaded(index) => return self.on_loaded_row(index, action),
            AddonRow::Add if action == Action::Ok => self.ask_url(),
            AddonRow::Add => {}
            AddonRow::Stremio(index) => self.on_stremio_row(index, action),
        }
        false
    }

    /// OK on the account's row (D-483): signed in, the first OK asks `Sign out?` (on the
    /// focus's trash place, which any move leaves) and the second signs out. Left and Right
    /// leave the question.
    fn on_account_row(&mut self, action: Action) {
        let (Some(focus), Ok(store)) = (&mut self.focus, &self.store) else {
            return;
        };
        let confirming = focus.on_trash();
        focus.set_on_trash(action == Action::Ok && self.stremio.signed_in() && !confirming);
        if action == Action::Ok && confirming {
            self.stremio.sign_out(store);
        }
    }

    /// Opens the text-entry screen for a URL, with a database, unless one is being added.
    fn ask_url(&mut self) {
        if self.store.is_ok() && !self.stremio.is_adding() {
            self.entry = Some(EntryScreen::new(STREMIO_URL, URL_TITLE, false));
        }
    }

    /// OK, Left or Right on Stremio add-on `index`.
    fn on_stremio_row(&mut self, index: usize, action: Action) {
        let (Some(focus), Ok(store)) = (&mut self.focus, &self.store) else {
            return;
        };
        if action != Action::Ok {
            focus.set_on_trash(action == Action::Right);
        } else if !focus.on_trash() {
            self.stremio.toggle(index, store);
        } else if self.stremio.remove(index, store) {
            self.update_rows();
        }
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
mod account_tests;
#[cfg(test)]
mod tests;
