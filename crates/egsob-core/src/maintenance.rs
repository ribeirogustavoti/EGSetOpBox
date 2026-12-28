// SPDX-License-Identifier: GPL-3.0-only
//! The box's upkeep (Chat Master D-511): the files `egsob --maintain` removes.

use std::path::Path;
use std::time::SystemTime;

use crate::tools::STATE_DIR;

mod files;

pub use files::Freed;

/// Where deploys keep the programs they replace (D-511).
const PROGRAMS_DIR: &str = "/usr/bin";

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
