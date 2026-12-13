// SPDX-License-Identifier: GPL-3.0-only
//! The add-ons the image ships, loaded at start, their names for Settings and the channels
//! of the enabled ones as list items (Chat Master D-284, D-286 … D-289).

use std::path::{Path, PathBuf};

use egsob_addons::{ChannelSource, Manifest, ScriptCall, load_dir};
use egsob_data::AddonEntry;

use crate::live::AddonScript;
use crate::log;
use crate::store::Store;
use crate::test_media::{TestItem, TestSource};

/// Where the image installs the add-ons, one folder each.
pub const ADDONS_DIR: &str = "/usr/share/egsob/addons";

/// The add-ons loaded from one folder, in folder order.
#[derive(Debug, Clone, Default)]
pub struct LoadedAddons {
    dir: PathBuf,
    addons: Vec<Manifest>,
}

impl LoadedAddons {
    /// Loads the add-ons in `dir`. Writes `add-on <id> <version> loaded` for each good
    /// add-on, `error: add-on <folder>: <reason>` for each bad one, then `add-ons ready
    /// (<count>)`. With `store`, its add-ons table follows the loaded add-ons.
    #[must_use]
    pub fn load(dir: &Path, store: Option<&Store>) -> Self {
        let loaded = match load_dir(dir) {
            Ok(loaded) => loaded,
            Err(error) => {
                log::error(&format!("add-ons: {error}"));
                return Self::default();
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
        Self {
            dir: dir.to_owned(),
            addons: loaded.addons,
        }
    }

    /// The id and the name of each loaded add-on, in order (D-289).
    pub fn names(&self) -> impl Iterator<Item = (&str, &str)> {
        (self.addons.iter())
            .map(|manifest| (manifest.addon.id.as_str(), manifest.addon.name.as_str()))
    }

    /// The channels of the enabled add-ons, in order, as list items (D-288). With `store`,
    /// its add-ons table gives which are enabled; without it every add-on is enabled. A
    /// `resolve` channel runs its add-on's script when it plays.
    #[must_use]
    pub fn channels(&self, store: Option<&Store>) -> Vec<TestItem> {
        (self.addons.iter())
            .filter(|manifest| enabled(store, &manifest.addon.id))
            .flat_map(|manifest| items(&self.dir, manifest))
            .collect()
    }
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

/// The channels of the add-on in `dir`'s folder of its id, as list items.
fn items(dir: &Path, manifest: &Manifest) -> Vec<TestItem> {
    let mut items = Vec::new();
    for channel in &manifest.channels {
        let source = match (&channel.source, &manifest.script) {
            (ChannelSource::Url(url), _) => TestSource::Url(url.clone()),
            (ChannelSource::YouTube(handle), _) => TestSource::YouTube(handle.clone()),
            (ChannelSource::Resolve(function), Some(script)) => TestSource::Script(AddonScript {
                call: ScriptCall {
                    id: manifest.addon.id.clone(),
                    folder: dir.join(&manifest.addon.id),
                    entry: script.entry.clone(),
                    net_allow: script.net_allow.clone(),
                    function: function.clone(),
                },
            }),
            // The manifest check makes a `resolve` channel come with a script.
            (ChannelSource::Resolve(_), None) => continue,
        };
        items.push(TestItem {
            title: channel.name.clone(),
            source,
        });
    }
    items
}
