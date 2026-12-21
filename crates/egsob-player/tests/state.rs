// SPDX-License-Identifier: GPL-3.0-only
//! Time, duration, pause state and track list against real libmpv (headless), with and
//! without a separate audio stream.

mod common;

use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;

use egsob_player::{PlayerEvent, Track, TrackKind};

const MIB: i64 = 1 << 20;

/// Serves one endless raw video without a length, as a live stream; returns its URL.
fn serve_live() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let port = listener.local_addr().map_or(0, |address| address.port());
    thread::spawn(move || {
        for mut connection in listener.incoming().flatten() {
            // Each connection has its own thread, since mpv may open more than one.
            thread::spawn(move || {
                let request = BufReader::new(&connection).lines();
                let lines = request.map_while(Result::ok);
                lines.take_while(|line| !line.is_empty()).for_each(drop);
                let head = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n\
                    YUV4MPEG2 W64 H48 F25:1 Ip A1:1 C420jpeg\n";
                let frame = [&b"FRAME\n"[..], &[128; 64 * 48 * 3 / 2]].concat();
                let mut sent = connection.write_all(head);
                // Until the player closes the connection.
                while sent.is_ok() {
                    sent = connection.write_all(&frame);
                }
            });
        }
    });
    format!("http://127.0.0.1:{port}/live.y4m")
}

#[test]
fn nothing_loaded_has_no_time_duration_or_tracks() {
    let player = common::headless();
    assert_eq!(player.time_pos(), None);
    assert_eq!(player.duration(), None);
    assert_eq!(player.tracks().unwrap(), Vec::<Track>::new());
}

#[test]
fn reports_time_and_duration_of_a_video() {
    let player = common::headless();
    player.load(common::TEST_VIDEO).unwrap();
    let duration = common::wait_for(|| player.duration());
    assert!(duration > 0.0, "duration {duration}");
    assert!(duration <= 10.0, "duration {duration}");
    let position = common::wait_for(|| player.time_pos());
    assert!((0.0..=10.0).contains(&position), "position {position}");
}

#[test]
fn reports_the_pause_state() {
    let player = common::headless();
    player.load(common::TEST_VIDEO).unwrap();
    assert!(!player.is_paused().unwrap());
    player.set_pause(true).unwrap();
    assert!(player.is_paused().unwrap());
}

#[test]
fn lists_the_audio_track_and_skips_video() {
    let player = common::headless();
    player.load(common::TEST_AUDIO).unwrap();
    let tracks = common::wait_for(|| player.tracks().ok().filter(|list| !list.is_empty()));
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].kind, TrackKind::Audio);
    assert!(tracks[0].selected);

    player.load(common::TEST_VIDEO).unwrap();
    let tracks = common::wait_for(|| player.tracks().ok().filter(Vec::is_empty));
    assert_eq!(tracks, Vec::<Track>::new());
}

#[test]
fn plays_a_separate_audio_stream_as_an_audio_track() {
    let player = common::headless();
    player
        .load_with_audio(common::TEST_VIDEO, Some(common::TEST_AUDIO))
        .unwrap();
    let tracks = common::wait_for(|| player.tracks().ok().filter(|list| !list.is_empty()));
    assert_eq!(tracks.len(), 1);
    assert_eq!(tracks[0].kind, TrackKind::Audio);
    assert!(tracks[0].selected);
}

#[test]
fn a_new_item_drops_the_previous_audio_stream() {
    let player = common::headless();
    player
        .load_with_audio(common::TEST_VIDEO, Some(common::TEST_AUDIO))
        .unwrap();
    let tracks = common::wait_for(|| player.tracks().ok().filter(|list| !list.is_empty()));
    assert_eq!(tracks.len(), 1);

    player.load(common::TEST_VIDEO).unwrap();
    let tracks = common::wait_for(|| player.tracks().ok().filter(Vec::is_empty));
    assert_eq!(tracks, Vec::<Track>::new());
}

#[test]
fn a_seekable_video_is_not_live() {
    let player = common::headless();
    assert!(!player.is_live());
    player.load(common::TEST_VIDEO).unwrap();
    let duration = common::wait_for(|| player.duration());
    assert!(duration > 0.0, "duration {duration}");
    assert!(!player.is_live());
}

#[test]
fn a_live_stream_has_small_buffers_and_the_film_after_it_large_ones() {
    let player = common::headless();
    player.load(&serve_live()).unwrap();
    let event = common::wait_for(|| player.next_event());
    assert!(matches!(event, PlayerEvent::Started), "{event:?}");
    assert!(player.is_live());
    assert_eq!(player.buffers(), Some([32 * MIB, 8 * MIB]));

    player.load(common::TEST_VIDEO).unwrap();
    let event = common::wait_for(|| player.next_event());
    assert!(matches!(event, PlayerEvent::Started), "{event:?}");
    assert!(!player.is_live());
    assert_eq!(player.buffers(), Some([150 * MIB, 50 * MIB]));
}

/// Serves one raw video that sends `frames` frames, then nothing more without closing.
fn serve_stalling(frames: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|e| panic!("{e}"));
    let port = listener.local_addr().map_or(0, |address| address.port());
    thread::spawn(move || {
        for mut connection in listener.incoming().flatten() {
            thread::spawn(move || {
                let request = BufReader::new(&connection).lines();
                let lines = request.map_while(Result::ok);
                lines.take_while(|line| !line.is_empty()).for_each(drop);
                let head = b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n\
                    YUV4MPEG2 W64 H48 F25:1 Ip A1:1 C420jpeg\n";
                let frame = [&b"FRAME\n"[..], &[128; 64 * 48 * 3 / 2]].concat();
                let _ = connection.write_all(head);
                for _ in 0..frames {
                    let _ = connection.write_all(&frame);
                }
                // Holds the connection open, sending nothing, until the test ends.
                thread::sleep(std::time::Duration::from_secs(60));
            });
        }
    });
    format!("http://127.0.0.1:{port}/stall.y4m")
}

#[test]
fn nothing_loaded_is_not_buffering() {
    assert_eq!(common::headless().buffering(), None);
}

#[test]
fn a_stream_that_stops_sending_is_buffering() {
    let player = common::headless();
    player.load(&serve_stalling(25)).unwrap();
    let () = common::wait_for(|| {
        matches!(player.next_event(), Some(PlayerEvent::Started)).then_some(())
    });
    let percent = common::wait_for(|| player.buffering());
    assert!(percent <= 100);
}
