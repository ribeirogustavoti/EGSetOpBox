// SPDX-License-Identifier: GPL-3.0-only
//! The add-ons the image ships, loaded at start, each from its downloaded update when that is
//! newer (D-369), their names for Settings, the channels of the enabled ones as list items and
//! the channels with a guide id (Chat Master D-284, D-286 … D-289, D-311).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use egsob_addons::{ChannelSource, Loaded, Manifest, ScriptCall, is_newer, load_dir};
use egsob_data::AddonEntry;

use crate::addon_update::UPDATED_STAMP;
use crate::catalog_script::ScriptCatalogs;
use crate::guide::GuideChannel;
use crate::live::AddonScript;
use crate::log;
use crate::store::Store;
use crate::test_media::{TestItem, TestSource};
use crate::widevine::WidevineStream;

/// Where the image installs the add-ons, one folder each.
pub const ADDONS_DIR: &str = "/usr/share/egsob/addons";

/// Where the daily update puts the add-ons it downloads, one folder each (D-369).
pub const UPDATES_DIR: &str = "/var/lib/egsob/addons";

/// The add-ons loaded at start, in the order of the image's folders.
#[derive(Debug, Clone, Default)]
pub struct LoadedAddons {
    addons: Vec<LoadedAddon>,
}

/// One loaded add-on and the folder it was read from.
#[derive(Debug, Clone)]
struct LoadedAddon {
    manifest: Manifest,
    folder: PathBuf,
    updated: bool,
}

impl LoadedAddons {
    /// Loads the add-ons in `dir`, as [`LoadedAddons::load_updated`] does without updates.
    #[must_use]
    pub fn load(dir: &Path, store: Option<&Store>) -> Self {
        Self::load_updated(dir, None, store)
    }

    /// Loads the add-ons in `dir`; an add-on whose copy in `updates` is newer is read from
    /// there (D-369), and other folders of `updates` are ignored. Writes `add-on <id>
    /// <version> loaded` (with ` (updated)` for an update) for each good add-on, `error:
    /// add-on <folder>: <reason>` for each bad one of `dir`, then `add-ons ready (<count>)`.
    /// With `store`, its add-ons table follows the loaded add-ons.
    #[must_use]
    pub fn load_updated(dir: &Path, updates: Option<&Path>, store: Option<&Store>) -> Self {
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
        let newer = updates.map_or_else(Vec::new, read_updates);
        let addons: Vec<LoadedAddon> = (loaded.addons.into_iter())
            .map(|manifest| pick(dir, manifest, updates, &newer))
            .collect();
        for addon in &addons {
            let info = &addon.manifest.addon;
            let from = if addon.updated { " (updated)" } else { "" };
            log::info(&format!("add-on {} {} loaded{from}", info.id, info.version));
        }
        log::info(&format!("add-ons ready ({})", addons.len()));
        if let Some(store) = store {
            sync(store, &addons);
        }
        Self { addons }
    }

    /// The id and the name of each loaded add-on, in order (D-289).
    pub fn names(&self) -> impl Iterator<Item = (&str, &str)> {
        (self.addons.iter()).map(|addon| {
            let info = &addon.manifest.addon;
            (info.id.as_str(), info.name.as_str())
        })
    }

    /// The add-ons with catalogs (API 3, Chat Master D-470) that are on.
    #[must_use]
    pub fn script_catalogs(&self, store: Option<&Store>) -> ScriptCatalogs {
        let mut catalogs = ScriptCatalogs::default();
        for addon in &self.addons {
            let (manifest, Some(script)) = (&addon.manifest, &addon.manifest.script) else {
                continue;
            };
            if manifest.catalogs.is_empty() || !enabled(store, &manifest.addon.id) {
                continue;
            }
            let call = ScriptCall {
                id: manifest.addon.id.clone(),
                folder: addon.folder.clone(),
                entry: script.entry.clone(),
                net_allow: script.net_allow.clone(),
                function: String::new(),
            };
            let (catalogs_of, account) = (manifest.catalogs.clone(), script.account.clone());
            catalogs.push(&manifest.addon.name, call, catalogs_of, account);
        }
        catalogs
    }

    /// How many loaded add-ons are enabled in `store`; every one without it (the Sources
    /// box, M11).
    #[must_use]
    pub fn enabled_count(&self, store: Option<&Store>) -> usize {
        (self.addons.iter())
            .filter(|addon| enabled(store, &addon.manifest.addon.id))
            .count()
    }

