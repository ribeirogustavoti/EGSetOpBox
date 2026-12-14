// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-ons typed in Settings (Chat Master D-332, D-336): adding one by its
//! manifest URL on a background thread, turning it on or off, removing it, and the add-on
//! the VM image adds at start (D-337).

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;

use egsob_catalog::Stremio;

use crate::log;
use crate::store::Store;

/// The environment variable with the manifest URL of an add-on to add at start when it is
/// not stored yet; only the VM image sets it, for the smoke test (D-337).
pub const STREMIO_ADDON_ENV: &str = "EGSOB_STREMIO_ADDON";

/// A stored Stremio add-on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioAddon {
    /// The row's id.
    pub id: i64,
    /// The manifest's URL.
    pub url: String,
    /// The add-on's name.
    pub name: String,
    /// Whether it is on.
    pub enabled: bool,
}

/// An add-on being added: its manifest is read on its own thread.
pub struct StremioAdd {
    url: String,
    receiver: Receiver<Result<String, String>>,
}

impl StremioAdd {
    /// Starts reading the manifest at `url` (`https://…/manifest.json`, 10 s, at most
    /// 1 MiB).
    #[must_use]
    pub fn start(url: &str) -> Self {
        let (sender, receiver) = mpsc::channel();
        let url = url.trim().to_owned();
        let addon = Stremio::new(&url);
        thread::spawn(move || {
            let name = match addon {
                Some(addon) => addon
                    .manifest()
                    .map(|manifest| manifest.name)
                    .map_err(|error| error.to_string()),
                None => Err("not a manifest URL (https://…/manifest.json)".to_owned()),
            };
            // The receiver is gone when the add was abandoned; the result is not needed.
            sender.send(name).ok();
        });
        Self { url, receiver }
    }

    /// Once the manifest was read, stores the add-on in `store` and writes `stremio add-on
    /// "<name>" added`, or `warning: stremio add-on: <reason>`; `Some(true)` when it was
    /// stored, `None` while the manifest is being read.
    #[must_use]
    pub fn poll(&self, store: &Store) -> Option<bool> {
        let name = match self.receiver.try_recv() {
            Ok(name) => name,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Err("the add stopped without a result".to_owned()),
        };
        let stored = name.and_then(|name| {
            (store.add_stremio(&self.url, &name))
                .map(|()| name)
                .map_err(|error| error.to_string())
        });
        Some(match stored {
            Ok(name) => {
                log::info(&format!("stremio add-on \"{name}\" added"));
                true
            }
            Err(reason) => {
                log::warn(&format!("stremio add-on: {reason}"));
                false
            }
        })
    }
}

/// The add-on of [`STREMIO_ADDON_ENV`] to add at start, when it is set and not stored in
/// `store` yet; writes `stremio add-ons ready (<count>)` with the add-ons stored.
#[must_use]
pub fn stremio_at_start(store: &Store) -> Option<StremioAdd> {
    let stored = store.stremio_addons().unwrap_or_else(|error| {
        log::warn(&format!("stremio add-ons: {error}"));
        Vec::new()
    });
    log::info(&format!("stremio add-ons ready ({})", stored.len()));
    let url = std::env::var(STREMIO_ADDON_ENV).ok()?;
    let known = stored.iter().any(|addon| addon.url == url.trim());
    (!known).then(|| StremioAdd::start(&url))
}

/// Turns `addon` on or off and writes `stremio add-on "<name>" on|off`; true when it
/// changed.
pub fn set_stremio_enabled(store: &Store, addon: &StremioAddon, enabled: bool) -> bool {
    let state = if enabled { "on" } else { "off" };
    report(
        &addon.name,
        state,
        store.set_stremio_enabled(addon.id, enabled),
    )
}

/// Removes `addon` and writes `stremio add-on "<name>" removed`; true when it was removed.
pub fn remove_stremio(store: &Store, addon: &StremioAddon) -> bool {
    report(&addon.name, "removed", store.remove_stremio(addon.id))
}

/// Writes `stremio add-on "<name>" <done>`, or the warning; true on success.
fn report(name: &str, done: &str, result: Result<(), crate::CoreError>) -> bool {
    match result {
        Ok(()) => {
            log::info(&format!("stremio add-on \"{name}\" {done}"));
            true
        }
        Err(error) => {
            log::warn(&format!("stremio add-on: {error}"));
            false
        }
    }
}
