// SPDX-License-Identifier: GPL-3.0-only
//! The Bluetooth speakers in the settings (M8): `Search for speakers`, then up to five
//! speakers; OK on one connects it, or disconnects it when it is connected, and Left forgets
//! a paired one. The sound follows the one connected, back to the TV when it drops; a
//! speaker connects a moment before `PipeWire` lists it, so the switch is tried again each
//! second until it is.

use std::time::{Duration, Instant};

use egsob_core::{Speaker, Speakers, SpeakersEvent, log};

use super::text_row;
use crate::logging::Logging;
use crate::screen::settings::SettingsFocus;
use crate::ui::SettingsRow;

/// How often a switch to a speaker not listed yet is tried again.
const RETRY_EVERY: Duration = Duration::from_secs(1);

/// The most speakers listed: the rows on screen under the search.
const MOST: usize = 5;

/// The speakers' thread, what it last said, what is going on, and the sound's switch
/// still to do.
pub struct SpeakerRows {
    speakers: Speakers,
    list: Vec<Speaker>,
    /// The search row's value: `Searching…`, `No Bluetooth`, `Failed`, or nothing.
    status: &'static str,
    /// The speaker being connected or disconnected.
    busy: Option<String>,
    retry: Option<Instant>,
}

impl SpeakerRows {
    /// Starts the speakers' thread.
    pub fn start() -> Self {
        Self {
            speakers: Speakers::start(),
            list: Vec::new(),
            status: "",
            busy: None,
            retry: None,
        }
    }

    /// Takes what the thread sent; a new connected speaker, or none, moves the sound on
    /// the player `logging` follows, and `focus` gets the speakers' count. True when the
    /// rows changed.
    pub fn poll(&mut self, logging: &Logging, focus: Option<&mut SettingsFocus>) -> bool {
        let now = Instant::now();
        let mut changed = false;
        while let Some(event) = self.speakers.poll() {
            changed = true;
            self.take(event, now);
        }
        if self.retry.is_some_and(|at| now >= at) {
            let done = play_on(logging, &self.list);
            self.retry = (!done).then(|| now + RETRY_EVERY);
        }
        if let Some(focus) = focus {
            focus.set_speaker_rows(self.list.len().min(MOST));
        }
        changed
    }

    /// The rows: the search, then each speaker with its state.
    pub fn rows(&self) -> Vec<SettingsRow> {
        let speakers = self.list.iter().take(MOST).map(|speaker| {
            let busy = self.busy.as_deref() == Some(speaker.address.as_str());
            let state = match (busy, speaker.connected, speaker.paired) {
                (true, _, _) => "Wait…",
                (false, true, _) => "Connected",
                (false, false, true) => "Paired · ◀ forgets",
                (false, false, false) => "New",
            };
            text_row(speaker.name.clone(), state.to_owned())
        });
        let search = text_row("Search for speakers".to_owned(), self.status.to_owned());
        std::iter::once(search).chain(speakers).collect()
    }

    /// OK (or Left, with `left`) on row `row`: searches, connects, disconnects or forgets.
    pub fn act(&mut self, row: usize, left: bool) {
        if self.status == "No Bluetooth" {
            return;
        }
        let Some(speaker) = row.checked_sub(1).and_then(|n| self.list.get(n)) else {
            if !left {
                self.speakers.search();
            }
            return;
        };
        let address = speaker.address.clone();
        match (left, speaker.connected, speaker.paired) {
            (true, false, true) => self.speakers.forget(&address),
            (true, _, _) => return,
            (false, true, _) => self.speakers.disconnect(&address),
            (false, false, _) => self.speakers.connect(&address),
        }
        self.busy = Some(address);
    }

    /// The speakers listed.
    pub fn list(&self) -> &[Speaker] {
        &self.list
    }

    /// Plays the sound on speaker `n` of [`SpeakerRows::list`], connecting it, or on the TV
    /// with `None`, disconnecting the one connected.
    pub fn output(&self, speaker: Option<usize>) {
        let connected = self.list.iter().find(|speaker| speaker.connected);
        match speaker.and_then(|n| self.list.get(n)) {
            Some(speaker) if !speaker.connected => self.speakers.connect(&speaker.address),
            Some(_) => {}
            None => {
                if let Some(speaker) = connected {
                    self.speakers.disconnect(&speaker.address);
                }
            }
        }
    }

    /// Takes `event`.
    fn take(&mut self, event: SpeakersEvent, now: Instant) {
        match event {
            SpeakersEvent::List(list) => {
                if connected(&self.list) != connected(&list) {
                    self.retry = Some(now);
                }
                self.list = list;
                (self.status, self.busy) = ("", None);
            }
            SpeakersEvent::Searching => self.status = "Searching…",
            SpeakersEvent::Unavailable(_) => self.status = "No Bluetooth",
            SpeakersEvent::Failed(_) => (self.status, self.busy) = ("Failed", None),
        }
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
