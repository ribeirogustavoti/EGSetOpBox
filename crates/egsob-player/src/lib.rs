// SPDX-License-Identifier: GPL-3.0-only
//! Player: libmpv wrapper, tracks, subtitles and OSD state.

mod audio;
mod buffers;
mod error;
mod events;
mod headers;
mod player;
mod stats;
mod tracks;
mod video;

pub use audio::AudioDevice;
pub use error::PlayerError;
pub use events::PlayerEvent;
pub use headers::{StreamHeaders, file_options};
pub use player::{Margins, Player, PlayerConfig};
pub use stats::FrameStats;
pub use tracks::{Track, TrackKind};
pub use video::VideoRenderer;
