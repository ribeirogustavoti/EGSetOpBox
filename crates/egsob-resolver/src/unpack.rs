// SPDX-License-Identifier: GPL-3.0-only
//! Takes one file out of a zip archive, e.g. `deno` from Deno's release zip (Chat Master D-195).

use std::fs::File;
use std::io;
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
