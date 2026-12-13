// SPDX-License-Identifier: GPL-3.0-only
//! The add-ons the image ships, loaded at start, and their channels as list items (Chat
//! Master D-284, D-286, D-288).

use std::path::Path;

use egsob_addons::{ChannelSource, Manifest, load_dir};
use egsob_data::AddonEntry;

use crate::log;
use crate::store::Store;
use crate::test_media::{TestItem, TestSource};

/// Where the image installs the add-ons, one folder each.
pub const ADDONS_DIR: &str = "/usr/share/egsob/addons";

/// Loads the add-ons in `dir` and returns the channels of the enabled ones, in order, as
/// list items. Writes `add-on <id> <version> loaded` for each good add-on, `error: add-on
/// <folder>: <reason>` for each bad one, then `add-ons ready (<count>)`. With `store`, its
/// add-ons table follows the loaded add-ons and gives which are enabled; without it every
/// add-on is enabled. Channels with `resolve` are skipped with a warning until add-on
/// scripts run (M4 wave 2).
#[must_use]
pub fn addon_channels(dir: &Path, store: Option<&Store>) -> Vec<TestItem> {
    let loaded = match load_dir(dir) {
        Ok(loaded) => loaded,
        Err(error) => {
            log::error(&format!("add-ons: {error}"));
            return Vec::new();
        }
    };
    for (folder, error) in &loaded.failures {
        log::error(&format!("add-on {folder}: {error}"));
    }
    for manifest in &loaded.addons {
        let addon = &manifest.addon;
        log::info(&format!("add-on {} {} loaded", addon.id, addon.version));
    }
    log::info(&format!("add-ons ready ({})", loaded.addons.len()));
    if let Some(store) = store {
        sync(store, &loaded.addons);
    }
    loaded
        .addons
        .iter()
        .filter(|manifest| enabled(store, &manifest.addon.id))
        .flat_map(items)
        .collect()
}

/// Records the loaded add-ons in the store's add-ons table.
fn sync(store: &Store, addons: &[Manifest]) {
    let shipped: Vec<AddonEntry<'_>> = addons
        .iter()
        .map(|manifest| AddonEntry {
            id: &manifest.addon.id,
            name: &manifest.addon.name,
            version: &manifest.addon.version,
        })
        .collect();
    if let Err(error) = store.sync_addons(&shipped) {
        log::error(&format!("add-ons: {error}"));
    }
}

/// Whether the add-on `id` is enabled: always without a store, or when the store cannot
/// tell.
fn enabled(store: Option<&Store>, id: &str) -> bool {
    store.is_none_or(|store| !matches!(store.addon_enabled(id), Ok(Some(false))))
}

/// The add-on's channels as list items.
fn items(manifest: &Manifest) -> Vec<TestItem> {
    let mut items = Vec::new();
    for channel in &manifest.channels {
        let source = match &channel.source {
            ChannelSource::Url(url) => TestSource::Url(url.clone()),
            ChannelSource::YouTube(handle) => TestSource::YouTube(handle.clone()),
            ChannelSource::Resolve(_) => {
                log::warn(&format!(
                    "add-on {}: channel \"{}\" skipped; scripts are not supported yet",
                    manifest.addon.id, channel.name
                ));
                continue;
            }
        };
        items.push(TestItem {
            title: channel.name.clone(),
            source,
        });
    }
    items
}
