// SPDX-License-Identifier: GPL-3.0-only
//! The settings' torrent rows (Chat Master D-418, D-419): the memory for pieces and the
//! upload limit, each moved a step with Left and Right and stored at once. The next torrent
//! that plays uses them.

#[cfg(test)]
mod tests;

use egsob_core::{CACHE_SETTING, DEFAULT_CACHE_MB, DEFAULT_UPLOAD_KB, UPLOAD_SETTING, log};

use super::SettingsScreen;

/// The memory for pieces, in MiB, step by step.
pub const CACHE_STEPS: [u64; 4] = [128, 256, 384, 512];

/// The upload limit, in KiB a second, step by step.
pub const UPLOAD_STEPS: [u64; 5] = [256, 512, 1024, 2048, 5120];

/// The step of `steps` before (`back`) or after `current`, staying at the ends; a value that
/// is not a step goes to the nearest step.
pub fn step(steps: &[u64], current: u64, back: bool) -> u64 {
    let at = (steps.iter())
        .position(|step| *step >= current)
        .unwrap_or(steps.len() - 1);
    let exact = steps.get(at) == Some(&current);
    let to = match (back, exact) {
        (true, _) => at.saturating_sub(1),
        (false, true) => (at + 1).min(steps.len() - 1),
        (false, false) => at,
    };
    steps[to]
}

/// `kib` KiB as the row shows it: `512 KB/s` or `1 MB/s`; `mib` MiB as `256 MB`.
pub fn upload_text(kib: u64) -> String {
    if kib >= 1024 && kib.is_multiple_of(1024) {
        format!("{} MB/s", kib / 1024)
    } else {
        format!("{kib} KB/s")
    }
}

/// The store's name and default of row `row`, with its steps.
fn row_setting(row: usize) -> (&'static str, u64, &'static [u64]) {
    if row == 0 {
        (CACHE_SETTING, DEFAULT_CACHE_MB, &CACHE_STEPS)
    } else {
        (UPLOAD_SETTING, u64::from(DEFAULT_UPLOAD_KB), &UPLOAD_STEPS)
    }
}

impl SettingsScreen {
    /// The stored value of row `row`, or its default.
    fn torrent_setting(&self, row: usize) -> u64 {
        let (name, default, _) = row_setting(row);
        let stored = self
            .store
            .as_ref()
            .ok()
            .and_then(|store| store.setting(name).ok().flatten());
        stored.and_then(|text| text.parse().ok()).unwrap_or(default)
    }

    /// Moves row `row` one step, back when `back`, stores it and writes
    /// `<setting> <value>`.
    pub(super) fn step_torrent(&self, row: usize, back: bool) {
        let (name, _, steps) = row_setting(row);
        let value = step(steps, self.torrent_setting(row), back);
        if let Ok(store) = &self.store
            && let Err(error) = store.set_setting(name, &value.to_string())
        {
            log::warn(&format!("{name}: {error}"));
            return;
        }
        log::info(&format!("{name} {value}"));
    }

    /// Row `row`'s value: `256 MB`, or `1 MB/s`.
    pub(super) fn torrent_value(&self, row: usize) -> String {
        let value = self.torrent_setting(row);
        if row == 0 {
            format!("{value} MB")
        } else {
            upload_text(value)
        }
    }
}
