// SPDX-License-Identifier: GPL-3.0-only
//! The stored Stremio add-ons of the Add-ons section (Chat Master D-332, D-345, D-402,
//! D-483, D-486): adding one from its URL, turning one on or off, removing one with the trash
//! on its row, the Stremio account's sign-in, import at start and sign-out, and the `Browse
//! add-ons` page.

use egsob_core::{
    Action, COMMUNITY_ADDONS, STREMIO_API, Store, StremioAdd, StremioAddon, StremioImport,
    StremioSignIn, log, remove_stremio, set_stremio_enabled, stremio_account, stremio_at_start,
    stremio_sign_out,
};

use super::SettingsScreen;
use super::addon_rows::AddonRow;
use super::browse::{BrowseOutcome, BrowsePage};
use crate::screen::entry_screen::EntryScreen;

/// The header's message on the `Browse add-ons` page.
const BROWSE_MESSAGE: &str = "Browse add-ons";

/// The text-entry screen's name for a Stremio add-on's URL (it is not a secret).
pub const STREMIO_URL: &str = "stremio.url";

/// The text-entry screen's title for a Stremio add-on's URL.
pub const URL_TITLE: &str = "Stremio add-on URL";

/// The text-entry screen's name for the account's e-mail (stored only after a sign-in).
pub const EMAIL_ENTRY: &str = "stremio.sign_in.email";

/// The text-entry screen's name for the account's password (never stored, D-478).
pub const PASSWORD_ENTRY: &str = "stremio.sign_in.password";

/// The stored Stremio add-ons, the one being added, the account and its sign-in and import,
/// and whether the add-ons changed since Home last asked.
#[derive(Default)]
pub struct StremioRows {
    addons: Vec<StremioAddon>,
    adding: Option<StremioAdd>,
    changed: bool,
    account: Option<String>,
    email: String,
    signing_in: Option<StremioSignIn>,
    importing: Option<StremioImport>,
    /// Stremio's API ([`STREMIO_API`]; a test's own server).
    api: String,
    /// The `Browse add-ons` page, over the Add-ons section (D-486).
    pub(super) browse: Option<BrowsePage>,
    /// The community list's address ([`COMMUNITY_ADDONS`]; a test's own server).
    catalog: String,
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
            importing: StremioImport::start(STREMIO_API, store),
            api: STREMIO_API.to_owned(),
            catalog: COMMUNITY_ADDONS.to_owned(),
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

    /// Takes the add-on being added, the sign-in, the import and the community list once
    /// each is done: true when one is (stored or not), so the rows show again. A sign-in
    /// starts an import.
    pub fn poll(&mut self, store: &Store) -> bool {
        let listed = (self.browse.as_mut()).is_some_and(|browse| browse.poll(store));
        let added = (self.adding.as_ref()).and_then(|adding| adding.poll(store));
        let signed_in = (self.signing_in.as_ref()).and_then(|sign_in| sign_in.poll(store));
        let imported = (self.importing.as_ref()).and_then(|import| import.poll(store));
        if added.is_some() {
            self.adding = None;
        }
        if signed_in.is_some() {
            self.signing_in = None;
            self.importing = StremioImport::start(&self.api, store);
        }
        if imported.is_some() {
            self.importing = None;
        }
        let done = [added, signed_in, imported];
        if done.contains(&Some(true)) || imported.is_some() {
            self.account = stremio_account(store);
            self.reload(store);
        }
        if let (Some(browse), Some(_)) = (&mut self.browse, added) {
            let urls: Vec<&str> = self.addons.iter().map(|addon| addon.url.as_str()).collect();
            browse.installed(&urls);
        }
        listed || done.iter().any(Option::is_some)
    }

