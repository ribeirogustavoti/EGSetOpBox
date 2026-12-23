// SPDX-License-Identifier: GPL-3.0-only
//! Bluetooth speakers (M8): a speaker as the box knows it, and what the speakers' thread
//! sends.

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
    /// The speakers, after a change.
    List(Vec<Speaker>),
    /// Searching for new speakers.
    Searching,
    /// The box has no Bluetooth, or `BlueZ` does not run: nothing else comes.
    Unavailable(String),
    /// A command failed.
    Failed(String),
}
