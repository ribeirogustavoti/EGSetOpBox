// SPDX-License-Identifier: GPL-3.0-only
//! The TV remote over HDMI-CEC, read on its own thread (Chat Master D-246, D-247, D-249,
//! D-255).

mod tv;

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use egsob_input::{Cec, CecInput};

use crate::action::Action;
use crate::log;
use tv::{Announce, Tv};

/// The CEC adapter used when `EGSOB_CEC_DEVICE` is not set: the Pi's HDMI 0 (D-68, D-124).
pub const CEC_DEVICE: &str = "/dev/cec0";

/// What the remote asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RemoteEvent {
    /// A key with an action was pressed.
    Action(Action),
    /// The TV went to standby.
    Standby,
}

/// The remote's events, read on their own thread.
pub struct Remote {
    receiver: Receiver<RemoteEvent>,
}

impl Remote {
    /// Starts reading the remote from the adapter in `EGSOB_CEC_DEVICE`, or [`CEC_DEVICE`].
    /// See [`Remote::start_on`].
    #[must_use]
    pub fn start(notify: impl Fn() + Send + 'static) -> Self {
        let path = std::env::var_os("EGSOB_CEC_DEVICE")
            .map_or_else(|| PathBuf::from(CEC_DEVICE), PathBuf::from);
        Self::start_on(&path, notify)
    }

    /// Starts a thread that claims a playback address on the adapter at `path` and reads it;
    /// `notify` is called after each event is queued, so the caller can take it with
    /// [`Remote::try_next`]. Each time the adapter gets an address the box becomes the TV's
    /// source. If the adapter cannot be opened or read, a warning is logged and no events
    /// come.
    #[must_use]
    pub fn start_on(path: &Path, notify: impl Fn() + Send + 'static) -> Self {
        let path = path.to_path_buf();
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || run(&path, &sender, &notify));
        Self { receiver }
    }

    /// The next queued event, without waiting.
    #[must_use]
    pub fn try_next(&self) -> Option<RemoteEvent> {
        self.receiver.try_recv().ok()
    }
}

/// Reads the adapter until it fails or the [`Remote`] is dropped.
fn run(path: &Path, sender: &Sender<RemoteEvent>, notify: &dyn Fn()) {
    let cec = match Cec::open(path) {
        Ok(cec) => cec,
        Err(error) => {
            log::warn(&format!("cec: {error}; no remote"));
            return;
        }
    };
    let mut claimed = false;
    let mut tv = Tv::default();
    loop {
        let input = match cec.next() {
            Ok(input) => input,
            Err(error) => {
                log::warn(&format!("cec: {error}; no remote"));
                return;
            }
        };
        if let Some(event) = handle(&cec, input, &mut claimed, &mut tv) {
            if sender.send(event).is_err() {
                return;
            }
            notify();
        }
    }
}

/// The event for `input`. A key without an action is logged (D-255); a new address makes
/// the box the TV's source, waking the TV only the first time and never while it is in
/// standby (D-249).
fn handle(cec: &Cec, input: CecInput, claimed: &mut bool, tv: &mut Tv) -> Option<RemoteEvent> {
    match input {
        CecInput::Key(code) => {
            tv.key();
            let action = Action::from_cec_key(code);
            if action.is_none() {
                log::info(&format!("cec: key {code:#04x} not mapped"));
            }
            action.map(RemoteEvent::Action)
        }
        CecInput::Standby => {
            tv.standby();
            log::info("cec: the TV went to standby");
            Some(RemoteEvent::Standby)
        }
        CecInput::Claimed { physical, logical } => {
            if !*claimed {
                announce(cec, tv.claimed(), physical, logical);
            }
            *claimed = true;
            None
        }
        CecInput::Unclaimed => {
            *claimed = false;
            None
        }
    }
}

/// Sends what `announce` says from `logical`, with `physical`, and writes `cec: address
/// <a.b.c.d>: woke the TV`, `…: active source` or `…: TV in standby, nothing sent`.
fn announce(cec: &Cec, announce: Announce, physical: u16, logical: u8) {
    let [high, low] = physical.to_be_bytes();
    let address = format!("{}.{}.{}.{}", high >> 4, high & 15, low >> 4, low & 15);
    let (sent, done) = match announce {
        Announce::Wake => (cec.announce(physical, logical), "woke the TV"),
        Announce::Source => (cec.active_source(physical, logical), "active source"),
        Announce::Nothing => (Ok(()), "TV in standby, nothing sent"),
    };
    match sent {
        Ok(()) => log::info(&format!("cec: address {address}: {done}")),
        Err(error) => log::warn(&format!("cec: {error}")),
    }
}
