// SPDX-License-Identifier: GPL-3.0-only
//! Reads the add-ons of a folder, one sub-folder per add-on (Chat Master D-284, D-286).

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use crate::AddonError;
use crate::manifest::{Manifest, parse_manifest};

/// The manifest's file name in an add-on's folder.
pub const MANIFEST: &str = "manifest.toml";

/// The add-ons of a folder: the good ones and why the others cannot be used.
#[derive(Debug, Default)]
pub struct Loaded {
    /// Checked manifests, in the order of their folder names.
    pub addons: Vec<Manifest>,
    /// Sub-folders that are not good add-ons: the folder's name and the reason.
    pub failures: Vec<(String, AddonError)>,
}

/// Reads `<dir>/<folder>/manifest.toml` for every sub-folder of `dir`, sorted by name; a
/// manifest's id must be its folder's name. Files in `dir` are ignored, and a missing `dir`
/// has no add-ons.
///
/// # Errors
///
/// [`AddonError::Io`] when `dir` exists but cannot be read.
pub fn load_dir(dir: &Path) -> Result<Loaded, AddonError> {
    let io_error = |source| AddonError::Io {
        path: dir.to_owned(),
        source,
    };
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Loaded::default()),
        Err(error) => return Err(io_error(error)),
    };
    let mut folders = Vec::new();
    for entry in entries {
        let entry = entry.map_err(io_error)?;
        if entry.path().is_dir() {
            folders.push(entry.file_name().to_string_lossy().into_owned());
        }
    }
    folders.sort();
    let mut loaded = Loaded::default();
    for folder in folders {
        match load_one(&dir.join(&folder), &folder) {
            Ok(manifest) => loaded.addons.push(manifest),
            Err(error) => loaded.failures.push((folder, error)),
        }
    }
    Ok(loaded)
}

/// Reads and checks the manifest in `path`, whose folder is named `folder`.
fn load_one(path: &Path, folder: &str) -> Result<Manifest, AddonError> {
    let file = path.join(MANIFEST);
    let text = fs::read_to_string(&file).map_err(|source| AddonError::Io { path: file, source })?;
    let manifest = parse_manifest(&text)?;
    if manifest.addon.id != folder {
        return Err(AddonError::Invalid(format!(
            "id \"{}\" is not its folder's name",
            manifest.addon.id
        )));
    }
    Ok(manifest)
}
