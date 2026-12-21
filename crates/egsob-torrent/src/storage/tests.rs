// SPDX-License-Identifier: GPL-3.0-only

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use librqbit::storage::{TorrentStorage, is_piece_dropped};

use super::Memory;

/// Pieces of 4 bytes, at most `pieces` of them; one file at 0.
fn memory(pieces: u64) -> Memory {
    Memory::new(pieces * 4, 4, vec![0])
}

#[test]
fn what_is_written_is_read_back_across_pieces() {
    let memory = memory(8);
    memory.pwrite_all(0, 2, b"abcdefghij").unwrap();
    let mut buf = [0; 10];
    memory.pread_exact(0, 2, &mut buf).unwrap();
    assert_eq!(&buf, b"abcdefghij");
    assert_eq!(memory.held(), 3);
}

#[test]
fn a_file_later_in_the_torrent_is_read_at_its_offset() {
    let memory = Memory::new(64, 4, vec![0, 6]);
    memory.pwrite_all(0, 0, b"012345").unwrap();
    memory.pwrite_all(1, 0, b"abcd").unwrap();
    let mut buf = [0; 6];
    memory.pread_exact(0, 4, &mut buf[..2]).unwrap();
    memory.pread_exact(1, 0, &mut buf[2..]).unwrap();
    assert_eq!(&buf, b"45abcd");
}

#[test]
fn the_piece_used_longest_ago_is_dropped_past_the_limit() {
    let memory = memory(4);
    for piece in 0..4 {
        memory.pwrite_all(0, piece * 4, b"xxxx").unwrap();
    }
    // Piece 0 is read, so piece 1 is now the one used longest ago.
    memory.pread_exact(0, 0, &mut [0; 4]).unwrap();
    memory.pwrite_all(0, 16, b"yyyy").unwrap();

    assert_eq!(memory.held(), 4);
    memory.pread_exact(0, 0, &mut [0; 4]).unwrap();
    let error = memory.pread_exact(0, 4, &mut [0; 4]).unwrap_err();
    assert!(is_piece_dropped(&error));
}

#[test]
fn a_piece_never_written_reads_as_dropped() {
    let error = memory(4).pread_exact(0, 0, &mut [0; 1]).unwrap_err();
    assert!(is_piece_dropped(&error));
}

#[test]
fn at_least_four_pieces_are_kept_whatever_the_limit() {
    let memory = Memory::new(1, 4, vec![0]);
    memory.pwrite_all(0, 0, &[7; 20]).unwrap();
    assert_eq!(memory.held(), 4);
}

#[test]
fn a_file_that_does_not_exist_is_an_error() {
    assert!(memory(4).pwrite_all(3, 0, b"x").is_err());
}

#[test]
fn take_moves_the_pieces_to_the_new_storage() {
    let memory = memory(4);
    memory.pwrite_all(0, 0, b"abcd").unwrap();
    let moved = memory.take().unwrap();
    let mut buf = [0; 4];
    moved.pread_exact(0, 0, &mut buf).unwrap();
    assert_eq!(&buf, b"abcd");
    assert_eq!(memory.held(), 0);
}

#[test]
fn the_bytes_held_are_counted_until_the_storage_goes() {
    let used = Arc::new(AtomicU64::new(0));
    let memory = Memory::sharing(8, 4, vec![0], Arc::clone(&used));
    memory.pwrite_all(0, 0, b"abcdef").unwrap();
    assert_eq!(used.load(Ordering::Relaxed), 8);
    // Past the limit (at least four pieces), the oldest are dropped and no longer count.
    memory.pwrite_all(0, 6, b"ghijklmnopqrst").unwrap();
    assert_eq!(used.load(Ordering::Relaxed), 16);
    drop(memory);
    assert_eq!(used.load(Ordering::Relaxed), 0);
}
