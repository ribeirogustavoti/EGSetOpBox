// SPDX-License-Identifier: GPL-3.0-only
//! Putting a tested tool in place: executable bit, atomic swap, previous copy (Chat Master D-197).

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use crate::error::ResolverError;

/// Where the copy replaced by the last swap is kept: `<current>.previous`.
#[must_use]
pub fn previous_path(current: &Path) -> PathBuf {
    let mut name = current
        .file_name()
        .map_or_else(OsString::new, OsString::from);
    name.push(".previous");
    current.with_file_name(name)
}

/// Makes `path` executable (`rwxr-xr-x`).
///
/// # Errors
///
/// [`ResolverError::Io`] when the mode cannot be set.
pub fn make_executable(path: &Path) -> Result<(), ResolverError> {
    fs::set_permissions(path, fs::Permissions::from_mode(0o755))
        .map_err(|error| ResolverError::io(path, error))
}

/// Moves `new` to `current`; an existing `current` first becomes `<current>.previous`,
/// replacing the older one. Both renames stay in one directory, so each is atomic.
///
/// # Errors
///
/// [`ResolverError::Io`] when a rename fails.
pub fn swap_in(new: &Path, current: &Path) -> Result<(), ResolverError> {
    if current.exists() {
        let previous = previous_path(current);
        fs::rename(current, &previous).map_err(|error| ResolverError::io(current, error))?;
    }
    fs::rename(new, current).map_err(|error| ResolverError::io(new, error))
}

/// The hash stored in `path`, or `None` when the file does not exist.
///
/// # Errors
///
/// [`ResolverError::Io`] when it exists but cannot be read.
pub fn read_hash_file(path: &Path) -> Result<Option<String>, ResolverError> {
    if !path.exists() {
        return Ok(None);
    }
    let text = fs::read_to_string(path).map_err(|error| ResolverError::io(path, error))?;
    Ok(Some(text.trim().to_owned()))
}

/// Stores `hash` in `path`.
///
/// # Errors
///
/// [`ResolverError::Io`] when the file cannot be written.
pub fn write_hash_file(path: &Path, hash: &str) -> Result<(), ResolverError> {
    fs::write(path, format!("{hash}\n")).map_err(|error| ResolverError::io(path, error))
}
