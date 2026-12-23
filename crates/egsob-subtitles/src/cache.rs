// SPDX-License-Identifier: GPL-3.0-only
//! Subtitle files kept on disk, the last ones used, so that watching a title again spends
//! no download.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::SubtitlesError;

/// Where the box keeps the subtitle files.
pub const SUBTITLES_DIR: &str = "/var/lib/egsob/subtitles";

/// How many files are kept.
pub const MAX_SUBTITLES: usize = 50;

/// Subtitle files in a folder, the least recently used removed past a number of files.
pub struct SubtitleCache {
    dir: PathBuf,
    max: usize,
}

impl SubtitleCache {
    /// A cache in `dir` (created when needed) of at most `max` files.
    #[must_use]
    pub fn new(dir: &Path, max: usize) -> Self {
        Self {
            dir: dir.to_owned(),
            max,
        }
    }

    /// The file of `key` (e.g. `opensubtitles-1234`, a letter, digit, `.`, `-` or `_` kept,
    /// any other character as `_`) when it is kept; it becomes the last used.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<PathBuf> {
        let path = self.path(key);
        let file = fs::File::options().append(true).open(&path).ok()?;
        // Only the order of removal depends on it.
        file.set_modified(SystemTime::now()).ok();
        Some(path)
    }

    /// Keeps `text` as the file of `key`, then removes the least recently used files past
    /// the limit; the file's path.
    ///
    /// # Errors
    ///
    /// [`SubtitlesError::Io`] when the folder or the file cannot be written.
    pub fn put(&self, key: &str, text: &str) -> Result<PathBuf, SubtitlesError> {
        let io = |error: io::Error| SubtitlesError::Io {
            what: self.dir.display().to_string(),
            message: error.to_string(),
        };
        fs::create_dir_all(&self.dir).map_err(io)?;
        let path = self.path(key);
        fs::write(&path, text).map_err(io)?;
        self.prune();
        Ok(path)
    }

    /// The file of `key`.
    fn path(&self, key: &str) -> PathBuf {
        let name: String = (key.chars())
            .map(|c| {
                let kept = c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_');
                if kept { c } else { '_' }
            })
            .collect();
        self.dir.join(format!("{name}.srt"))
    }

    /// Removes the least recently used files past the limit.
    fn prune(&self) {
        let Ok(entries) = fs::read_dir(&self.dir) else {
            return;
        };
        let mut files: Vec<(SystemTime, PathBuf)> = (entries.flatten())
            .filter_map(|entry| {
                let modified = entry.metadata().ok()?.modified().ok()?;
                Some((modified, entry.path()))
            })
            .collect();
        files.sort();
        let extra = files.len().saturating_sub(self.max);
        for (_, path) in files.into_iter().take(extra) {
            // A file that cannot be removed is tried again at the next put.
            fs::remove_file(path).ok();
        }
    }
}
