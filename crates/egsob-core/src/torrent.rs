// SPDX-License-Identifier: GPL-3.0-only
//! Torrents through the torrent engine (Chat Master D-417…D-421). One plays at a time: it
//! stops, and its memory is freed, when the player stops or loads anything else (D-419). The
//! engine starts with the first torrent, with the limits in the settings.

#[cfg(test)]
mod tests;

use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use egsob_torrent::{Engine, EngineConfig, TorrentRequest, TorrentStream};

use crate::live::Stream;
use crate::tools::STATE_DIR;
use crate::{CoreError, Store, log};

/// The setting with the most memory for pieces, in MiB (D-418).
pub const CACHE_SETTING: &str = "torrent.cache_mb";

/// The setting with the most upload, in KiB a second (D-419).
pub const UPLOAD_SETTING: &str = "torrent.upload_kb";

/// D-418's default memory for pieces, in MiB.
pub const DEFAULT_CACHE_MB: u64 = 256;

/// D-419's default upload, in KiB a second.
pub const DEFAULT_UPLOAD_KB: u32 = 1024;

/// A torrent stream to play: a Stremio `infoHash` stream (D-420).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorrentSource {
    /// The info hash.
    pub info_hash: String,
    /// The file that plays; the largest when `None`.
    pub file_index: Option<usize>,
    /// Tracker URLs besides the DHT.
    pub trackers: Vec<String>,
}

/// The engine, with the limits it started with, and the torrent that plays.
struct Torrents {
    engine: Option<(EngineConfig, Arc<Engine>)>,
    playing: Option<(Arc<Engine>, TorrentStream)>,
}

static TORRENTS: Mutex<Torrents> = Mutex::new(Torrents {
    engine: None,
    playing: None,
});

fn torrents() -> MutexGuard<'static, Torrents> {
    TORRENTS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The engine's limits from `cache_mb` and `upload_kb` (the settings' text), with the
/// defaults for a setting that is not there or not a number.
#[must_use]
pub fn config(cache_mb: Option<&str>, upload_kb: Option<&str>) -> EngineConfig {
    let cache_mb = cache_mb
        .and_then(|text| text.parse().ok())
        .unwrap_or(DEFAULT_CACHE_MB);
    let upload_kb = upload_kb
        .and_then(|text| text.parse().ok())
        .unwrap_or(DEFAULT_UPLOAD_KB);
    EngineConfig {
        cache_bytes: cache_mb.saturating_mul(1024 * 1024),
        upload_bytes_per_second: upload_kb.saturating_mul(1024),
    }
}

/// The limits in the box's settings.
fn stored_config() -> EngineConfig {
    let store = Store::open_in(Path::new(STATE_DIR)).ok();
    let read = |key| {
        store
            .as_ref()
            .and_then(|store| store.setting(key).ok().flatten())
    };
    config(
        read(CACHE_SETTING).as_deref(),
        read(UPLOAD_SETTING).as_deref(),
    )
}

/// The engine for `config`: the running one, or a new one when the limits changed.
fn engine(config: EngineConfig) -> Result<Arc<Engine>, CoreError> {
    if let Some((started, engine)) = &torrents().engine
        && *started == config
    {
        return Ok(engine.clone());
    }
    let engine =
        Arc::new(Engine::start(&std::env::temp_dir(), config).map_err(CoreError::service)?);
    torrents().engine = Some((config, engine.clone()));
    Ok(engine)
}

/// Opens `source` and gives the stream the player reads; the torrent that played ends. When
/// nobody waits for it any more (`wanted` is gone), the new torrent ends at once.
pub(crate) fn open(source: &TorrentSource, wanted: &Weak<()>) -> Result<Stream, CoreError> {
    release_unless(None);
    let engine = engine(stored_config())?;
    let request = TorrentRequest {
        info_hash: source.info_hash.clone(),
        file_index: source.file_index,
        trackers: source.trackers.clone(),
        peers: Vec::new(),
    };
    let stream = engine.play(&request).map_err(CoreError::service)?;
    if wanted.upgrade().is_none() {
        engine.stop(stream);
        return Err(CoreError::message("torrent: no longer wanted"));
    }
    log::info(&format!("torrent: {} ready", stream.name()));
    let video = stream.url.clone();
    let ended = torrents().playing.replace((engine, stream));
    if let Some((engine, stream)) = ended {
        engine.stop(stream);
    }
    Ok(Stream { video, audio: None })
}

/// Ends the torrent that plays, unless the player now plays `url`, its address.
pub(crate) fn release_unless(url: Option<&str>) {
    let mut torrents = torrents();
    let keep =
        (torrents.playing.as_ref()).is_some_and(|(_, stream)| Some(stream.url.as_str()) == url);
    let ended = if keep { None } else { torrents.playing.take() };
    drop(torrents);
    if let Some((engine, stream)) = ended {
        engine.stop(stream);
    }
}
