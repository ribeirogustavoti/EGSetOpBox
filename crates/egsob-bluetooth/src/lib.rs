// SPDX-License-Identifier: GPL-3.0-only
//! Bluetooth: the speakers the box can play its sound on, through `BlueZ`.

mod connect;
mod speakers;

use std::fmt;

pub use speakers::{Bluetooth, Speaker};

/// A failure while talking to `BlueZ`.
#[derive(Debug)]
pub struct BluetoothError {
    /// What was done, e.g. `search`.
    pub what: String,
    /// What went wrong.
    pub message: String,
}

impl BluetoothError {
    /// A failure of `what`.
    pub(crate) fn new(what: &str, message: impl fmt::Display) -> Self {
        Self {
            what: what.to_owned(),
            message: message.to_string(),
        }
    }
}

impl fmt::Display for BluetoothError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.what, self.message)
    }
}

impl std::error::Error for BluetoothError {}