    /// What the Settings page of the loaded add-on at `index` shows (D-372).
    #[must_use]
    pub fn facts(&self, index: usize) -> Option<AddonFacts> {
        let addon = self.addons.get(index)?;
        let info = &addon.manifest.addon;
        let script = addon.manifest.script.as_ref();
        Some(AddonFacts {
            id: info.id.clone(),
            name: info.name.clone(),
            version: info.version.clone(),
            updated: addon.updated,
            account: script.and_then(|script| script.account.clone()),
            account_label: (script.and_then(|script| script.account_label.clone()))
                .unwrap_or_else(|| USER_NAME.to_owned()),
        })
    }

    /// What the row of the loaded add-on at `index` shows on the Add-ons page (D-401).
    #[must_use]
    pub fn summary(&self, index: usize) -> Option<AddonSummary> {
        let manifest = &self.addons.get(index)?.manifest;
        Some(AddonSummary {
            description: manifest.addon.description.clone().unwrap_or_default(),
            version: manifest.addon.version.clone(),
            channels: manifest.channels.len(),
        })
    }

    /// The channels of every loaded add-on, enabled or not, whose manifest gives an `epg_id`
    /// (D-310), for the guide updates.
    #[must_use]
    pub fn guide_channels(&self) -> Vec<GuideChannel> {
        let mut channels = Vec::new();
        for manifest in self.addons.iter().map(|addon| &addon.manifest) {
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
            .filter(|addon| enabled(store, &addon.manifest.addon.id))
            .flat_map(|addon| items(&addon.folder, &addon.manifest))
            .collect()
    }
}

/// The name of an account's user name row when the manifest gives none (D-372).
const USER_NAME: &str = "User name";

/// What an add-on's page in Settings shows (D-372).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddonFacts {
    /// Its id, e.g. `rtbf.auvio`.
    pub id: String,
    /// Its name, e.g. `RTBF Auvio`.
    pub name: String,
    /// The version in use.
    pub version: String,
    /// Whether that is a downloaded update rather than the image's copy.
    pub updated: bool,
    /// The account whose user name and password it reads, e.g. `auvio`.
    pub account: Option<String>,
    /// The name of the account's user name row, e.g. `E-mail`.
    pub account_label: String,
}

/// What an add-on's row on the Add-ons page shows besides its name (D-401).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddonSummary {
    /// What it gives, for people; empty when its manifest does not say.
    pub description: String,
    /// The version in use.
    pub version: String,
    /// How many channels it gives.
    pub channels: usize,
}

/// Tells when the daily update has put an add-on update in place (D-371): the stamp in the
/// updates folder changed.
#[derive(Debug, Clone)]
pub struct AddonUpdates {
    stamp: PathBuf,
    seen: Option<SystemTime>,
}

impl AddonUpdates {
    /// Watches the stamp in `updates`; an update put in place before now does not count.
    #[must_use]
    pub fn watch(updates: &Path) -> Self {
        let stamp = updates.join(UPDATED_STAMP);
        let seen = modified(&stamp);
        Self { stamp, seen }
    }

    /// Whether an update was put in place since the last call, or since [`Self::watch`].
    pub fn changed(&mut self) -> bool {
        let now = modified(&self.stamp);
        let changed = now != self.seen;
        self.seen = now;
        changed
    }
}

/// When the file at `path` last changed, if it exists.
fn modified(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|meta| meta.modified()).ok()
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

/// The good add-ons of `updates`; a missing or unreadable folder has none.
fn read_updates(updates: &Path) -> Vec<Manifest> {
    match load_dir(updates) {
        Ok(Loaded { addons, failures }) => {
            for (folder, error) in failures {
                log::warn(&format!("add-on update {folder}: {error}"));
            }
            addons
        }
        Err(error) => {
            log::warn(&format!("add-on updates: {error}"));
            Vec::new()
        }
    }
}

/// The image's add-on `manifest`, or its copy in `updates` when that one is newer.
fn pick(
    dir: &Path,
    manifest: Manifest,
    updates: Option<&Path>,
    downloaded: &[Manifest],
) -> LoadedAddon {
    let id = &manifest.addon.id;
    let newer = (downloaded.iter()).find(|update| {
        update.addon.id == *id && is_newer(&update.addon.version, &manifest.addon.version)
    });
    match (newer, updates) {
        (Some(update), Some(updates)) => LoadedAddon {
            folder: updates.join(id),
            manifest: update.clone(),
            updated: true,
        },
        _ => LoadedAddon {
            folder: dir.join(id),
            manifest,
            updated: false,
        },
    }
}

/// Records the loaded add-ons in the store's add-ons table.
fn sync(store: &Store, addons: &[LoadedAddon]) {
    let shipped: Vec<AddonEntry<'_>> = addons
        .iter()
        .map(|addon| &addon.manifest)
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

/// The channels of the add-on read from `folder`.
fn items(folder: &Path, manifest: &Manifest) -> Vec<AddonChannel> {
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
                    folder: folder.to_owned(),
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
