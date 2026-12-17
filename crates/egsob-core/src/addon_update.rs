// SPDX-License-Identifier: GPL-3.0-only
//! The daily update of the shipped add-ons (Chat Master D-369, D-370): each one that the
//! release `addons` has in a newer version than the copy in use is downloaded, checked and put
//! in place; the copy before is kept, and egsob is told to load the add-ons again (D-371).

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use egsob_addons::{AddonCopy, Manifest, Verdict, check_copy, is_newer, load_dir};
use egsob_resolver::{AddonRelease, fetch_addon, fetch_addon_index};

use crate::account::device;
use crate::addons::{ADDONS_DIR, UPDATES_DIR};
use crate::error::CoreError;
use crate::store::Store;
use crate::tools::STATE_DIR;

/// Limit for the index.
const ASK_TIME: Duration = Duration::from_secs(20);

/// Limit for one add-on's package.
const DOWNLOAD_TIME: Duration = Duration::from_mins(1);

/// Where the release `addons` keeps its files.
const ADDONS_RELEASE: &str =
    "https://github.com/ribeirogustavoti/EGSetOpBox/releases/download/addons/";

/// The file that tells egsob that an update was put in place (D-371).
pub(crate) const UPDATED_STAMP: &str = "updated";

/// The folders of the add-ons.
#[derive(Debug, Clone)]
pub(crate) struct AddonDirs {
    /// The image's add-ons.
    pub(crate) image: PathBuf,
    /// The updates in use, and the stamp.
    pub(crate) updates: PathBuf,
    /// A download while it is checked.
    pub(crate) staging: PathBuf,
    /// The copies that updates replaced.
    pub(crate) previous: PathBuf,
}

impl AddonDirs {
    pub(crate) fn on_box() -> Self {
        let state = Path::new(STATE_DIR);
        Self {
            image: PathBuf::from(ADDONS_DIR),
            updates: PathBuf::from(UPDATES_DIR),
            staging: state.join("addons-new"),
            previous: state.join("addons-previous"),
        }
    }
}

/// The daily update on the box: reads the release's index and updates the add-ons.
pub(crate) fn update_on_box() -> Result<String, CoreError> {
    let index = fetch_addon_index(ADDONS_RELEASE, ASK_TIME).map_err(CoreError::service)?;
    let device = (Store::open_in(Path::new(STATE_DIR)))
        .and_then(|store| device(&store))
        .unwrap_or_default();
    let fetch = |release: &AddonRelease, dest: &Path| {
        fetch_addon(ADDONS_RELEASE, release, dest, DOWNLOAD_TIME).map_err(|error| error.to_string())
    };
    update_addons(&AddonDirs::on_box(), &index, &fetch, &device)
        .map_err(|reason| CoreError::message(&reason))
}

/// Updates each add-on of the image that `index` has in a newer version, getting its package
/// with `fetch(release, folder)`; tests run with the box's id `device`. Returns what was
/// installed (or `up to date`), or why an update was not.
pub(crate) fn update_addons(
    dirs: &AddonDirs,
    index: &[AddonRelease],
    fetch: &dyn Fn(&AddonRelease, &Path) -> Result<(), String>,
    device: &str,
) -> Result<String, String> {
    let image = load_dir(&dirs.image).map_err(|error| error.to_string())?;
    let updated = load_dir(&dirs.updates).map_or_else(|_| Vec::new(), |loaded| loaded.addons);
    let (mut done, mut failed) = (Vec::new(), Vec::new());
    for manifest in &image.addons {
        let Some(release) = index.iter().find(|release| release.id == manifest.addon.id) else {
            continue;
        };
        match update_one(dirs, manifest, &updated, release, fetch, device) {
            Ok(Some(text)) => done.push(text),
            Ok(None) => {}
            Err(reason) => failed.push(format!("{} {}: {reason}", release.id, release.version)),
        }
    }
    if !failed.is_empty() {
        failed.extend(done);
        return Err(failed.join("; "));
    }
    Ok(if done.is_empty() {
        "up to date".to_owned()
    } else {
        done.join("; ")
    })
}

/// Updates the add-on of `image` to `release` when that is newer than the copy in use.
fn update_one(
    dirs: &AddonDirs,
    image: &Manifest,
    updated: &[Manifest],
    release: &AddonRelease,
    fetch: &dyn Fn(&AddonRelease, &Path) -> Result<(), String>,
    device: &str,
) -> Result<Option<String>, String> {
    let id = &image.addon.id;
    let (current, current_folder) = in_use(dirs, image, updated);
    if !is_newer(&release.version, &current.addon.version) {
        return Ok(None);
    }
    let new_folder = dirs.staging.join(id);
    fs::create_dir_all(&dirs.staging).map_err(|error| error.to_string())?;
    fs::remove_dir_all(&new_folder).ok();
    fetch(release, &new_folder)?;
    let current = AddonCopy {
        manifest: current,
        folder: &current_folder,
    };
    let verdict = check_new(dirs, image, &current, &new_folder, device);
    if verdict == Verdict::Pass {
        put_in_place(dirs, id)?;
        return Ok(Some(format!("{id} {} installed", release.version)));
    }
    fs::remove_dir_all(&new_folder).ok();
    Err(match verdict {
        Verdict::Wait(reason) => format!("not installed yet, tried again tomorrow: {reason}"),
        Verdict::Refuse(reason) => format!("not installed: {reason}"),
        Verdict::Pass => String::new(),
    })
}

/// The copy of the add-on of `image` in use: its update when that is newer, else the image's.
fn in_use<'a>(
    dirs: &AddonDirs,
    image: &'a Manifest,
    updated: &'a [Manifest],
) -> (&'a Manifest, PathBuf) {
    let id = &image.addon.id;
    let newer = (updated.iter()).find(|update| {
        update.addon.id == *id && is_newer(&update.addon.version, &image.addon.version)
    });
    match newer {
        Some(update) => (update, dirs.updates.join(id)),
        None => (image, dirs.image.join(id)),
    }
}

/// The checks of the downloaded copy in `new_folder` (D-370).
fn check_new(
    dirs: &AddonDirs,
    image: &Manifest,
    current: &AddonCopy<'_>,
    new_folder: &Path,
    device: &str,
) -> Verdict {
    let loaded = match load_dir(&dirs.staging) {
        Ok(loaded) => loaded,
        Err(error) => return Verdict::Refuse(error.to_string()),
    };
    let Some(new) = (loaded.addons.iter()).find(|new| new.addon.id == image.addon.id) else {
        return Verdict::Refuse("the package has no good manifest".to_owned());
    };
    let new = AddonCopy {
        manifest: new,
        folder: new_folder,
    };
    check_copy(image, current, &new, device)
}

/// Moves the checked copy of `id` into the updates; the one there before goes to the previous
/// copies. Then writes the stamp.
fn put_in_place(dirs: &AddonDirs, id: &str) -> Result<(), String> {
    let text = |error: std::io::Error| error.to_string();
    fs::create_dir_all(&dirs.updates).map_err(text)?;
    fs::create_dir_all(&dirs.previous).map_err(text)?;
    let in_use = dirs.updates.join(id);
    if in_use.exists() {
        let previous = dirs.previous.join(id);
        fs::remove_dir_all(&previous).ok();
        fs::rename(&in_use, &previous).map_err(text)?;
    }
    fs::rename(dirs.staging.join(id), &in_use).map_err(text)?;
    fs::write(dirs.updates.join(UPDATED_STAMP), id).map_err(text)
}

#[cfg(test)]
mod tests;
