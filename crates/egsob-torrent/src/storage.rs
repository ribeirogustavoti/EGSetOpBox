// SPDX-License-Identifier: GPL-3.0-only
//! Where a torrent's pieces are kept: in memory only, up to a limit (Chat Master D-418).
//! When a new piece would pass the limit, the piece used longest ago is dropped; reading it
//! later gives librqbit's `PieceDropped`, so it is downloaded again. The bytes held by all
//! the storages of a factory are counted, for the journal (D-436).

#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use anyhow::Context;
use librqbit::storage::{
    BoxStorageFactory, PieceDropped, StorageFactory, StorageFactoryExt, TorrentStorage,
};
use librqbit::{ManagedTorrentShared, TorrentMetadata};

/// The fewest pieces kept, whatever the limit.
const MIN_PIECES: usize = 4;

/// Makes a [`Memory`] storage for each torrent, with the same limit.
#[derive(Debug, Clone)]
pub struct MemoryFactory {
    limit: u64,
    used: Arc<AtomicU64>,
}

impl MemoryFactory {
    /// Storages that keep at most `limit` bytes of pieces (at least four pieces).
    #[must_use]
    pub fn new(limit: u64) -> Self {
        Self {
            limit,
            used: Arc::default(),
        }
    }

    /// The bytes of pieces its storages hold now.
    #[must_use]
    pub fn in_use(&self) -> u64 {
        self.used.load(Ordering::Relaxed)
    }
}

impl StorageFactory for MemoryFactory {
    type Storage = Memory;

    fn create(
        &self,
        _: &ManagedTorrentShared,
        metadata: &TorrentMetadata,
    ) -> anyhow::Result<Memory> {
        let offsets = (metadata.file_infos.iter()).map(|file| file.offset_in_torrent);
        let piece_length = metadata.lengths().default_piece_length();
        let used = Arc::clone(&self.used);
        Ok(Memory::sharing(
            self.limit,
            piece_length,
            offsets.collect(),
            used,
        ))
    }

    fn clone_box(&self) -> BoxStorageFactory {
        self.clone().boxed()
    }
}

/// A torrent's pieces in memory.
pub struct Memory {
    piece_length: u64,
    max_pieces: usize,
    offsets: Vec<u64>,
    pieces: Mutex<Pieces>,
    /// The bytes held, added to those of the factory's other storages.
    used: Arc<AtomicU64>,
}

/// The pieces held, each with when it was last used.
#[derive(Default)]
struct Pieces {
    held: HashMap<u64, (Box<[u8]>, u64)>,
    clock: u64,
}

impl Pieces {
    /// Piece `index`, now the latest used, if it is held.
    fn get(&mut self, index: u64) -> Option<&mut [u8]> {
        self.clock += 1;
        let clock = self.clock;
        let (bytes, used) = self.held.get_mut(&index)?;
        *used = clock;
        Some(bytes)
    }

    /// Drops the pieces used longest ago until at most `max` are held; how many it dropped.
    fn trim(&mut self, max: usize) -> u64 {
        let before = self.held.len();
        while self.held.len() > max {
            let oldest = self.held.iter().min_by_key(|(_, (_, used))| *used);
            let Some(index) = oldest.map(|(index, _)| *index) else {
                break;
            };
            self.held.remove(&index);
        }
        (before - self.held.len()) as u64
    }
}

impl Memory {
    /// A storage of at most `limit` bytes of pieces of `piece_length` bytes, for files that
    /// start at `offsets` in the torrent.
    #[must_use]
    pub fn new(limit: u64, piece_length: u32, offsets: Vec<u64>) -> Self {
        Self::sharing(limit, piece_length, offsets, Arc::default())
    }

