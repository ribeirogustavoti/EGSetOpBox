// SPDX-License-Identifier: GPL-3.0-only
//! Input: CEC (/dev/cec0) and evdev keyboard/mouse.

mod cec;
mod error;
mod input;

pub use cec::{Cec, OSD_NAME};
pub use error::InputError;
pub use input::CecInput;