    /// What the account's row shows (D-483): `signing in…`, `Sign in`, the question before a
    /// sign-out, or the e-mail and how many add-ons came from the account.
    pub fn account_state(&self, confirming: bool) -> String {
        match &self.account {
            _ if self.signing_in.is_some() => "signing in…".to_owned(),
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
    /// How many rows the Add-ons section has: the account, `Browse add-ons`, `Add Stremio
    /// add-on`, the loaded add-ons and the Stremio add-ons.
    pub(super) fn addon_rows(&self) -> usize {
        3 + self.addons.names().count() + self.stremio.len()
    }

    /// OK, Left or Right on row `row` of the Add-ons section (D-402): OK on `Browse add-ons`
    /// opens its page (D-486); on `Add Stremio add-on` OK asks for a URL, not while an add-on
    /// is being added; on a loaded add-on OK opens its page and
    /// Left and Right enable or disable it (true when it changed, D-372); on a Stremio add-on
    /// OK turns it on or off, Right goes to its trash, where OK removes it, and Left back.
    pub(super) fn on_addon_row(&mut self, row: usize, action: Action) -> bool {
        match self.addon_at(row) {
            AddonRow::Account => self.on_account_row(action),
            AddonRow::Loaded(index) => return self.on_loaded_row(index, action),
            AddonRow::Browse if action == Action::Ok && self.store.is_ok() => {
                self.stremio.browse = Some(BrowsePage::open(&self.stremio.catalog));
            }
            AddonRow::Add if action == Action::Ok => self.ask_url(),
            AddonRow::Browse | AddonRow::Add => {}
            AddonRow::Stremio(index) => self.on_stremio_row(index, action),
        }
        false
    }

    /// OK on the account's row (D-483): signed out it asks for the e-mail, then the password;
    /// signed in, the first OK asks `Sign out?` (on the focus's trash place, which any move
    /// leaves) and the second signs out. Left and Right leave the question.
    fn on_account_row(&mut self, action: Action) {
        let (Some(focus), Ok(store)) = (&mut self.focus, &self.store) else {
            return;
        };
        let confirming = focus.on_trash();
        focus.set_on_trash(action == Action::Ok && self.stremio.signed_in() && !confirming);
        if action != Action::Ok || self.stremio.signing_in.is_some() {
            return;
        }
        if !self.stremio.signed_in() {
            self.entry = Some(EntryScreen::new(EMAIL_ENTRY, "Stremio e-mail", false));
        } else if confirming {
            self.stremio.sign_out(store);
        }
    }

    /// Takes the text of a closed text-entry screen named `name`: a Stremio add-on's URL, the
    /// account's e-mail (then the password is asked), its password (the sign-in starts), or
    /// a secret to store.
    pub(super) fn take_entry(&mut self, name: &str, text: &str) {
        match name {
            STREMIO_URL => self.stremio.add(text),
            EMAIL_ENTRY => {
                text.clone_into(&mut self.stremio.email);
                self.entry = Some(EntryScreen::new(PASSWORD_ENTRY, "Stremio password", true));
            }
            PASSWORD_ENTRY => {
                let (api, email) = (&self.stremio.api, &self.stremio.email);
                self.stremio.signing_in = Some(StremioSignIn::start(api, email, text));
            }
            _ => self.store_secret(name, text),
        }
    }

    /// Does `action` on the `Browse add-ons` page: Back returns to the Add-ons section; OK on
    /// an add-on installs it (D-332), not while an add-on is being added.
    pub(super) fn on_browse(&mut self, action: Action) -> bool {
        let Some(browse) = &mut self.stremio.browse else {
            return false;
        };
        match browse.act(action) {
            BrowseOutcome::Close => self.stremio.browse = None,
            BrowseOutcome::Install(index) if self.stremio.adding.is_none() => {
                if let Some(url) = browse.addon(index).map(|addon| addon.url.clone()) {
                    browse.set_installing(index);
                    self.stremio.add(&url);
                }
            }
            BrowseOutcome::Install(_) | BrowseOutcome::Stay => {}
        }
        false
    }

    /// The header's message on the `Browse add-ons` page (D-486).
    pub fn frame_message(&self) -> &'static str {
        if self.stremio.browse.is_some() {
            BROWSE_MESSAGE
        } else {
            ""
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
mod browse_tests;
#[cfg(test)]
mod tests;
