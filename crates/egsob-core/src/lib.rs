// SPDX-License-Identifier: GPL-3.0-only
//! Core: services, navigation state and event bus.

mod account;
mod action;
mod addon_update;
mod addons;
mod catalog;
mod catalog_script;
mod catalog_stremio;
mod channels;
mod clock;
mod error;
mod guide;
mod home;
mod languages;
mod library;
mod live;
pub mod log;
mod maintenance;
mod network;
mod options;
mod playback;
mod remote;
mod speakers;
mod store;
mod stream_text;
mod stremio;
mod stremio_account;
mod stremio_catalog;
mod subtitles;
mod task;
mod test_media;
mod tools;
mod torrent;
mod widevine;

pub use action::Action;
pub use addons::{ADDONS_DIR, AddonFacts, AddonSummary, AddonUpdates, LoadedAddons, UPDATES_DIR};
pub use catalog::{Answer, CatalogQueries, EpisodeInfo, Query, SeasonInfo, TitleDetails};
pub use catalog_script::ScriptCatalogs;
pub use catalog_stremio::StreamChoice;
pub use channels::{Channel, channel_list};
pub use clock::clock_synchronised;
pub use error::CoreError;
pub use guide::{GUIDE_URL, GuideChannel, GuideUpdates, OnAir, Programme, update_guide};
pub use home::{HomeFeed, HomeRow, HomeRows, MediaKind, Poster, StremioTitle, TMDB_KEY};
pub use languages::{Language, auto_subtitle, language};
pub use library::{CONTINUE_WATCHING, Left, SAVE_EVERY, Saved, Watch, episode_id, movie_id};
pub use live::{AddonScript, DRM_REASON, LiveResolve, Stream};
pub use maintenance::{Freed, disk_text, files_line, maintain_database, maintain_files, size_text};
pub use network::local_ipv4;
pub use options::{Listed, OPTIONS_ROWS, OptionsMenu, OptionsOutcome, OptionsRow, track_label};
pub use playback::{
    FrameStats, Picture, Playback, PlaybackEvent, SUBTITLE_SIZE_SETTING, SubtitleSize, Track,
    TrackKind, VideoSurface,
};
pub use remote::{CEC_DEVICE, Remote, RemoteEvent};
pub use speakers::{Speaker, Speakers, SpeakersEvent};
pub use store::{SecretStatus, Store};
pub use stremio::{
    STREMIO_ADDON_ENV, StremioAdd, StremioAddon, remove_stremio, set_stremio_enabled,
    stremio_at_start,
};
pub use stremio_account::{
    STREMIO_API, STREMIO_EMAIL, STREMIO_KEY, StremioImport, StremioSignIn, stremio_account,
    stremio_sign_out,
};
pub use stremio_catalog::{Browsed, COMMUNITY_ADDONS, CommunityAddon, StremioBrowse};
pub use subtitles::{Fetched, OnlineSubtitle, SubtitleFetch, SubtitleSearch, SubtitleSource};
pub use task::Task;
pub use test_media::{TestItem, TestSource};
pub use tools::{STATE_DIR, ToolReport, update_tools};
pub use torrent::{
    CACHE_SETTING, DEFAULT_CACHE_MB, DEFAULT_UPLOAD_KB, TorrentSource, UPLOAD_SETTING,
};
pub use widevine::{
    WidevineStream, fetch_widevine_licence, install_widevine, run_widevine, set_widevine_log_level,
    start_widevine_helper, widevine_needs_licence, widevine_waits_for_clock,
};
