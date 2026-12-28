// SPDX-License-Identifier: GPL-3.0-only
//! The files `egsob --maintain` removes (Chat Master D-511): caches not used for 30 days,
//! add-on copies left by an update, and the programs kept by deploys but the newest.

use std::fs::{self, Metadata};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// A cache file not read or written for this long goes.
const CACHE_AGE: Duration = Duration::from_hours(30 * 24);

/// An add-on copy in `addons-previous` or `addons-new` older than this goes.
const COPY_AGE: Duration = Duration::from_hours(24);

/// Bytes freed by one run, by kind.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Freed {
    /// Files under the state directory's `.cache`.
    pub caches: u64,
    /// Add-on copies.
    pub copies: u64,
    /// Kept programs.
    pub programs: u64,
}

impl Freed {
    /// All the bytes freed.
    #[must_use]
    pub fn total(self) -> u64 {
        self.caches + self.copies + self.programs
    }
}

/// Removes what D-511 lists under `state` (the state directory) and `programs` (`/usr/bin`),
/// as of `now`; what cannot be removed stays and is not counted.
#[must_use]
pub fn clean(state: &Path, programs: &Path, now: SystemTime) -> Freed {
    let older = |age: Duration| now.checked_sub(age).unwrap_or(SystemTime::UNIX_EPOCH);
    Freed {
        caches: clean_cache(&state.join(".cache"), older(CACHE_AGE)),
        copies: ["addons-previous", "addons-new"]
            .iter()
            .map(|dir| clean_copies(&state.join(dir), older(COPY_AGE)))
            .sum(),
        programs: clean_programs(programs),
    }
}

/// Removes the files under `dir` neither read nor written since `before`, then the folders
/// left empty; the bytes freed.
fn clean_cache(dir: &Path, before: SystemTime) -> u64 {
    let mut freed = 0;
    for path in entries(dir) {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if meta.is_dir() {
            freed += clean_cache(&path, before);
            fs::remove_dir(&path).ok();
        } else if last_use(&meta) < before && fs::remove_file(&path).is_ok() {
            freed += meta.len();
        }
    }
    freed
}

/// Removes the entries of `dir` last changed before `before`; the bytes freed.
fn clean_copies(dir: &Path, before: SystemTime) -> u64 {
    entries(dir)
        .into_iter()
        .filter(|path| {
            fs::symlink_metadata(path)
                .and_then(|meta| meta.modified())
                .is_ok_and(|modified| modified < before)
        })
        .map(|path| {
            let size = size_of(&path);
            remove(&path).map_or(0, |()| size)
        })
        .sum()
}

/// Removes the kept programs `egsob-<digit>…` in `dir` but the newest; the bytes freed.
fn clean_programs(dir: &Path) -> u64 {
    let mut kept: Vec<(SystemTime, PathBuf, u64)> = entries(dir)
        .into_iter()
        .filter(|path| is_kept_program(path))
        .filter_map(|path| {
            let meta = fs::symlink_metadata(&path).ok()?;
            Some((meta.modified().ok()?, path, meta.len()))
        })
        .collect();
    kept.sort_by_key(|entry| std::cmp::Reverse(entry.0));
    kept.iter()
        .skip(1)
        .filter(|(_, path, _)| fs::remove_file(path).is_ok())
        .map(|(_, _, size)| size)
        .sum()
}

/// Whether `path` names a program a deploy kept: `egsob-` then a digit.
fn is_kept_program(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("egsob-"))
        .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// The later of a file's last read and last write.
fn last_use(meta: &Metadata) -> SystemTime {
    let modified = meta.modified().unwrap_or(SystemTime::UNIX_EPOCH);
    meta.accessed()
        .map_or(modified, |accessed| accessed.max(modified))
}

/// The paths in `dir`; none when it cannot be read.
fn entries(dir: &Path) -> Vec<PathBuf> {
    fs::read_dir(dir).map_or_else(
        |_| Vec::new(),
        |read| {
            read.filter_map(|entry| entry.ok().map(|entry| entry.path()))
                .collect()
        },
    )
}

/// The bytes of the files under `path`.
fn size_of(path: &Path) -> u64 {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => entries(path).iter().map(|entry| size_of(entry)).sum(),
        Ok(meta) => meta.len(),
        Err(_) => 0,
    }
}

/// Removes a file or a folder with what it holds.
fn remove(path: &Path) -> io::Result<()> {
    if fs::symlink_metadata(path)?.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}
