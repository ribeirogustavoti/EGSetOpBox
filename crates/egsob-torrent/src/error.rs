// SPDX-License-Identifier: GPL-3.0-only
//! What can go wrong with a torrent.

use std::fmt;

/// A failure to start the session or to open a torrent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TorrentError {
    /// The session or its threads did not start, or librqbit refused the torrent.
    Session(String),
    /// No peer gave the torrent's file list in time.
    NoPeers,
    /// The torrent has no file with this index.
    NoFile(usize),
    /// The local address for the player could not be opened.
    Server(String),
}

impl fmt::Display for TorrentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Session(message) => write!(f, "torrent: {message}"),
            Self::NoPeers => f.write_str("torrent: no peers"),
            Self::NoFile(index) => write!(f, "torrent: no file {index}"),
            Self::Server(message) => write!(f, "torrent: local address: {message}"),
        }
    }
}

impl std::error::Error for TorrentError {}
