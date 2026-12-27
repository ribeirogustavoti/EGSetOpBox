// SPDX-License-Identifier: GPL-3.0-only
//! Resolver: yt-dlp management, HLS/DASH and DRM detection.

mod addons;
mod drm;
mod error;
mod fetch;
mod install;
mod process;
mod remote;
mod tools;
mod unpack;
mod update;
mod widevine;
mod youtube;

pub use addons::{ADDON_INDEX, AddonRelease, fetch_addon, fetch_addon_index, parse_addon_index};
pub use drm::{Manifest, dash_has_drm, has_drm, hls_first_variant, hls_has_drm};
pub use error::ResolverError;
pub use fetch::{download_verified, fetch_text, published_sha256, sha256_of_file};
pub use install::{
    make_executable, previous_path, read_hash_file, swap_in, take_over, write_hash_file,
};
pub use process::run_with_timeout;
pub use remote::fetch_entry;
pub use tools::{Outcome, Tool, ToolPaths, UpdateSettings};
pub use unpack::{MAX_UNPACKED, extract_all, extract_file};
pub use update::update;
pub use widevine::{WidevinePackage, latest_widevine, parse_widevine_answer};
pub use youtube::{
    LIVE_FORMAT, LiveStream, live_page_url, resolve_live, resolve_video, video_page_url,
};
