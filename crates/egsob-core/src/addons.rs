// SPDX-License-Identifier: GPL-3.0-only
//! The add-ons the image ships, loaded at start, their names for Settings, the channels
//! of the enabled ones as list items and the channels with a guide id (Chat Master D-284,
//! D-286 … D-289, D-311).

use std::path::{Path, PathBuf};

use egsob_addons::{ChannelSource, Manifest, ScriptCall, load_dir};
use egsob_data::AddonEntry;

use crate::guide::GuideChannel;
use crate::live::AddonScript;
use crate::log;
use crate::store::Store;
use crate::test_media::{TestItem, TestSource};
use crate::widevine::WidevineStream;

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

    /// The channels of every loaded add-on, enabled or not, whose manifest gives an `epg_id`
    /// (D-310), for the guide updates.
    #[must_use]
    pub fn guide_channels(&self) -> Vec<GuideChannel> {
        let mut channels = Vec::new();
        for manifest in &self.addons {
            for channel in &manifest.channels {
                if let Some(epg_id) = &channel.epg_id {
                    channels.push(GuideChannel {
                        addon: manifest.addon.id.clone(),
                        name: channel.name.clone(),
                        epg_id: epg_id.clone(),
                    });
                }
            }
        }
        channels
    }

    /// The channels of the enabled add-ons, in order, as list items (D-288). With `store`,
    /// its add-ons table gives which are enabled; without it every add-on is enabled. A
    /// `resolve` channel runs its add-on's script when it plays.
    #[must_use]
    pub fn channels(&self, store: Option<&Store>) -> Vec<TestItem> {
        (self.addon_channels(store).into_iter())
            .map(|channel| channel.item)
            .collect()
    }

    /// The channels of the enabled add-ons, in order, with their add-on, manifest number and
    /// group (D-305).
    pub(crate) fn addon_channels(&self, store: Option<&Store>) -> Vec<AddonChannel> {
        (self.addons.iter())
            .filter(|manifest| enabled(store, &manifest.addon.id))
            .flat_map(|manifest| items(&self.dir, manifest))
            .collect()
    }
}

/// One channel of an add-on, before it gets its number on the list.
pub(crate) struct AddonChannel {
    /// The add-on's id.
    pub(crate) addon: String,
    /// The number the manifest asks for.
    pub(crate) number: Option<u32>,
    /// The manifest's group, or else the add-on's name.
    pub(crate) group: String,
    /// Its name and source.
    pub(crate) item: TestItem,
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

/// The channels of the add-on in `dir`'s folder of its id.
fn items(dir: &Path, manifest: &Manifest) -> Vec<AddonChannel> {
    let mut items = Vec::new();
    for channel in &manifest.channels {
        let source = match (&channel.source, &manifest.script) {
            (ChannelSource::Url(url), _) => match &channel.licence {
                Some(licence) => TestSource::Widevine(WidevineStream {
                    manifest: url.clone(),
                    licence: licence.clone(),
                }),
                None => TestSource::Url(url.clone()),
            },
            (ChannelSource::YouTube(handle), _) => TestSource::YouTube(handle.clone()),
            (ChannelSource::Resolve(function), Some(script)) => TestSource::Script(AddonScript {
                call: ScriptCall {
                    id: manifest.addon.id.clone(),
                    folder: dir.join(&manifest.addon.id),
                    entry: script.entry.clone(),
                    net_allow: script.net_allow.clone(),
                    function: function.clone(),
                },
                account: script.account.clone(),
                widevine: script.widevine,
            }),
            // The manifest check makes a `resolve` channel come with a script.
            (ChannelSource::Resolve(_), None) => continue,
        };
        items.push(AddonChannel {
            addon: manifest.addon.id.clone(),
            number: channel.number,
            group: (channel.group.clone()).unwrap_or_else(|| manifest.addon.name.clone()),
            item: TestItem {
                title: channel.name.clone(),
                source,
            },
        });
    }
    items
}
