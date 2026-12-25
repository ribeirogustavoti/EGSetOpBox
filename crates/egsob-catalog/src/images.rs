// SPDX-License-Identifier: GPL-3.0-only
//! Posters and backdrops kept on disk, at most a set size (Chat Master D-329).

use std::fmt::Write as _;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};

use crate::CatalogError;

/// Where the box keeps the images.
pub const IMAGES_DIR: &str = "/var/lib/egsob/images";

/// The most the images may take on disk: 200 MiB.
pub const MAX_IMAGES: u64 = 200 * 1024 * 1024;

/// The number of the next partial download (see [`ImageCache::fetch`]).
static NEXT_PART: AtomicU64 = AtomicU64::new(0);

/// The most of one image that is downloaded: 5 MiB.
const MAX_IMAGE: u64 = 5 * 1024 * 1024;

/// How long a download may take.
const TIMEOUT: Duration = Duration::from_secs(10);

/// Images downloaded into a folder, the oldest removed past a limit.
pub struct ImageCache {
    dir: PathBuf,
    limit: u64,
    agent: ureq::Agent,
}

impl ImageCache {
    /// A cache in `dir` (created when needed) of at most `limit` bytes.
    #[must_use]
    pub fn new(dir: &Path, limit: u64) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build()
            .into();
        Self {
            dir: dir.to_owned(),
            limit,
            agent,
        }
    }

    /// The file of the image at `url`: the SHA-256 of the URL, with the URL's extension
    /// (`.jpg` when it has none).
    #[must_use]
    pub fn path(&self, url: &str) -> PathBuf {
        let name = Sha256::digest(url.as_bytes())
            .iter()
            .fold(String::new(), |mut name, byte| {
                let _written = write!(name, "{byte:02x}");
                name
            });
        self.dir.join(format!("{name}.{}", extension(url)))
    }

    /// The file of the image at `url`, downloaded (at most 5 MiB) when it is not there yet;
    /// a file already there counts as used now. The oldest files go once the folder is past
    /// the limit.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] when the download fails, [`CatalogError::Io`] when the file
    /// cannot be written.
    pub fn fetch(&self, url: &str) -> Result<PathBuf, CatalogError> {
        let path = self.path(url);
        if path.is_file() {
            File::options()
                .append(true)
                .open(&path)
                .and_then(|file| file.set_modified(SystemTime::now()))
                .map_err(|error| io_error(&path, &error))?;
            return Ok(path);
        }
        let mut response = self
            .agent
            .get(url)
            .call()
            .map_err(|error| CatalogError::Http {
                what: url.to_owned(),
                message: error.to_string(),
            })?;
        let mut bytes = Vec::new();
        response
            .body_mut()
            .with_config()
            .limit(MAX_IMAGE)
            .reader()
            .read_to_end(&mut bytes)
            .map_err(|error| CatalogError::Http {
                what: url.to_owned(),
                message: error.to_string(),
            })?;
        fs::create_dir_all(&self.dir).map_err(|error| io_error(&self.dir, &error))?;
        // Each download has its own partial file: two loads of one image at once both succeed.
        let partial = path.with_extension(format!(
            "{}.part",
            NEXT_PART.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&partial, &bytes)
            .and_then(|()| fs::rename(&partial, &path))
            .map_err(|error| io_error(&path, &error))?;
        self.trim().map_err(|error| io_error(&self.dir, &error))?;
        Ok(path)
    }

    /// Removes the least recently used files until the folder is within the limit.
    ///
    /// # Errors
    ///
    /// When the folder cannot be read or a file cannot be removed.
    pub fn trim(&self) -> io::Result<()> {
        let mut files = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            // A file another load renamed or removed meanwhile is not counted.
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if metadata.is_file() {
                files.push((metadata.modified()?, metadata.len(), entry.path()));
            }
        }
        files.sort();
        let mut total: u64 = files.iter().map(|(_, size, _)| size).sum();
        for (_, size, path) in files {
            if total <= self.limit {
                break;
            }
            match fs::remove_file(path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => total -= size,
            }
        }
        Ok(())
    }
}

/// The extension of the file at `url`, lowercase; `jpg` when it has none.
fn extension(url: &str) -> String {
    let path = url.split(['?', '#']).next().unwrap_or_default();
    let name = path.rsplit('/').next().unwrap_or_default();
    match name.rsplit_once('.') {
        Some((_, extension))
            if (1..=4).contains(&extension.len())
                && extension.chars().all(|c| c.is_ascii_alphanumeric()) =>
        {
            extension.to_ascii_lowercase()
        }
        _ => "jpg".to_owned(),
    }
}

/// A file error as a catalog error.
fn io_error(path: &Path, error: &io::Error) -> CatalogError {
    CatalogError::Io {
        what: path.display().to_string(),
        message: error.to_string(),
    }
}
