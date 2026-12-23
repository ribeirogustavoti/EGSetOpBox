// SPDX-License-Identifier: GPL-3.0-only
//! Bluetooth speakers (M8): searched, paired, connected, disconnected and forgotten on a
//! thread of their own, as each takes seconds; the list is sent again after each of them
//! and whenever it changes, and checked every 5 s so that a speaker switched off is seen.

#[cfg(test)]
mod tests;

use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use egsob_bluetooth::{Bluetooth, BluetoothError};

use crate::log;

/// How long a search lasts.
const SEARCH_TIME: Duration = Duration::from_secs(10);

/// How often the list is checked.
const CHECK_EVERY: Duration = Duration::from_secs(5);

/// A speaker, headphones or another audio device.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Speaker {
    /// Its address, e.g. `AA:BB:CC:DD:EE:FF`.
    pub address: String,
    /// Its name.
    pub name: String,
    /// Whether it is paired with the box.
    pub paired: bool,
    /// Whether it is connected now.
    pub connected: bool,
}

/// What the speakers' thread sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeakersEvent {
    /// The speakers: at the start, after a change, and after each command.
    List(Vec<Speaker>),
    /// Searching for new speakers.
    Searching,
    /// The box has no Bluetooth, or `BlueZ` does not run: nothing else comes.
    Unavailable(String),
    /// A command failed.
    Failed(String),
}

/// What the speakers' thread is asked to do.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Command {
    Search,
    Connect(String),
    Disconnect(String),
    Forget(String),
}

/// The speakers' thread.
pub struct Speakers {
    commands: Sender<Command>,
    events: Receiver<SpeakersEvent>,
}

impl Speakers {
    /// Starts the thread; it opens the adapter, then sends the list.
    #[must_use]
    pub fn start() -> Self {
        let (commands, inbox) = mpsc::channel();
        let (outbox, events) = mpsc::channel();
        thread::spawn(move || run(&inbox, &outbox));
        Self { commands, events }
    }

    /// Searches for new speakers for 10 s.
    pub fn search(&self) {
        self.commands.send(Command::Search).ok();
    }

    /// Pairs, trusts and connects the speaker at `address`.
    pub fn connect(&self, address: &str) {
        self.commands
            .send(Command::Connect(address.to_owned()))
            .ok();
    }

    /// Disconnects the speaker at `address`.
    pub fn disconnect(&self, address: &str) {
        (self.commands.send(Command::Disconnect(address.to_owned()))).ok();
    }

    /// Forgets the speaker at `address`.
    pub fn forget(&self, address: &str) {
        self.commands.send(Command::Forget(address.to_owned())).ok();
    }

    /// The next event, if one came.
    #[must_use]
    pub fn poll(&self) -> Option<SpeakersEvent> {
        self.events.try_recv().ok()
    }
}

/// The thread: opens the adapter, then does each command and checks the list.
fn run(inbox: &Receiver<Command>, outbox: &Sender<SpeakersEvent>) {
    let bluetooth = match Bluetooth::open() {
        Ok(bluetooth) => bluetooth,
        Err(error) => {
            log::info(&format!("bluetooth: {error}"));
            outbox
                .send(SpeakersEvent::Unavailable(error.to_string()))
                .ok();
            return;
        }
    };
    let mut sent: Option<Vec<Speaker>> = None;
    loop {
        let command = match inbox.recv_timeout(CHECK_EVERY) {
            Ok(command) => Some(command),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => return,
        };
        let asked = command.is_some();
        if let Some(command) = command
            && let Err(error) = act(&bluetooth, command, outbox)
        {
            log::warn(&format!("bluetooth: {error}"));
            outbox.send(SpeakersEvent::Failed(error.to_string())).ok();
        }
        let list = bluetooth
            .speakers()
            .map(|list| list.into_iter().map(speaker).collect());
        if let Ok(list) = list
            && (asked || sent.as_ref() != Some(&list))
        {
            outbox.send(SpeakersEvent::List(list.clone())).ok();
            sent = Some(list);
        }
    }
}

/// Does `command`, writing `bluetooth: <command> <address>`.
fn act(
    bluetooth: &Bluetooth,
    command: Command,
    outbox: &Sender<SpeakersEvent>,
) -> Result<(), BluetoothError> {
    log::info(&format!("bluetooth: {command:?}").to_lowercase());
    match command {
        Command::Search => {
            outbox.send(SpeakersEvent::Searching).ok();
            bluetooth.search(SEARCH_TIME).map(|_| ())
        }
        Command::Connect(address) => bluetooth.connect(&address),
        Command::Disconnect(address) => bluetooth.disconnect(&address),
        Command::Forget(address) => bluetooth.forget(&address),
    }
}

/// The crate's speaker as core's.
fn speaker(speaker: egsob_bluetooth::Speaker) -> Speaker {
    Speaker {
        address: speaker.address,
        name: speaker.name,
        paired: speaker.paired,
        connected: speaker.connected,
    }
}
