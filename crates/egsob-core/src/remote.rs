// SPDX-License-Identifier: GPL-3.0-only
//! The TV remote over HDMI-CEC, read on its own thread (Chat Master D-246, D-247, D-249,
//! D-255).

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

use egsob_input::{Cec, CecInput};

use crate::action::Action;
use crate::log;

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
    loop {
        let input = match cec.next() {
            Ok(input) => input,
            Err(error) => {
                log::warn(&format!("cec: {error}; no remote"));
                return;
            }
        };
        if let Some(event) = handle(&cec, input, &mut claimed) {
            if sender.send(event).is_err() {
                return;
            }
            notify();
        }
    }
}

/// The event for `input`. A key without an action is logged (D-255); a new address makes
/// the box the TV's source (D-249).
fn handle(cec: &Cec, input: CecInput, claimed: &mut bool) -> Option<RemoteEvent> {
    match input {
        CecInput::Key(code) => {
            let action = Action::from_cec_key(code);
            if action.is_none() {
                log::info(&format!("cec: key {code:#04x} not mapped"));
            }
            action.map(RemoteEvent::Action)
        }
        CecInput::Standby => Some(RemoteEvent::Standby),
        CecInput::Claimed { physical, logical } => {
            if !*claimed && let Err(error) = cec.announce(physical, logical) {
                log::warn(&format!("cec: {error}"));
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
