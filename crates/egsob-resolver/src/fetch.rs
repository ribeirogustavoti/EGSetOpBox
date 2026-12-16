// SPDX-License-Identifier: GPL-3.0-only
//! Downloads over HTTPS and SHA-256 checks against published sums (Chat Master D-196, D-199).

use std::fmt::{self, Write as _};
use std::fs::{self, File};
use std::io::{self, Write as _};
use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};

use crate::error::ResolverError;

/// An HTTP agent whose requests give up after `timeout`.
pub(crate) fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into()
}

/// A failed request for `url`.
pub(crate) fn http_error(url: &str, error: &impl fmt::Display) -> ResolverError {
    ResolverError::Http {
        url: url.to_owned(),
        message: error.to_string(),
    }
}

/// Fetches a small text file, e.g. a list of checksums.
///
/// # Errors
///
/// [`ResolverError::Http`] when the request fails or does not end in time.
pub fn fetch_text(url: &str, timeout: Duration) -> Result<String, ResolverError> {
    let mut response = agent(timeout)
        .get(url)
        .call()
        .map_err(|error| http_error(url, &error))?;
    response
        .body_mut()
        .read_to_string()
        .map_err(|error| http_error(url, &error))
}

/// The SHA-256 (lower-case hex) that GNU-style `sums` (`<hash>  <name>` per line) give for `name`.
#[must_use]
pub fn published_sha256(sums: &str, name: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, file) = line.split_once(char::is_whitespace)?;
        let file = file.trim_start().trim_start_matches('*');
        (file == name && hash.len() == 64 && hash.chars().all(|c| c.is_ascii_hexdigit()))
            .then(|| hash.to_ascii_lowercase())
    })
}

/// The SHA-256 of the file at `path`, as lower-case hex.
///
/// # Errors
///
/// [`ResolverError::Io`] when the file cannot be read.
pub fn sha256_of_file(path: &Path) -> Result<String, ResolverError> {
    let mut file = File::open(path).map_err(|error| ResolverError::io(path, error))?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher).map_err(|error| ResolverError::io(path, error))?;
    let mut hex = String::with_capacity(64);
    for byte in hasher.finalize() {
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

/// Downloads `url` to `dest` and checks it against `expected_sha256`; a wrong file is deleted.
///
/// # Errors
///
/// [`ResolverError::Http`], [`ResolverError::Io`] or [`ResolverError::ChecksumMismatch`].
pub fn download_verified(
    url: &str,
    dest: &Path,
    expected_sha256: &str,
    timeout: Duration,
) -> Result<(), ResolverError> {
    let mut response = agent(timeout)
        .get(url)
        .call()
        .map_err(|error| http_error(url, &error))?;
    let mut file = File::create(dest).map_err(|error| ResolverError::io(dest, error))?;
    io::copy(&mut response.body_mut().as_reader(), &mut file)
        .map_err(|error| http_error(url, &error))?;
    file.flush()
        .map_err(|error| ResolverError::io(dest, error))?;
    if sha256_of_file(dest)? == expected_sha256 {
        return Ok(());
    }
    fs::remove_file(dest).map_err(|error| ResolverError::io(dest, error))?;
    let name = dest
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    Err(ResolverError::ChecksumMismatch { name })
}
