// SPDX-License-Identifier: GPL-3.0-only
//! The Bluetooth speakers the settings show (M8): their thread is asked, and the sound
//! follows the one connected, switching back to the TV when it drops. A speaker connects a
//! moment before `PipeWire` lists it, so the switch is tried again each second until it is.

use std::time::{Duration, Instant};

use egsob_core::{Speaker, Speakers, SpeakersEvent, log};

use crate::logging::Logging;

/// How often a switch to a speaker not listed yet is tried again.
const RETRY_EVERY: Duration = Duration::from_secs(1);

/// The speakers' thread, what it last said, and the sound's switch still to do.
pub struct SpeakerRows {
    speakers: Speakers,
    list: Vec<Speaker>,
    retry: Option<Instant>,
}

impl SpeakerRows {
    /// Starts the speakers' thread.
    pub fn start() -> Self {
        Self {
            speakers: Speakers::start(),
            list: Vec::new(),
            retry: None,
        }
    }

    /// Takes what the thread sent; a new connected speaker, or none, moves the sound on
    /// the player `logging` follows. True when the rows changed.
    pub fn poll(&mut self, logging: &Logging, now: Instant) -> bool {
        let mut changed = false;
        while let Some(event) = self.speakers.poll() {
            changed = true;
            if let SpeakersEvent::List(list) = event {
                if connected(&self.list) != connected(&list) {
                    self.retry = Some(now);
                }
                self.list = list;
            }
        }
        if self.retry.is_some_and(|at| now >= at) {
            let done = play_on(logging, &self.list);
            self.retry = (!done).then(|| now + RETRY_EVERY);
        }
        changed
    }
}

/// The address of the speaker connected in `list`.
fn connected(list: &[Speaker]) -> Option<&str> {
    let speaker = list.iter().find(|speaker| speaker.connected);
    speaker.map(|speaker| speaker.address.as_str())
}

/// Plays the sound on the connected speaker of `list`, else on the TV; false when it must
/// be tried again.
fn play_on(logging: &Logging, list: &[Speaker]) -> bool {
    let Some(playback) = logging.playback() else {
        return true;
    };
    playback.play_on(list).unwrap_or_else(|error| {
        log::warn(&format!("audio output: {error}"));
        true
    })
}
