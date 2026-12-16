// SPDX-License-Identifier: GPL-3.0-only
//! The key file that encrypts the secrets (Chat Master D-22, D-265).

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use crate::error::DataError;

/// The key size in bytes.
pub const KEY_LEN: usize = 32;

/// Where the key came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyOrigin {
    /// The key file was there.
    Present,
    /// The key file was missing and has been created.
    Created,
}

/// The secrets' key: 32 random bytes, never printed.
#[derive(PartialEq, Eq)]
pub struct SecretKey {
    pub(crate) bytes: [u8; KEY_LEN],
}

impl fmt::Debug for SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SecretKey(..)")
    }
}

impl SecretKey {
    /// Reads the key at `path`, or creates it there with mode 0600 when the file is missing.
    ///
    /// # Errors
    ///
    /// [`DataError::BadKey`] when the file does not hold 32 bytes (it is left as it is),
    /// [`DataError::Io`] when it cannot be read or created.
    pub fn load_or_create(path: &Path) -> Result<(Self, KeyOrigin), DataError> {
        match fs::read(path) {
            Ok(bytes) => Self::from_file(path, &bytes).map(|key| (key, KeyOrigin::Present)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                Self::create(path).map(|key| (key, KeyOrigin::Created))
            }
            Err(error) => Err(io_error("read the key file", path, error)),
        }
    }

    fn from_file(path: &Path, bytes: &[u8]) -> Result<Self, DataError> {
        <[u8; KEY_LEN]>::try_from(bytes)
            .map(|bytes| Self { bytes })
            .map_err(|_| DataError::BadKey {
                path: path.to_owned(),
                len: u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            })
    }

    /// Makes a key from the operating system's random source and writes it to a new file.
    fn create(path: &Path) -> Result<Self, DataError> {
        let mut bytes = [0_u8; KEY_LEN];
        getrandom::fill(&mut bytes).map_err(|error| {
            io_error("make a key for", path, io::Error::other(error.to_string()))
        })?;
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .map_err(|error| io_error("create the key file", path, error))?;
        file.write_all(&bytes)
            .and_then(|()| file.sync_all())
            .map_err(|error| io_error("write the key file", path, error))?;
        Ok(Self { bytes })
    }
}

/// 32 random hexadecimal digits, for an id.
///
/// # Errors
///
/// [`DataError::Crypto`] when the operating system gives no random bytes.
pub fn random_id() -> Result<String, DataError> {
    let mut bytes = [0_u8; 16];
    getrandom::fill(&mut bytes).map_err(|_| DataError::Crypto {
        action: "make an id".to_owned(),
    })?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

fn io_error(action: &str, path: &Path, source: io::Error) -> DataError {
    DataError::Io {
        action: action.to_owned(),
        path: path.to_owned(),
        source,
    }
}
