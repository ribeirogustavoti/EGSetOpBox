// SPDX-License-Identifier: GPL-3.0-only
//! Takes one file out of a zip archive, e.g. `deno` from Deno's release zip (Chat Master D-195),
//! or all of them, e.g. an add-on's package (D-369).

use std::fs::{self, File};
use std::io::{self, Read as _};
use std::path::Path;

use crate::error::ResolverError;

/// Writes the archive entry `entry` of the zip at `archive` to `dest`.
///
/// # Errors
///
/// [`ResolverError::Unzip`] when the archive cannot be read or has no such entry;
/// [`ResolverError::Io`] when `dest` cannot be written.
pub fn extract_file(archive: &Path, entry: &str, dest: &Path) -> Result<(), ResolverError> {
    let unzip_error = |message: String| ResolverError::Unzip {
        path: archive.to_path_buf(),
        message,
    };
    let file = File::open(archive).map_err(|error| ResolverError::io(archive, error))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|error| unzip_error(error.to_string()))?;
    let mut source = zip
        .by_name(entry)
        .map_err(|error| unzip_error(format!("{entry}: {error}")))?;
    let mut target = File::create(dest).map_err(|error| ResolverError::io(dest, error))?;
    io::copy(&mut source, &mut target).map_err(|error| ResolverError::io(dest, error))?;
    Ok(())
}

/// The most bytes that [`extract_all`] writes from one archive (4 MiB).
pub const MAX_UNPACKED: u64 = 4 << 20;

/// Writes every file of the zip at `archive` into the folder `dest`, which is made first and
/// must not exist yet, e.g. an add-on's package (Chat Master D-369). A name that would leave
/// `dest`, or more than [`MAX_UNPACKED`] bytes in all, fails it; what was written stays for
/// the caller to remove.
///
/// # Errors
///
/// [`ResolverError::Unzip`] when the archive cannot be read, names a path outside `dest` or
/// is too big; [`ResolverError::Io`] when a file cannot be written.
pub fn extract_all(archive: &Path, dest: &Path) -> Result<(), ResolverError> {
    let unzip_error = |message: String| ResolverError::Unzip {
        path: archive.to_path_buf(),
        message,
    };
    let file = File::open(archive).map_err(|error| ResolverError::io(archive, error))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|error| unzip_error(error.to_string()))?;
    fs::create_dir(dest).map_err(|error| ResolverError::io(dest, error))?;
    let mut left = MAX_UNPACKED;
    for index in 0..zip.len() {
        let mut entry = (zip.by_index(index)).map_err(|error| unzip_error(error.to_string()))?;
        let Some(name) = entry.enclosed_name() else {
            return Err(unzip_error(format!("{} leaves the folder", entry.name())));
        };
        let target = dest.join(name);
        if entry.is_dir() {
            fs::create_dir_all(&target).map_err(|error| ResolverError::io(&target, error))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| ResolverError::io(parent, error))?;
        }
        let mut out = File::create(&target).map_err(|error| ResolverError::io(&target, error))?;
        let written = io::copy(&mut (&mut entry).take(left + 1), &mut out)
            .map_err(|error| ResolverError::io(&target, error))?;
        if written > left {
            return Err(unzip_error(format!("more than {MAX_UNPACKED} bytes")));
        }
        left -= written;
    }
    Ok(())
}
