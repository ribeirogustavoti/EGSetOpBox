// SPDX-License-Identifier: GPL-3.0-only
//! How much of a stream mpv keeps in memory (Chat Master D-411).

use crate::player::Player;

const MIB: i64 = 1 << 20;

/// What mpv may keep of each stream, read ahead and already played: for a film its own
/// defaults, so that seeking stays quick; for a live stream, where nothing can be seeked,
/// much less. mpv lends the read-ahead's unused part to what was played, so both count.
const FILM: [i64; 2] = [150 * MIB, 50 * MIB];
const LIVE: [i64; 2] = [32 * MIB, 8 * MIB];

impl Player {
    /// Sets the buffers for the item that was just opened.
    pub(crate) fn size_buffers(&self) {
        let [ahead, played] = if self.is_live() { LIVE } else { FILM };
        // mpv goes on with the sizes it has when it refuses these.
        self.mpv().set_property("demuxer-max-bytes", ahead).ok();
        self.mpv()
            .set_property("demuxer-max-back-bytes", played)
            .ok();
    }

    /// The buffers in bytes: read ahead, and already played.
    #[must_use]
    pub fn buffers(&self) -> Option<[i64; 2]> {
        let size = |name| self.mpv().get_property(name).ok();
        Some([size("demuxer-max-bytes")?, size("demuxer-max-back-bytes")?])
    }
}
