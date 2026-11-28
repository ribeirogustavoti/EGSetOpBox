// SPDX-License-Identifier: GPL-3.0-only
//! Player: libmpv wrapper, tracks, subtitles and OSD state.

mod error;
mod player;

pub use error::PlayerError;
pub use player::{Player, PlayerConfig};
