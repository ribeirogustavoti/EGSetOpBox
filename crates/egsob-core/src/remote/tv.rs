// SPDX-License-Identifier: GPL-3.0-only
//! What the box tells the TV when its adapter gets an address (changes Chat Master D-249):
//! it wakes the TV only the first time, when egsob starts; later it only says it is the
//! source, and not at all while the TV is in standby, so that the TV switched off with its
//! own remote stays off.

/// What to send when the adapter gets an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Announce {
    /// `Image View On`, then `Active Source`: the TV turns on and shows the box.
    Wake,
    /// `Active Source` only.
    Source,
    /// Nothing: the TV is in standby.
    Nothing,
}

/// Whether the TV was woken yet, and whether it went to standby since.
#[derive(Debug, Default)]
pub(crate) struct Tv {
    woken: bool,
    standby: bool,
}

impl Tv {
    /// The adapter got an address: what to send.
    pub(crate) fn claimed(&mut self) -> Announce {
        if !self.woken {
            self.woken = true;
            self.standby = false;
            Announce::Wake
        } else if self.standby {
            Announce::Nothing
        } else {
            Announce::Source
        }
    }

    /// The TV went to standby.
    pub(crate) fn standby(&mut self) {
        self.standby = true;
    }

    /// A remote key came: the TV is on.
    pub(crate) fn key(&mut self) {
        self.standby = false;
    }
}

#[cfg(test)]
mod tests;
