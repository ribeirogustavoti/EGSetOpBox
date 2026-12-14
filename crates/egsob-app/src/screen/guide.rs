// SPDX-License-Identifier: GPL-3.0-only
//! The guide in the app (Chat Master D-311): the downloads started with the store, and when
//! the list's programmes must be shown again.

use egsob_core::{GuideUpdates, LoadedAddons};

/// The guide downloads, and the minute the list's programmes were last shown in.
#[derive(Default)]
pub(super) struct GuideView {
    updates: Option<GuideUpdates>,
    shown_minute: Option<i64>,
}

impl GuideView {
    /// Starts the guide downloads for the channels of `addons` with a guide id, when the
    /// store opened (`with_store`); without it there is nowhere to keep the guide.
    pub(super) fn start(addons: &LoadedAddons, with_store: bool) -> Self {
        Self {
            updates: with_store.then(|| GuideUpdates::start(addons.guide_channels())),
            shown_minute: None,
        }
    }

    /// Whether the list's programmes must be shown again at `at` (Unix seconds): a new guide
    /// was stored, or a new minute began, since they were last shown.
    pub(super) fn rows_due(&mut self, at: i64) -> bool {
        let updated = self.updates.as_ref().is_some_and(GuideUpdates::updated);
        let minute = at.div_euclid(60);
        let due = updated || self.shown_minute != Some(minute);
        self.shown_minute = Some(minute);
        due
    }
}

#[cfg(test)]
mod tests;
