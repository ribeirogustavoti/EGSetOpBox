// SPDX-License-Identifier: GPL-3.0-only
//! The `Browse add-ons` page (Chat Master D-480, D-486): Stremio's community add-ons not on
//! the box, read each time the page opens, drawn as the Add-ons page's rows; a row says
//! when the list is being read or could not be, and OK there reads it again. OK on an add-on
//! installs it as a box add-on; once stored, its row leaves the page.

use egsob_core::{Action, Browsed, CommunityAddon, Store, StremioBrowse};
use slint::{ModelRc, VecModel};

use crate::screen::settings::ROWS;
use crate::screen::tile::{hue, initials};
use crate::ui::{AddonItem, AddonsView};

/// The message rows' name.
const COMMUNITY: &str = "Community add-ons";

/// Its field while the list is being read.
const LOADING: &str = "Loading add-ons…";

/// Its field when every add-on of the list is on the box.
const NONE_LEFT: &str = "All on the box";

/// The row when the list could not be read, and its field: OK reads it again.
const FAILED: (&str, &str) = ("Cannot read the add-on list", "Press OK to try again");

/// An add-on's field.
const INSTALL: &str = "Install";

/// Its field while it is being installed.
const INSTALLING: &str = "installing…";

/// What the page lists.
enum Listing {
    /// The list being read.
    Loading(StremioBrowse),
    /// The list could not be read.
    Failed,
    /// The add-ons that can be installed.
    Addons(Vec<CommunityAddon>),
}

/// What an action on the page asks of the Add-ons section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BrowseOutcome {
    /// Nothing more: the focus may have moved.
    Stay,
    /// Back: return to the Add-ons page.
    Close,
    /// OK on the add-on at this index.
    Install(usize),
}

/// The open page: the list, the focused row, the first row on screen and the add-on being
/// installed.
pub struct BrowsePage {
    address: String,
    listing: Listing,
    row: usize,
    top: usize,
    installing: Option<String>,
}

impl BrowsePage {
    /// Opens the page and starts reading the list at `address` ([`egsob_core::COMMUNITY_ADDONS`];
    /// a test's own server).
    pub fn open(address: &str) -> Self {
        Self {
            address: address.to_owned(),
            listing: Listing::Loading(StremioBrowse::start(address)),
            row: 0,
            top: 0,
            installing: None,
        }
    }

    /// Takes the list once it was read; true when the page must show again.
    pub fn poll(&mut self, store: &Store) -> bool {
        let Listing::Loading(browse) = &self.listing else {
            return false;
        };
        let Some(browsed) = browse.poll(store) else {
            return false;
        };
        self.listing = match browsed {
            Browsed::Addons(addons) => Listing::Addons(addons),
            Browsed::Failed => Listing::Failed,
        };
        true
    }

    /// The add-on at `index`, once the list was read.
    pub fn addon(&self, index: usize) -> Option<&CommunityAddon> {
        match &self.listing {
            Listing::Addons(addons) => addons.get(index),
            _ => None,
        }
    }

    /// Add-on `index` is being installed: its row reads `installing…`.
    pub fn set_installing(&mut self, index: usize) {
        self.installing = self.addon(index).map(|addon| addon.url.clone());
    }

    /// The add-on being installed is done: when it is now on the box (a URL of `on_box`) its
    /// row leaves the page, else it stays, to try again.
    pub fn installed(&mut self, on_box: &[&str]) {
        let Some(url) = self.installing.take() else {
            return;
        };
        if let Listing::Addons(addons) = &mut self.listing
            && on_box.contains(&url.as_str())
        {
            addons.retain(|addon| addon.url != url);
            self.focus(self.row);
        }
    }

    /// How many rows the page has: one while there is no add-on to show.
    fn rows(&self) -> usize {
        match &self.listing {
            Listing::Addons(addons) => addons.len().max(1),
            _ => 1,
        }
    }

    /// Does `action`: Up and Down move, Back closes, OK on the failure's row reads the list
    /// again, OK on an add-on is the section's.
    pub fn act(&mut self, action: Action) -> BrowseOutcome {
        match action {
            Action::Up => self.focus(self.row.saturating_sub(1)),
            Action::Down => self.focus(self.row + 1),
            Action::Back => return BrowseOutcome::Close,
            Action::Ok if matches!(self.listing, Listing::Failed) => {
                *self = Self::open(&self.address);
            }
            Action::Ok if self.addon(self.row).is_some() => {
                return BrowseOutcome::Install(self.row);
            }
            _ => {}
        }
        BrowseOutcome::Stay
    }

    /// The mouse is over the row at `place` on screen (D-251).
    pub fn hover(&mut self, place: usize) {
        if self.top + place < self.rows() {
            self.row = self.top + place;
        }
    }

    /// Focuses row `row`, within the page, with it on screen.
    fn focus(&mut self, row: usize) {
        self.row = row.min(self.rows() - 1);
        self.top = self
            .top
            .min(self.row)
            .max((self.row + 1).saturating_sub(ROWS));
    }

    /// The rows on screen, the focused one ringed; each add-on reads `Install`, or
    /// `installing…` while it is being installed.
    pub fn view(&self) -> AddonsView {
        let state = |addon: &CommunityAddon| {
            let installing = self.installing.as_deref() == Some(addon.url.as_str());
            if installing { INSTALLING } else { INSTALL }
        };
        let rows: Vec<AddonItem> = match &self.listing {
            Listing::Addons(addons) if !addons.is_empty() => (addons.iter().enumerate())
                .skip(self.top)
                .take(ROWS)
                .map(|(_, addon)| addon_item(addon, state(addon)))
                .collect(),
            Listing::Addons(_) => vec![message_item(COMMUNITY, NONE_LEFT)],
            Listing::Loading(_) => vec![message_item(COMMUNITY, LOADING)],
            Listing::Failed => vec![message_item(FAILED.0, FAILED.1)],
        };
        AddonsView {
            visible: true,
            rows: ModelRc::new(VecModel::from(rows)),
            focus: i32::try_from(self.row - self.top).unwrap_or_default(),
            on_trash: false,
        }
    }
}

/// The row of `addon`: its tile, its name, its types, its description and `state`.
fn addon_item(addon: &CommunityAddon, state: &str) -> AddonItem {
    AddonItem {
        community: true,
        name: addon.name.as_str().into(),
        initials: initials(&addon.name).into(),
        hue: hue(&addon.name),
        facts: addon.types.join(" · ").into(),
        description: addon.description.as_str().into(),
        state: state.into(),
        ..AddonItem::default()
    }
}

/// A row with `text` and its field only.
fn message_item(text: &str, field: &str) -> AddonItem {
    AddonItem {
        add: true,
        name: text.into(),
        state: field.into(),
        ..AddonItem::default()
    }
}

#[cfg(test)]
mod tests;