    /// Like [`Memory::new`], counting the bytes it holds in `used`.
    pub(crate) fn sharing(
        limit: u64,
        piece_length: u32,
        offsets: Vec<u64>,
        used: Arc<AtomicU64>,
    ) -> Self {
        let piece_length = u64::from(piece_length).max(1);
        let fit = usize::try_from(limit / piece_length).unwrap_or(usize::MAX);
        Self {
            piece_length,
            max_pieces: fit.max(MIN_PIECES),
            offsets,
            pieces: Mutex::new(Pieces::default()),
            used,
        }
    }

    /// How many pieces are held.
    #[must_use]
    pub fn held(&self) -> usize {
        self.lock().held.len()
    }

    fn lock(&self) -> MutexGuard<'_, Pieces> {
        self.pieces.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The pieces that `len` bytes at `offset` in file `file_id` touch: for each, its index,
    /// the start in the piece and the range in the caller's buffer.
    fn spans(
        &self,
        file_id: usize,
        offset: u64,
        len: usize,
    ) -> anyhow::Result<Vec<(u64, usize, std::ops::Range<usize>)>> {
        let start = self.offsets.get(file_id).context("no such file")? + offset;
        let mut spans = Vec::new();
        let mut done = 0;
        while done < len {
            let at = start + done as u64;
            let in_piece = usize::try_from(at % self.piece_length)?;
            let room = usize::try_from(self.piece_length)? - in_piece;
            let take = room.min(len - done);
            spans.push((at / self.piece_length, in_piece, done..done + take));
            done += take;
        }
        Ok(spans)
    }
}

impl TorrentStorage for Memory {
    fn init(&mut self, _: &ManagedTorrentShared, _: &TorrentMetadata) -> anyhow::Result<()> {
        Ok(())
    }

    fn pread_exact(&self, file_id: usize, offset: u64, buf: &mut [u8]) -> anyhow::Result<()> {
        let spans = self.spans(file_id, offset, buf.len())?;
        let mut pieces = self.lock();
        for (index, at, range) in spans {
            let piece = pieces.get(index).ok_or(PieceDropped)?;
            let len = range.len();
            buf[range].copy_from_slice(&piece[at..at + len]);
        }
        Ok(())
    }

    fn pwrite_all(&self, file_id: usize, offset: u64, buf: &[u8]) -> anyhow::Result<()> {
        let spans = self.spans(file_id, offset, buf.len())?;
        let length = usize::try_from(self.piece_length)?;
        let mut pieces = self.lock();
        for (index, at, range) in spans {
            if pieces.get(index).is_none() {
                pieces.held.insert(index, (vec![0; length].into(), 0));
                self.used.fetch_add(self.piece_length, Ordering::Relaxed);
            }
            let piece = pieces.get(index).context("piece just added")?;
            let len = range.len();
            piece[at..at + len].copy_from_slice(&buf[range]);
        }
        let dropped = pieces.trim(self.max_pieces);
        self.used
            .fetch_sub(dropped * self.piece_length, Ordering::Relaxed);
        Ok(())
    }

    fn remove_file(&self, _: usize, _: &Path) -> anyhow::Result<()> {
        Ok(())
    }

    fn remove_directory_if_empty(&self, _: &Path) -> anyhow::Result<()> {
        Ok(())
    }

    fn ensure_file_length(&self, _: usize, _: u64) -> anyhow::Result<()> {
        Ok(())
    }

    fn take(&self) -> anyhow::Result<Box<dyn TorrentStorage>> {
        let pieces = std::mem::take(&mut *self.lock());
        Ok(Box::new(Self {
            piece_length: self.piece_length,
            max_pieces: self.max_pieces,
            offsets: self.offsets.clone(),
            pieces: Mutex::new(pieces),
            used: Arc::clone(&self.used),
        }))
    }
}

impl Drop for Memory {
    /// Its pieces are freed: they no longer count.
    fn drop(&mut self) {
        let held = self.held() as u64;
        self.used
            .fetch_sub(held * self.piece_length, Ordering::Relaxed);
    }
}
