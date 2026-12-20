// SPDX-License-Identifier: GPL-3.0-only
//! Playback events, polled without waiting (Chat Master D-187).

use libmpv2::events::Event;

use crate::error::PlayerError;
use crate::player::Player;

/// What happened to the current item.
#[derive(Debug)]
pub enum PlayerEvent {
    /// The file was opened and playback starts.
    Started,
    /// The file played to its end.
    Ended,
    /// The file could not be opened or played; the error carries libmpv's message.
    Failed(PlayerError),
}

impl Player {
    /// Returns the next playback event without waiting, or `None` when there is none.
    ///
    /// An item that starts gets its buffers (Chat Master D-411). Other mpv events, and the end of an item replaced by [`Player::load`], are skipped.
    #[must_use]
    pub fn next_event(&self) -> Option<PlayerEvent> {
        loop {
            match self.mpv().wait_event(0.0)? {
                Ok(Event::FileLoaded) => {
                    self.size_buffers();
                    return Some(PlayerEvent::Started);
                }
                // 0 is mpv's MPV_END_FILE_REASON_EOF: the file played to its end.
                Ok(Event::EndFile(0)) => return Some(PlayerEvent::Ended),
                Ok(_) => {}
                Err(source) => return Some(PlayerEvent::Failed(PlayerError::Playback(source))),
            }
        }
    }
}
