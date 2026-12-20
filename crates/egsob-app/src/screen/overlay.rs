// SPDX-License-Identifier: GPL-3.0-only
//! The overlay over the video (the OSD) and the pause icon on the window (Chat Master D-192,
//! D-405).

use std::time::Instant;

use egsob_core::Playback;

use super::State;
use super::tile::{hue, initials};
use crate::osd::{self, OsdContent};
use crate::ui::{OsdView, Placeholder};

/// Shows the OSD and the pause icon (D-192); they only show over the video. A live
/// stream shows LIVE even when mpv gives it a duration (D-239).
pub(super) fn show(window: &Placeholder, state: &State, playback: Playback, now: Instant) {
    let visible = state.osd.is_visible(now);
    let paused = playback.is_paused().unwrap_or(false);
    window.set_pause_icon_visible(paused && !visible);
    if !visible {
        window.set_osd(OsdView::default());
        return;
    }
    let duration = playback.duration().filter(|_| !playback.is_live());
    let content = osd::content(playback.position(), duration);
    window.set_osd(view(state.autoplay.title(), content, paused));
}

/// The overlay of the item `title`, with its tile.
fn view(title: &str, content: OsdContent, paused: bool) -> OsdView {
    OsdView {
        visible: true,
        title: title.into(),
        initials: initials(title).into(),
        hue: hue(title),
        live: content.live,
        paused,
        progress: content.progress,
        time: content.time_text.into(),
        ..OsdView::default()
    }
}

#[cfg(test)]
mod tests;
