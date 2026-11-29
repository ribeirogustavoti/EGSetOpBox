// SPDX-License-Identifier: GPL-3.0-only
//! Resolver: yt-dlp management, HLS/DASH and DRM detection.

mod error;
mod fetch;
mod unpack;

pub use error::ResolverError;
pub use fetch::{download_verified, fetch_text, published_sha256, sha256_of_file};
pub use unpack::extract_file;
