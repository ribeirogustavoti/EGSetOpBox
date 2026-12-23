// SPDX-License-Identifier: GPL-3.0-only
//! The HDMI-CEC adapter, through the kernel CEC API (Chat Master D-24, D-246).

use std::io;
use std::path::Path;

use cec_linux::{
    CecDevice, CecEvent, CecLogAddrType, CecLogAddrs, CecLogicalAddress, CecModeFollower,
    CecModeInitiator, CecOpcode, CecPrimDevType, OSDStr, PollFlags, PollTimeout, VendorID, Version,
};

use crate::error::InputError;
use crate::input::CecInput;

/// The name the TV shows for the box.
pub const OSD_NAME: &str = "EGSetOpBox";

/// The box's CEC adapter, configured as a playback device.
pub struct Cec {
    device: CecDevice,
}

impl Cec {
    /// Opens the adapter at `path` as initiator and follower, clears any logical address left
    /// from an earlier run, and claims a playback logical address named [`OSD_NAME`].
    ///
    /// While the adapter has a physical address this waits until the address is claimed;
    /// without one (TV off or unplugged) the kernel claims it later.
    ///
    /// # Errors
    /// [`InputError::Open`] if `path` cannot be opened, [`InputError::Cec`] if the adapter
    /// refuses the mode or the addresses.
    pub fn open(path: &Path) -> Result<Self, InputError> {
        let device = CecDevice::open(path).map_err(|source| InputError::open(path, source))?;
        device
            .set_mode(CecModeInitiator::Send, CecModeFollower::All)
            .map_err(|source| InputError::cec("set the mode", source))?;
        device
            .set_log(CecLogAddrs::default())
            .map_err(|source| InputError::cec("clear the logical addresses", source))?;
        device
            .set_log(playback_addresses())
            .map_err(|source| InputError::cec("claim a playback address", source))?;
        Ok(Self { device })
    }

    /// Waits for the next input the box reacts to: a remote key, a standby request or a
    /// change of the claimed address. Other messages and events are skipped.
    ///
    /// # Errors
    /// [`InputError::Cec`] if waiting on or reading from the adapter fails.
    pub fn next(&self) -> Result<CecInput, InputError> {
        loop {
            let ready = self
                .device
                .poll(PollFlags::POLLIN | PollFlags::POLLPRI, PollTimeout::NONE)
                .map_err(|source| InputError::cec("wait for the adapter", source))?;
            if ready.contains(PollFlags::POLLPRI)
                && let Some(input) = self.event()?
            {
                return Ok(input);
            }
            if ready.contains(PollFlags::POLLIN)
                && let Some(input) = self.message()?
            {
                return Ok(input);
            }
        }
    }

    /// Makes the box the TV's source: `Image View On` to the TV, which turns it on, then
    /// [`Cec::active_source`] (Chat Master D-249).
    ///
    /// # Errors
    /// [`InputError::Cec`] if `logical` is not a logical address (0–15) or a message is not
    /// sent.
    pub fn announce(&self, physical: u16, logical: u8) -> Result<(), InputError> {
        self.device
            .transmit(
                from(logical)?,
                CecLogicalAddress::Tv,
                CecOpcode::ImageViewOn,
            )
            .map_err(|source| InputError::cec("send Image View On", source))?;
        self.active_source(physical, logical)
    }

    /// Tells every device the box is the source, without waking the TV: `Active Source`
    /// with `physical`, from logical address `logical`.
    ///
    /// # Errors
    /// [`InputError::Cec`] if `logical` is not a logical address (0–15) or the message is
    /// not sent.
    pub fn active_source(&self, physical: u16, logical: u8) -> Result<(), InputError> {
        self.device
            .transmit_data(
                from(logical)?,
                CecLogicalAddress::UnregisteredBroadcast,
                CecOpcode::ActiveSource,
                &physical.to_be_bytes(),
            )
            .map_err(|source| InputError::cec("send Active Source", source))
    }

    /// The adapter state carried by the next event; `None` for lost-message events.
    fn event(&self) -> Result<Option<CecInput>, InputError> {
        let event = self
            .device
            .get_event()
            .map_err(|source| InputError::cec("read an event", source))?;
        Ok(match event {
            CecEvent::StateChange(state) => Some(CecInput::from_state(
                state.phys_addr.to_num(),
                state.log_addr_mask.bits(),
            )),
            CecEvent::LostMsgs(_) => None,
        })
    }

    /// The input carried by the next received message, if the box reacts to it.
    fn message(&self) -> Result<Option<CecInput>, InputError> {
        let message = self
            .device
            .rec()
            .map_err(|source| InputError::cec("receive a message", source))?;
        let opcode = message.opcode().and_then(Result::ok);
        Ok(opcode.and_then(|opcode| CecInput::from_message(opcode.into(), message.parameters())))
    }
}

/// Logical address `logical` as a sender.
fn from(logical: u8) -> Result<CecLogicalAddress, InputError> {
    CecLogicalAddress::try_from(logical)
        .map_err(|_| InputError::cec("announce", io::Error::from(io::ErrorKind::InvalidInput)))
}

/// One playback logical address, CEC 1.4, no vendor ID, named [`OSD_NAME`].
fn playback_addresses() -> CecLogAddrs {
    CecLogAddrs::new(
        VendorID::NONE,
        Version::V1_4,
        OSDStr::from(OSD_NAME.as_bytes()),
        &[CecPrimDevType::PLAYBACK],
        &[CecLogAddrType::PLAYBACK],
    )
}
