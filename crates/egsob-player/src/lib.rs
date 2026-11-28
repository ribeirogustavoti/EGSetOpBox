// SPDX-License-Identifier: GPL-3.0-only
//! Player: libmpv wrapper, tracks, subtitles and OSD state.

mod error;
mod events;
mod player;
mod tracks;
mod video;

pub use error::PlayerError;
pub use events::PlayerEvent;
pub use player::{Player, PlayerConfig};
pub use tracks::{Track, TrackKind};
pub use video::VideoRenderer;
