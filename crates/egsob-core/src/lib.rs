// SPDX-License-Identifier: GPL-3.0-only
//! Core: services, navigation state and event bus.

mod error;
mod playback;
mod test_media;

pub use error::CoreError;
pub use playback::{Playback, PlaybackEvent, VideoSurface};
pub use test_media::{TEST_MEDIA_PATH, TestItem, load_test_media, parse_test_media};
