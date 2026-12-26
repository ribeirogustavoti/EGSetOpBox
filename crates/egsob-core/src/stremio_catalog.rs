// SPDX-License-Identifier: GPL-3.0-only
//! Stremio's community add-ons (Chat Master D-480, D-487): the list read on its own thread,
//! without the add-ons already on the box; one is installed as a box add-on with
//! [`crate::StremioAdd`].

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use egsob_catalog::{CommunityList, community_addons};

use crate::log;
use crate::store::Store;

#[cfg(test)]
mod tests;

/// The community list's fixed address (D-480).
pub const COMMUNITY_ADDONS: &str = egsob_catalog::COMMUNITY_ADDONS;

/// An add-on of the community list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommunityAddon {
    /// Its manifest's URL.
    pub url: String,
    /// Its name.
    pub name: String,
    /// Its description; empty when it has none.
    pub description: String,
    /// The types it knows: `movie`, `series`…
    pub types: Vec<String>,
}

/// What reading the list gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Browsed {
    /// The add-ons that can be installed, in the list's order.
    Addons(Vec<CommunityAddon>),
    /// The list could not be read; the journal says why.
    Failed,
}

/// The community list being read on its own thread.
pub struct StremioBrowse {
    receiver: Receiver<Result<CommunityList, String>>,
}

impl StremioBrowse {
    /// Starts reading the list at `address` ([`COMMUNITY_ADDONS`]).
    #[must_use]
    pub fn start(address: &str) -> Self {
        let (sender, receiver) = mpsc::channel();
        let address = address.to_owned();
        thread::spawn(move || {
            let list = community_addons(&address).map_err(|error| error.to_string());
            // The receiver is gone when the page was left.
            sender.send(list).ok();
        });
        Self { receiver }
    }

    /// Once the list came, its add-ons not shown on the box in `store` (a hidden one is
    /// listed, D-483), with `stremio add-on catalog: <n> add-ons, <m> need configuration`;
    /// or [`Browsed::Failed`] with `warning: stremio add-on catalog: <reason>`. `None` while
    /// it is being read.
    #[must_use]
    pub fn poll(&self, store: &Store) -> Option<Browsed> {
        let list = match self.receiver.try_recv() {
            Ok(list) => list,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("the read stopped".to_owned()),
        };
        Some(match list {
            Ok(list) => Browsed::Addons(not_on_box(store, list)),
            Err(reason) => {
                log::warn(&format!("stremio add-on catalog: {reason}"));
                Browsed::Failed
            }
        })
    }
}

/// The add-ons of `list` whose URL no add-on shown in `store` has, and the journal's line.
fn not_on_box(store: &Store, list: CommunityList) -> Vec<CommunityAddon> {
    let stored = store.stremio_addons().unwrap_or_else(|error| {
        log::warn(&format!("stremio add-ons: {error}"));
        Vec::new()
    });
    let on_box: Vec<String> = stored.into_iter().map(|addon| addon.url).collect();
    let addons: Vec<CommunityAddon> = (list.addons.into_iter())
        .filter(|addon| !on_box.contains(&addon.url))
        .map(|addon| CommunityAddon {
            url: addon.url,
            name: addon.name,
            description: addon.description,
            types: addon.types,
        })
        .collect();
    log::info(&format!(
        "stremio add-on catalog: {} add-ons, {} need configuration",
        addons.len(),
        list.configurable
    ));
    addons
}
