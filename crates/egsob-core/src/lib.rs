// SPDX-License-Identifier: GPL-3.0-only
//! Core: services, navigation state and event bus.

mod error;
mod playback;

pub use error::CoreError;
pub use playback::{Playback, VideoSurface};
