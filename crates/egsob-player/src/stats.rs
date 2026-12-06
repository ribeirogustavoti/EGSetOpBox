// SPDX-License-Identifier: GPL-3.0-only
//! Frame statistics of the playing video (Chat Master D-204).

use crate::player::Player;

/// mpv's frame counters for the current video. They can go back to 0, e.g. on a new item or
/// a seek.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameStats {
    /// Frames the decoder dropped (`decoder-frame-drop-count`).
    pub decoder_dropped: i64,
    /// Late frames the video output dropped (`frame-drop-count`).
    pub output_dropped: i64,
    /// Measured frame rate of the decoder output (`estimated-vf-fps`); `None` until mpv has
    /// measured it.
    pub fps: Option<f64>,
}

impl Player {
    /// The current video's frame statistics; `None` when no video plays.
    #[must_use]
    pub fn frame_stats(&self) -> Option<FrameStats> {
        let mpv = self.mpv();
        Some(FrameStats {
            decoder_dropped: mpv.get_property("decoder-frame-drop-count").ok()?,
            output_dropped: mpv.get_property("frame-drop-count").ok()?,
            fps: mpv.get_property("estimated-vf-fps").ok(),
        })
    }
}
