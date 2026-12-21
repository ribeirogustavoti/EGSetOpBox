// SPDX-License-Identifier: GPL-3.0-only
//! The whole helper with a stand-in for Google's module (Chat Master D-356), which is built
//! here and has nothing of Google's.

#[path = "support/film.rs"]
mod film;
mod support;

use std::io::{self, BufRead, BufReader, PipeReader, PipeWriter, Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::Command;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use egsob_widevine::helper::run_with;

/// The levels of the `level` commands the helper was given.
static LEVELS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The helper's input and output. A process has one module, so the tests take turns.
static HELPER: LazyLock<Mutex<(PipeWriter, BufReader<PipeReader>)>> = LazyLock::new(|| {
    let module = Path::new(env!("CARGO_TARGET_TMPDIR")).join("libstand_in.so");
    let crate_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let built = Command::new("c++")
        .args(["-std=c++17", "-shared", "-fPIC", "-I"])
        .arg(crate_dir.join("vendor"))
        .arg(crate_dir.join("tests/support/stand_in.cc"))
        .arg("-o")
        .arg(&module)
        .status();
    assert!(built.is_ok_and(|status| status.success()));
    let (input, commands) = io::pipe().unwrap_or_else(|e| panic!("{e}"));
    let (answers, output) = io::pipe().unwrap_or_else(|e| panic!("{e}"));
    thread::spawn(move || {
        let on_level = |level: &str| {
            LEVELS
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(level.to_owned());
        };
        run_with(&module, BufReader::new(input), output, on_level).map_err(|e| panic!("{e}"))
    });
    Mutex::new((commands, BufReader::new(answers)))
});

/// Asks the helper to play the film of `server` with the licence at `licence`; its answer's
/// fields.
fn play(server: &str, licence: &str) -> Vec<String> {
    play_at(server, "/film.mpd", licence)
}

/// Like [`play`], for the manifest at `path`.
fn play_at(server: &str, path: &str, licence: &str) -> Vec<String> {
    let mut helper = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
    writeln!(helper.0, "play\t{server}{path}\t{server}{licence}").ok();
    let mut answer = String::new();
    helper.1.read_line(&mut answer).ok();
    answer.trim_end().split('\t').map(str::to_owned).collect()
}

/// What the local server sends for `url`, and whether the stream came to its end.
fn read(url: &str) -> (Vec<u8>, bool) {
    let (host, path) = (url.strip_prefix("http://"))
        .and_then(|rest| rest.split_once('/'))
        .unwrap_or_default();
    let mut bytes = Vec::new();
    if let Ok(mut connection) = TcpStream::connect(host) {
        write!(connection, "GET /{path} HTTP/1.1\r\n\r\n").ok();
        connection.read_to_end(&mut bytes).ok();
    }
    let ended = bytes.ends_with(b"\r\n0\r\n\r\n");
    (bytes, ended)
}

/// Whether the live stream at `url` sends `text`; a live stream has no end to wait for.
fn sends(url: &str, text: &[u8]) -> bool {
    let (host, path) = (url.strip_prefix("http://"))
        .and_then(|rest| rest.split_once('/'))
        .unwrap_or_default();
    let mut connection = TcpStream::connect(host).unwrap_or_else(|e| panic!("{e}"));
    (connection.set_read_timeout(Some(Duration::from_secs(10)))).ok();
    write!(connection, "GET /{path} HTTP/1.1\r\n\r\n").ok();
    let (mut bytes, mut part) = (Vec::new(), [0; 4096]);
    while !has(&bytes, text) {
        match connection.read(&mut part) {
            Ok(read) if read > 0 => bytes.extend_from_slice(&part[..read]),
            _ => return false,
        }
    }
    true
}

fn has(data: &[u8], text: &[u8]) -> bool {
    data.windows(text.len()).any(|window| window == text)
}

/// A frame of `size` bytes that the stand-in has no key for.
fn refused(size: usize) -> Vec<u8> {
    vec![0xee; size]
}

/// One test for everything: opening a stream ends the one before, so tests cannot overlap.
#[test]
fn the_helper_plays_protected_films() {
    // "film!" is clear, and "gsnl" is "from" with the lowest bit of each byte flipped.
    let frame = || b"film!gsnl".to_vec();
    let good = film::serve(&[frame(), refused(512)], &[frame()]);

    let first = play(&good, "/yes");
    assert_eq!(first[0], "streams", "{first:?}");
    let (video, ended) = read(&first[1]);
    assert!(ended && has(&video, b"film!from"));
    // The small refused frame became filler data of the same size (D-354).
    let filler = [&[0, 0, 1, 0xfc, 12][..], &[0xff; 506], &[0x80]].concat();
    assert!(has(&video, &filler) && !has(&video, &[0xee; 8]));
    let (audio, ended) = read(&first[2]);
    assert!(ended && has(&audio, b"film!from"));

    // The stand-in takes two sessions, so this works only when the first two were closed.
    let second = play(&good, "/yes");
    assert_eq!(second[0], "streams", "{second:?}");
    assert!(read(&first[1]).0.starts_with(b"HTTP/1.1 404 "));

    assert_eq!(
        play(&good, "/no"),
        [
            "error",
            "the channel's licence was not given (bad licence (7))"
        ]
    );
    assert_eq!(play(&good, "/yes")[0], "streams");

    let live = play_at(&good, "/live.mpd", "/yes");
    assert_eq!(live[0], "streams", "{live:?}");
    assert!(sends(&live[1], b"film!from") && sends(&live[2], b"film!from"));

    let large = film::serve(&[frame(), refused(513)], &[frame(), refused(40)]);
    let streams = play(&large, "/yes");
    for url in &streams[1..] {
        let (sent, ended) = read(url);
        assert!(!ended && !has(&sent, b"film!from"), "{url}");
    }
}

#[test]
fn the_helper_takes_the_log_level_and_goes_on() {
    {
        let mut helper = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
        writeln!(helper.0, "level\tdebug").ok();
    }
    let answer = play_at("http://127.0.0.1:9", "/none.mpd", "/licence");
    assert_eq!(answer.first().map(String::as_str), Some("error"));
    let levels = LEVELS.lock().unwrap_or_else(PoisonError::into_inner);
    assert_eq!(*levels, ["debug"]);
}
