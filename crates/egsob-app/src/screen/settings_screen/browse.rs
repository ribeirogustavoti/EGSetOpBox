// SPDX-License-Identifier: GPL-3.0-only
//! The `Browse add-ons` page (Chat Master D-480, D-486): Stremio's community add-ons not on
//! the box, read each time the page opens, drawn as the Add-ons page's rows; a row says
//! when the list is being read or could not be, and OK there reads it again.

use egsob_core::{Action, Browsed, CommunityAddon, Store, StremioBrowse};
use slint::{ModelRc, VecModel};

use crate::screen::frame::count;
use crate::ui::{AddonItem, AddonsView};

/// The message rows' name.
const COMMUNITY: &str = "Community add-ons";

/// Its field while the list is being read.
const LOADING: &str = "Loading add-ons…";

/// The row when the list could not be read, and its field: OK reads it again.
const FAILED: (&str, &str) = ("Cannot read the add-on list", "Press OK to try again");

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
    /// Nothing more.
    Stay,
    /// Back: return to the Add-ons page.
    Close,
}

/// The open page: the list's address and what it lists.
pub struct BrowsePage {
    address: String,
    listing: Listing,
}

impl BrowsePage {
    /// Opens the page and starts reading the list at `address` ([`egsob_core::COMMUNITY_ADDONS`];
    /// a test's own server).
    pub fn open(address: &str) -> Self {
        Self {
            address: address.to_owned(),
            listing: Listing::Loading(StremioBrowse::start(address)),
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

    /// Does `action`: Back closes, OK on the failure's row reads the list again.
    pub fn act(&mut self, action: Action) -> BrowseOutcome {
        match action {
            Action::Back => return BrowseOutcome::Close,
            Action::Ok if matches!(self.listing, Listing::Failed) => {
                *self = Self::open(&self.address);
            }
            _ => {}
        }
        BrowseOutcome::Stay
    }

    /// The page's one row: the list being read, why it could not be, or how many add-ons
    /// it has.
    pub fn view(&self) -> AddonsView {
        let row = match &self.listing {
            Listing::Loading(_) => message_item(COMMUNITY, LOADING),
            Listing::Failed => message_item(FAILED.0, FAILED.1),
            Listing::Addons(addons) => message_item(COMMUNITY, &count(addons.len(), "add-on", "")),
        };
        AddonsView {
            visible: true,
            rows: ModelRc::new(VecModel::from(vec![row])),
            focus: 0,
            on_trash: false,
        }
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
