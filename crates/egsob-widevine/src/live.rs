// SPDX-License-Identifier: GPL-3.0-only
//! Live DASH streams: segments named by their time (`SegmentTemplate` with a
//! `SegmentTimeline`), in a manifest that is read again while the stream plays.

mod manifest;

pub use manifest::{Representation, Segment, choose, is_live, representations};
