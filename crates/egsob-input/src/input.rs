// SPDX-License-Identifier: GPL-3.0-only
//! What the box takes from the CEC bus (Chat Master D-247, D-249).

/// CEC opcode `User Control Pressed`: a remote key, its code in the first parameter.
const USER_CONTROL_PRESSED: u8 = 0x44;
/// CEC opcode `Standby`.
const STANDBY: u8 = 0x36;
/// The kernel's physical address for "none".
const NO_PHYSICAL_ADDRESS: u16 = 0xffff;

/// A CEC message or adapter state the box reacts to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CecInput {
    /// A remote key was pressed (also sent again while it is held): its CEC user control code.
    Key(u8),
    /// The TV asked the devices to go to standby.
    Standby,
    /// The adapter holds a logical address.
    Claimed {
        /// The box's physical address, e.g. `0x1000` for 1.0.0.0.
        physical: u16,
        /// The claimed logical address, 0–15.
        logical: u8,
    },
    /// The adapter holds no logical address (TV off, unplugged, or not claimed yet).
    Unclaimed,
}

impl CecInput {
    /// The input carried by a received message with `opcode` and `parameters`, or `None` for
    /// a message the box ignores (`User Control Released` included).
    #[must_use]
    pub fn from_message(opcode: u8, parameters: &[u8]) -> Option<Self> {
        match opcode {
            USER_CONTROL_PRESSED => parameters.first().map(|&code| Self::Key(code)),
            STANDBY => Some(Self::Standby),
            _ => None,
        }
    }

    /// The adapter state given by a state-change event: `physical` address and the mask of
    /// claimed logical addresses. With several addresses the lowest one is taken.
    #[must_use]
    pub fn from_state(physical: u16, logical_mask: u16) -> Self {
        if physical == NO_PHYSICAL_ADDRESS || logical_mask == 0 {
            return Self::Unclaimed;
        }
        u8::try_from(logical_mask.trailing_zeros()).map_or(Self::Unclaimed, |logical| {
            Self::Claimed { physical, logical }
        })
    }
}
