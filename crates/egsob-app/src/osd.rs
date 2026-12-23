// SPDX-License-Identifier: GPL-3.0-only
//! The OSD's content, its 3 s hide and its subtitles button's focus (Chat Master D-165,
//! D-191, D-192, D-442).
//! Pure, with the time passed in, so it is tested without a player or a clock.

use std::time::{Duration, Instant};

/// How long the OSD stays after the last key.
pub const OSD_TIME: Duration = Duration::from_secs(3);

/// When the OSD is shown.
#[derive(Debug, Default)]
pub struct Osd {
    visible_until: Option<Instant>,
    /// The subtitles button has the focus (D-442).
    button: bool,
}

impl Osd {
    /// Shows the OSD for [`OSD_TIME`] from `now` (a key was pressed on the video).
    pub fn show(&mut self, now: Instant) {
        self.visible_until = Some(now + OSD_TIME);
    }

    /// Hides the OSD at once (the item is no longer shown); the button loses the focus.
    pub fn hide(&mut self) {
        self.visible_until = None;
        self.button = false;
    }

    /// Gives the subtitles button the focus, or takes it away.
    pub fn focus_button(&mut self, focused: bool) {
        self.button = focused;
    }

    /// Whether the subtitles button has the focus at `now`: never once the OSD hid.
    #[must_use]
    pub fn button_focused(&self, now: Instant) -> bool {
        self.button && self.is_visible(now)
    }

    /// Whether the OSD is shown at `now`.
    #[must_use]
    pub fn is_visible(&self, now: Instant) -> bool {
        self.visible_until.is_some_and(|until| now < until)
    }
}

/// What the OSD shows below the title.
#[derive(Debug, Clone, PartialEq)]
pub struct OsdContent {
    /// No duration: LIVE instead of the seek bar and times.
    pub live: bool,
    /// 0 to 1: how much has played.
    pub progress: f32,
    /// `position / duration`, empty when live.
    pub time_text: String,
}

/// The OSD content for an item at `position` of `duration` seconds (`None` = unknown).
#[must_use]
pub fn content(position: Option<f64>, duration: Option<f64>) -> OsdContent {
    let Some(total) = duration.and_then(to_duration) else {
        return OsdContent {
            live: true,
            progress: 0.0,
            time_text: String::new(),
        };
    };
    let played = position
        .and_then(to_duration)
        .unwrap_or_default()
        .min(total);
    OsdContent {
        live: false,
        progress: fraction(played, total),
        time_text: format!("{} / {}", clock(played), clock(total)),
    }
}

/// `m:ss`, or `h:mm:ss` from one hour on.
#[must_use]
pub fn clock(time: Duration) -> String {
    let seconds = time.as_secs();
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Seconds as a `Duration`; `None` when negative, not a number or too large.
fn to_duration(seconds: f64) -> Option<Duration> {
    Duration::try_from_secs_f64(seconds).ok()
}

/// `played / total` from 0 to 1, computed in thousandths so that no float cast is needed.
fn fraction(played: Duration, total: Duration) -> f32 {
    let total_ms = total.as_millis();
    if total_ms == 0 {
        return 0.0;
    }
    let permille = u16::try_from(played.as_millis() * 1000 / total_ms).unwrap_or(1000);
    f32::from(permille) / 1000.0
}

#[cfg(test)]
mod tests;

/// The text over the video while playback waits for data, e.g. `Buffering… 42 %`; empty
/// while it plays (Chat Master D-422).
#[must_use]
pub fn buffering_text(percent: Option<u8>) -> String {
    percent.map_or_else(String::new, |percent| format!("Buffering… {percent} %"))
}
