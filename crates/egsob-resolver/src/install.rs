// SPDX-License-Identifier: GPL-3.0-only
//! Putting a tested tool in place: a directory this user can write in, executable bit,
//! atomic swap, previous copy (Chat Master D-197, D-503).

use std::ffi::OsString;
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use crate::error::ResolverError;

/// Where the copy replaced by the last swap is kept: `<current>.previous`.
#[must_use]
pub fn previous_path(current: &Path) -> PathBuf {
    with_suffix(current, ".previous")
}

/// `path` with `suffix` added to its last name.
fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().map_or_else(OsString::new, OsString::from);
    name.push(suffix);
    path.with_file_name(name)
}

/// Makes `dir` one this user can write in (D-503). When it cannot, as with the image's
/// copy owned by root, its files are copied to `<dir>.own`, `dir` becomes `<dir>.image` and
/// the copy takes its name. Both renames stay in `dir`'s parent, which this user owns.
///
/// # Errors
///
/// [`ResolverError::Io`] when the test file, the copy or a rename fails.
pub fn take_over(dir: &Path) -> Result<(), ResolverError> {
    let probe = dir.join(".writable");
    match fs::File::create(&probe) {
        Ok(_) => return fs::remove_file(&probe).map_err(|error| ResolverError::io(&probe, error)),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {}
        Err(error) => return Err(ResolverError::io(&probe, error)),
    }
    let own = with_suffix(dir, ".own");
    if own.exists() {
        fs::remove_dir_all(&own).map_err(|error| ResolverError::io(&own, error))?;
    }
    copy_files(dir, &own).map_err(|error| ResolverError::io(&own, error))?;
    let image = with_suffix(dir, ".image");
    fs::rename(dir, &image).map_err(|error| ResolverError::io(dir, error))?;
    fs::rename(&own, dir).map_err(|error| ResolverError::io(&own, error))
}

/// Copies the files of `from`, with their modes, to the new directory `to`.
fn copy_files(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        if entry.file_type()?.is_file() {
            fs::copy(entry.path(), to.join(entry.file_name()))?;
        }
    }
    Ok(())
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
