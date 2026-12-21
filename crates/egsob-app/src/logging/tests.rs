// SPDX-License-Identifier: GPL-3.0-only
//! Log levels and the line format.

use std::io;
use std::sync::{Arc, Mutex};

use egsob_core::{Playback, log};
use tracing::level_filters::LevelFilter;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::{Registry, reload};

use super::{Line, LogLevel, Logging};

#[test]
fn the_four_levels_parse_and_others_do_not() {
    assert_eq!(LogLevel::parse("error"), Some(LogLevel::Error));
    assert_eq!(LogLevel::parse("warn"), Some(LogLevel::Warn));
    assert_eq!(LogLevel::parse("info"), Some(LogLevel::Info));
    assert_eq!(LogLevel::parse("debug"), Some(LogLevel::Debug));
    assert_eq!(LogLevel::parse("trace"), None);
    assert_eq!(LogLevel::default(), LogLevel::Info);
    for name in ["error", "warn", "info", "debug"] {
        assert_eq!(LogLevel::parse(name).map(LogLevel::name), Some(name));
    }
}

#[test]
fn levels_cycle_both_ways() {
    let mut level = LogLevel::Error;
    let mut names = Vec::new();
    for _ in 0..5 {
        names.push(level.name());
        level = level.next();
    }
    assert_eq!(names, ["error", "warn", "info", "debug", "error"]);
    assert_eq!(LogLevel::Error.previous(), LogLevel::Debug);
    assert_eq!(LogLevel::Info.previous(), LogLevel::Warn);
}

#[test]
fn the_logger_tells_its_level() {
    let logging = Logging::init();
    assert_eq!(logging.level(), LogLevel::Info);
    logging.set_level(LogLevel::Debug);
    assert_eq!(logging.clone().level(), LogLevel::Debug);
}

/// Every level reaches mpv. A test process installs one logger only, in the test above.
#[test]
fn the_player_follows_every_level() {
    let (filter, level) = reload::Layer::<LevelFilter, Registry>::new(LevelFilter::INFO);
    drop(filter);
    let logging = Logging {
        level,
        player: Arc::default(),
    };
    logging.follow(Playback::start().unwrap());
    for level in [
        LogLevel::Debug,
        LogLevel::Error,
        LogLevel::Warn,
        LogLevel::Info,
    ] {
        logging.set_level(level);
    }
}

/// Collects what the formatter writes.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .map_err(|_| io::Error::other("poisoned"))?
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Captured {
    type Writer = Self;

    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

#[test]
fn lines_start_with_egsob_and_name_warnings_and_errors() {
    let captured = Captured::default();
    let subscriber = tracing_subscriber::fmt()
        .event_format(Line)
        .with_writer(captured.clone())
        .with_max_level(LogLevel::Info.filter())
        .finish();
    tracing::subscriber::with_default(subscriber, || {
        log::info("playing: Big Buck Bunny");
        log::warn("seek: no duration");
        log::error("database: locked");
        log::debug("not shown at info");
    });
    let text = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    assert_eq!(
        text,
        "egsob: playing: Big Buck Bunny\negsob: warning: seek: no duration\negsob: error: database: locked\n"
    );
}
