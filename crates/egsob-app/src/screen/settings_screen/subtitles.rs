// SPDX-License-Identifier: GPL-3.0-only
//! The settings' subtitle size (Small, Medium or Large): moved a step with Left and Right
//! (OK goes to the next one, then back to Small), stored and used at once, and used again
//! when egsob starts.

use egsob_core::{SUBTITLE_SIZE_SETTING, Store, SubtitleSize, log};

use super::SettingsScreen;
use crate::logging::Logging;

/// Draws subtitles at the size stored in `store` (Medium without one), on the player
/// `logging` follows.
pub fn apply(store: Option<&Store>, logging: &Logging) {
    set(logging, stored(store));
}

/// The size stored in `store`; Medium when none is.
fn stored(store: Option<&Store>) -> SubtitleSize {
    let value = store.and_then(|store| store.setting(SUBTITLE_SIZE_SETTING).ok().flatten());
    SubtitleSize::from_setting(value.as_deref())
}

/// Draws subtitles at `size` on the player `logging` follows.
fn set(logging: &Logging, size: SubtitleSize) {
    if let Some(playback) = logging.playback()
        && let Err(error) = playback.set_subtitle_size(size)
    {
        log::warn(&format!("{SUBTITLE_SIZE_SETTING}: {error}"));
    }
}

impl SettingsScreen {
    /// The stored subtitle size.
    pub(super) fn subtitle_size(&self) -> SubtitleSize {
        stored(self.store.as_ref().ok())
    }

    /// Moves the size one step (back with `back`; past Large, OK goes to Small), stores it,
    /// uses it and writes `subtitles.size <size>`.
    pub(super) fn step_subtitle_size(&self, back: bool) {
        let current = self.subtitle_size();
        let mut size = current.step(back);
        if size == current && !back {
            size = SubtitleSize::Small;
        }
        if let Ok(store) = &self.store
            && let Err(error) = store.set_setting(SUBTITLE_SIZE_SETTING, size.setting())
        {
            log::warn(&format!("{SUBTITLE_SIZE_SETTING}: {error}"));
            return;
        }
        set(&self.logging, size);
        log::info(&format!("{SUBTITLE_SIZE_SETTING} {}", size.setting()));
    }
}
