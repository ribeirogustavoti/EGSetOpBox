// SPDX-License-Identifier: GPL-3.0-only
//! The overlay over the video (the OSD) and the pause icon on the window (Chat Master D-192,
//! D-405).

use std::time::Instant;

use egsob_core::Playback;

use super::tile::{hue, initials};
use super::{State, list_screen};
use crate::osd::{self, OsdContent};
use crate::ui::{ChannelRow, OsdView, Placeholder};

/// Shows the OSD and the pause icon (D-192); they only show over the video. A live
/// stream shows LIVE even when mpv gives it a duration (D-239), and a live channel its
/// programmes from the stored guide (D-405).
pub(super) fn show(window: &Placeholder, state: &State, playback: Playback, now: Instant) {
    let visible = state.osd.is_visible(now);
    let paused = playback.is_paused().unwrap_or(false);
    window.set_pause_icon_visible(paused && !visible);
    window.set_buffering_text(osd::buffering_text(playback.buffering()).into());
    if !visible {
        window.set_osd(OsdView::default());
        return;
    }
    let duration = playback.duration().filter(|_| !playback.is_live());
    let content = osd::content(playback.position(), duration);
    let mut view = view(state.autoplay.title(), content, paused);
    view.button_focused = state.osd.button_focused(now);
    if view.live
        && let Some(channel) = list_screen::playing_row(state, list_screen::unix_now())
    {
        add_programmes(&mut view, channel);
    }
    window.set_osd(view);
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

/// The programme now on the live `channel`, its end and its progress, and the next one.
fn add_programmes(view: &mut OsdView, channel: ChannelRow) {
    view.programmes = channel.programmes;
    view.until = channel.until;
    view.progress = channel.progress;
}

#[cfg(test)]
mod tests;
