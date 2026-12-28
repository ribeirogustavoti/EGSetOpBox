// SPDX-License-Identifier: GPL-3.0-only
//! The box's upkeep (Chat Master D-510…D-512): the database, pruned at night and compacted
//! once a week by the running egsob; the files `egsob --maintain` removes; the disk's space.

use std::path::Path;
use std::process::Command;
use std::time::SystemTime;

use crate::error::CoreError;
use crate::store::Store;
use crate::tools::STATE_DIR;

mod files;

pub use files::Freed;

/// Where deploys keep the programs they replace (D-511).
const PROGRAMS_DIR: &str = "/usr/bin";

/// The setting holding when the database was last compacted, in Unix seconds.
const COMPACTED_AT: &str = "maintenance.compacted_at";

/// A day, in seconds.
const DAY: i64 = 24 * 60 * 60;

/// Guide programmes go 1 day after they end (D-510).
const GUIDE_KEPT: i64 = DAY;

/// Resume positions and history entries go after 6 months without a play (D-510).
const PLAYED_KEPT: i64 = 182 * DAY;

/// The database is compacted once a week (D-510).
const COMPACT_EVERY: i64 = 7 * DAY;

/// Prunes the database of `store` as of `now` (Unix seconds), and compacts it when the last
/// compaction is a week old; the journal line's text.
///
/// # Errors
///
/// When the database cannot be pruned or compacted.
pub fn maintain_database(store: &Store, now: i64) -> Result<String, CoreError> {
    let database = store.database();
    let pruned = database
        .prune(now - GUIDE_KEPT, now - PLAYED_KEPT)
        .map_err(CoreError::service)?;
    let last = store
        .setting(COMPACTED_AT)?
        .and_then(|text| text.parse::<i64>().ok())
        .unwrap_or(0);
    let compacted = now - last >= COMPACT_EVERY;
    if compacted {
        database.compact().map_err(CoreError::service)?;
        store.set_setting(COMPACTED_AT, &now.to_string())?;
    }
    Ok(format!(
        "maintenance: database: {} programmes, {} positions, {} history entries removed{}",
        pruned.programmes,
        pruned.positions,
        pruned.history,
        if compacted { "; compacted" } else { "" }
    ))
}

/// Removes the files of D-511 on the box; the journal line's text.
#[must_use]
pub fn maintain_files() -> String {
    files_line(files::clean(
        Path::new(STATE_DIR),
        Path::new(PROGRAMS_DIR),
        SystemTime::now(),
    ))
}

/// The journal line of a run that freed `freed`.
#[must_use]
pub fn files_line(freed: Freed) -> String {
    format!(
        "maintenance: {} freed (caches {}, add-on copies {}, old programs {})",
        size_text(freed.total()),
        size_text(freed.caches),
        size_text(freed.copies),
        size_text(freed.programs)
    )
}

/// The disk of the state directory, as Settings → About shows it (D-512):
/// `<used> used, <free> free`; `None` when `df` cannot tell.
#[must_use]
pub fn disk_text() -> Option<String> {
    let output = Command::new("df")
        .args(["--block-size=1", "--output=used,avail", STATE_DIR])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    let mut numbers = text.lines().nth(1)?.split_whitespace();
    let used = numbers.next()?.parse().ok()?;
    let free = numbers.next()?.parse().ok()?;
    Some(format!(
        "{} used, {} free",
        size_text(used),
        size_text(free)
    ))
}

/// `bytes` in B, KB, MB or GB (powers of 1000), one decimal past bytes.
#[must_use]
pub fn size_text(bytes: u64) -> String {
    const UNITS: [&str; 3] = ["KB", "MB", "GB"];
    if bytes < 1000 {
        return format!("{bytes} B");
    }
    let mut value = f64::from(u32::try_from(bytes / 100).unwrap_or(u32::MAX)) / 10.0;
    let mut unit = 0;
    while value >= 1000.0 && unit + 1 < UNITS.len() {
        value /= 1000.0;
        unit += 1;
    }
    format!("{value:.1} {}", UNITS[unit])
}

#[cfg(test)]
mod tests;
