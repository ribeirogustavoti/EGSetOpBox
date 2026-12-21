// SPDX-License-Identifier: GPL-3.0-only
//! A protected channel that the viewer has left (Chat Master D-410), and the helper after a
//! jump of the box's clock (D-415), and its log level (D-434), without Google's module.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use egsob_widevine::client::Client;

use super::{HELPER, Moment, Running, WidevineStream, give_level, keep_or_start, open};

#[test]
fn a_channel_that_nobody_waits_for_is_not_opened() {
    let stream = WidevineStream {
        manifest: "https://a/m.mpd".to_owned(),
        licence: "https://a/licence".to_owned(),
    };
    // Any file that is there: it is not loaded.
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let wanted = Arc::new(());
    let seen = Arc::downgrade(&wanted);
    drop(wanted);
    let error = open(&module, &stream, &seen).unwrap_err();
    // This reason comes before a helper is looked for or started.
    assert_eq!(error.to_string(), "the channel is no longer wanted");
    let helper = HELPER.lock().unwrap_or_else(PoisonError::into_inner);
    assert!(helper.is_none(), "no helper was started");
}

/// Whether `keep_or_start` keeps a helper that started at `started`. The kept one is a script
/// that answers; a new one is this test program, which does not.
fn is_kept(started: Moment) -> bool {
    let module = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let script = r"read -r command; printf 'streams\tvideo\taudio\n'; exec sleep 60";
    let helper = Running {
        client: Client::start(Command::new("sh").args(["-c", script])).unwrap(),
        module: fs::metadata(&module).and_then(|file| file.modified()).ok(),
        started,
        level: None,
    };
    let mut running = keep_or_start(Some(helper), &module).unwrap();
    let time = Duration::from_secs(10);
    (running.client)
        .play("https://a/m.mpd", "https://a/licence", time)
        .is_ok()
}

#[test]
fn a_helper_is_replaced_only_after_a_clock_jump() {
    let jump = Duration::from_hours(24 * 60);
    let now = Moment::now();
    assert!(is_kept(now), "no jump");
    let clock = now.clock - jump;
    assert!(!is_kept(Moment { clock, ..now }), "a jump forwards");
    let clock = now.clock + jump;
    assert!(!is_kept(Moment { clock, ..now }), "a jump backwards");
}

#[test]
fn passing_time_and_small_corrections_are_no_jump() {
    let start = Moment::now();
    let day = Duration::from_hours(24);
    let later = Moment {
        clock: start.clock + day,
        steady: start.steady + day,
    };
    assert!(!start.jumped(later), "a day");
    for (seconds, jumped) in [(5, false), (6, true)] {
        let correction = Duration::from_secs(seconds);
        let clock = later.clock + correction;
        let forwards = Moment { clock, ..later };
        assert_eq!(start.jumped(forwards), jumped, "{seconds} s forwards");
        let clock = later.clock - correction;
        let backwards = Moment { clock, ..later };
        assert_eq!(start.jumped(backwards), jumped, "{seconds} s backwards");
    }
}

#[test]
fn a_helper_gets_each_new_level_once() {
    // It answers the next play with the levels it was given.
    let script =
        r#"read -r a; read -r b; read -r c; printf 'error\t%s\n' "$(echo $a $b $c | tr '\t' ' ')""#;
    let mut running = Running {
        client: Client::start(Command::new("sh").args(["-c", script])).unwrap(),
        module: None,
        started: Moment::now(),
        level: None,
    };
    for level in [None, Some("debug"), Some("debug"), Some("warn")] {
        give_level(&mut running, level);
    }
    assert_eq!(running.level.as_deref(), Some("warn"));
    let time = Duration::from_secs(10);
    let error = (running.client)
        .play("https://a/m.mpd", "https://a/licence", time)
        .unwrap_err();
    assert_eq!(
        error.to_string(),
        "level debug level warn play https://a/m.mpd https://a/licence"
    );
}
