// SPDX-License-Identifier: GPL-3.0-only
//! The torrent session: opens one file of a torrent, by its info hash, with its pieces in
//! memory (Chat Master D-417…D-420). Nothing is written to disk: no session state, no DHT
//! state, no pieces.

#[cfg(test)]
mod tests;

use std::net::SocketAddr;
use std::num::NonZeroU32;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use librqbit::limits::LimitsConfig;
use librqbit::storage::StorageFactoryExt;
use librqbit::{
    AddTorrent, AddTorrentOptions, AddTorrentResponse, DhtSessionConfig, ListOnlyResponse,
    ManagedTorrent, Session, SessionOptions, api::TorrentIdOrHash,
};
use tokio::runtime::Runtime;

use crate::{MemoryFactory, TorrentError};

/// Longest wait for a torrent's file list from its peers.
const METADATA_TIME: Duration = Duration::from_secs(60);

/// What the engine may use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EngineConfig {
    /// The most bytes of pieces kept in memory (D-418).
    pub cache_bytes: u64,
    /// The most bytes a second sent to peers (D-419).
    pub upload_bytes_per_second: u32,
}

/// A torrent to open: a Stremio `infoHash` stream (D-420).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorrentRequest {
    /// The info hash, 40 hex digits.
    pub info_hash: String,
    /// The file to play; the largest file when `None`.
    pub file_index: Option<usize>,
    /// Tracker URLs besides the DHT.
    pub trackers: Vec<String>,
    /// Peers known besides the DHT and the trackers.
    pub peers: Vec<SocketAddr>,
}

/// The torrent session and the threads it runs on.
pub struct Engine {
    runtime: Runtime,
    session: Arc<Session>,
    cache_bytes: u64,
    memory: MemoryFactory,
}

/// A file of a torrent being downloaded; [`Engine::close`] stops it and frees its memory.
pub struct Opened {
    pub(crate) handle: Arc<ManagedTorrent>,
    pub(crate) file: usize,
    /// The file's name.
    pub name: String,
    /// The file's size in bytes.
    pub length: u64,
}

impl Engine {
    /// Starts the session with `config`; `dir` is where librqbit would put files, unused.
    ///
    /// # Errors
    ///
    /// When the threads or the session cannot start.
    pub fn start(dir: &Path, config: EngineConfig) -> Result<Self, TorrentError> {
        let runtime = (tokio::runtime::Builder::new_multi_thread())
            .worker_threads(2)
            .enable_all()
            .build()
            .map_err(|error| TorrentError::Session(error.to_string()))?;
        let memory = MemoryFactory::new(config.cache_bytes);
        let options = SessionOptions {
            dht: Some(DhtSessionConfig {
                persistence: None,
                ..DhtSessionConfig::default()
            }),
            fastresume: false,
            persistence: None,
            ratelimits: LimitsConfig {
                upload_bps: NonZeroU32::new(config.upload_bytes_per_second),
                download_bps: None,
            },
            default_storage_factory: Some(memory.clone().boxed()),
            ..SessionOptions::default()
        };
        let session = runtime
            .block_on(Session::new_with_opts(dir.to_owned(), options))
            .map_err(|error| TorrentError::Session(format!("{error:#}")))?;
        Ok(Self {
            runtime,
            session,
            cache_bytes: config.cache_bytes,
            memory,
        })
    }

    /// The most bytes of pieces kept in memory.
    #[must_use]
    pub fn cache_bytes(&self) -> u64 {
        self.cache_bytes
    }

    /// The bytes of pieces held in memory now.
    #[must_use]
    pub fn cache_in_use(&self) -> u64 {
        self.memory.in_use()
    }

    pub(crate) fn runtime(&self) -> &Runtime {
        &self.runtime
    }

    /// Opens `request`'s file: reads the torrent's file list from its peers, then starts
    /// downloading that file only. Blocks until the file list is known.
    ///
    /// # Errors
    ///
    /// When the file list does not come within 60 s, or the file is not in the torrent.
    pub fn open(&self, request: &TorrentRequest) -> Result<Opened, TorrentError> {
        self.runtime.block_on(self.open_async(request))
    }

    async fn open_async(&self, request: &TorrentRequest) -> Result<Opened, TorrentError> {
        let list = AddTorrentOptions {
            list_only: true,
            initial_peers: Some(request.peers.clone()),
            ..AddTorrentOptions::default()
        };
        let magnet = magnet(request);
        let listed = tokio::time::timeout(
            METADATA_TIME,
            self.session
                .add_torrent(AddTorrent::from_url(&magnet), Some(list)),
        );
        let listed = match listed.await {
            Err(_) => return Err(TorrentError::NoPeers),
            Ok(result) => result.map_err(|error| TorrentError::Session(format!("{error:#}")))?,
        };
        let AddTorrentResponse::ListOnly(listed) = listed else {
            return Err(TorrentError::Session("no file list".to_owned()));
        };
        let (file, name, length) = pick_file(&listed, request.file_index)?;
        let options = AddTorrentOptions {
            only_files: Some(vec![file]),
            initial_peers: Some(listed.seen_peers.clone()),
            trackers: Some(request.trackers.clone()),
            ..AddTorrentOptions::default()
        };
        let added = self.session.add_torrent(
            AddTorrent::TorrentFileBytes(listed.torrent_bytes.clone()),
            Some(options),
        );
        let added = added
            .await
            .map_err(|error| TorrentError::Session(format!("{error:#}")))?;
        let handle = added.into_handle().ok_or(TorrentError::NoPeers)?;
        Ok(Opened {
            handle,
            file,
            name,
            length,
        })
    }

    /// Stops `opened`: its peers are left and its pieces freed (D-419).
    pub fn close(&self, opened: Opened) {
        let id = TorrentIdOrHash::Id(opened.handle.id());
        drop(opened);
        let _ = self.runtime.block_on(self.session.delete(id, false));
    }
}

/// The magnet link of `request`.
fn magnet(request: &TorrentRequest) -> String {
    let trackers = (request.trackers.iter()).map(|tracker| format!("&tr={tracker}"));
    format!(
        "magnet:?xt=urn:btih:{}{}",
        request.info_hash,
        trackers.collect::<String>()
    )
}

/// The file of `listed` to play: `wanted`, or the largest file; with its name and size.
fn pick_file(
    listed: &ListOnlyResponse,
    wanted: Option<usize>,
) -> Result<(usize, String, u64), TorrentError> {
    let files: Vec<(String, u64)> = (listed.info.iter_file_details())
        .map(|file| (file.filename.to_string(), file.len))
        .collect();
    let index = pick(&files, wanted).ok_or(TorrentError::NoFile(wanted.unwrap_or_default()))?;
    let (name, length) = files[index].clone();
    Ok((index, name, length))
}

/// The index in `files` (name, size) of `wanted` when there is such a file, else of the
/// largest file when `wanted` is `None`.
pub(crate) fn pick(files: &[(String, u64)], wanted: Option<usize>) -> Option<usize> {
    match wanted {
        Some(index) => (index < files.len()).then_some(index),
        None => (0..files.len()).max_by_key(|index| files[*index].1),
    }
}
