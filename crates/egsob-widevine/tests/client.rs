// SPDX-License-Identifier: GPL-3.0-only
//! The client, with shell scripts in place of the helper.

use std::process::Command;
use std::thread;
use std::time::Duration;

use egsob_widevine::WidevineError;
use egsob_widevine::client::{Client, LocalStreams};

const TIME: Duration = Duration::from_secs(5);

/// Runs `script` as the helper and asks it to play.
fn play(script: &str, licence: &str, time: Duration) -> Result<LocalStreams, WidevineError> {
    Client::start(Command::new("sh").args(["-c", script]))?.play("https://a/m.mpd", licence, time)
}

#[test]
fn the_streams_of_the_answer_are_returned() {
    let script = r"read -r command; printf 'streams\tvideo\taudio\n'";
    let streams = play(script, "https://a/l", TIME).unwrap();
    assert_eq!((&*streams.video, &*streams.audio), ("video", "audio"));
}

#[test]
fn the_command_names_the_manifest_and_the_licence_server() {
    let script = r#"read -r command; printf 'error\t%s\n' "$(echo "$command" | tr '\t' ' ')""#;
    let error = play(script, "https://a/l", TIME).unwrap_err();
    assert_eq!(error.to_string(), "play https://a/m.mpd https://a/l");
}

#[test]
fn a_refused_stream_gives_the_reason() {
    let script = r"read -r command; printf 'error\tlicence: no\n'";
    let error = play(script, "https://a/l", TIME).unwrap_err();
    assert!(matches!(&error, WidevineError::Refused(_)));
    assert_eq!(error.to_string(), "licence: no");
}

#[test]
fn a_helper_that_stops_or_hangs_is_an_error() {
    let error = play("read -r command", "https://a/l", TIME).unwrap_err();
    assert_eq!(error.to_string(), "the Widevine helper failed (it stopped)");
    let hangs = play("exec sleep 60", "https://a/l", Duration::from_millis(50));
    assert_eq!(
        hangs.unwrap_err().to_string(),
        "the Widevine helper failed (it does not answer)"
    );
    assert!(Client::start(&mut Command::new("/nonexistent/helper")).is_err());
}

#[test]
fn a_url_cannot_hold_a_second_command() {
    let error = play("cat", "https://a/l\nplay", TIME).unwrap_err();
    assert_eq!(error.to_string(), "not a URL");
}

#[test]
fn a_helper_that_ended_does_not_run() {
    let start = |script| Client::start(Command::new("sh").args(["-c", script])).unwrap();
    assert!(start("exec sleep 60").is_running());
    let mut ended = start("exit 0");
    let gone = (0..500).any(|_| {
        thread::sleep(Duration::from_millis(10));
        !ended.is_running()
    });
    assert!(gone);
}

#[test]
fn the_level_is_sent_without_an_answer() {
    let script =
        r#"read -r level; read -r command; printf 'error\t%s\n' "$(echo "$level" | tr '\t' ' ')""#;
    let mut client = Client::start(Command::new("sh").args(["-c", script])).unwrap();
    client.set_log_level("debug").unwrap();
    let error = client
        .play("https://a/m.mpd", "https://a/l", TIME)
        .unwrap_err();
    assert_eq!(error.to_string(), "level debug");
    assert!(client.set_log_level("de bug").is_err());
    assert!(client.set_log_level("").is_err());
}
