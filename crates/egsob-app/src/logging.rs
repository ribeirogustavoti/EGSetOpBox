// SPDX-License-Identifier: GPL-3.0-only
//! Logging through `tracing` on stderr, which journald keeps with the tag `egsob` (Chat
//! Master D-37, D-268). Each event is one line: `egsob: <message>`, with `warning: ` or
//! `error: ` after `egsob: ` for those levels. The level comes from the setting `log.level`,
//! and mpv's messages and the Widevine helper follow it (D-426, D-434).

use std::fmt;
use std::sync::{Arc, OnceLock};

use egsob_core::{Playback, log, set_widevine_log_level};

use tracing::level_filters::LevelFilter;
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::registry::LookupSpan;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Registry, reload};

/// The setting that holds the log level (D-268).
pub const LOG_LEVEL_SETTING: &str = "log.level";

/// The levels egsob logs at; [`LogLevel::Info`] when none is set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogLevel {
    /// Errors only.
    Error,
    /// Warnings and errors.
    Warn,
    /// What happens, warnings and errors.
    #[default]
    Info,
    /// Everything.
    Debug,
}

impl LogLevel {
    /// The levels, from the fewest lines to the most.
    const ALL: [Self; 4] = [Self::Error, Self::Warn, Self::Info, Self::Debug];

    /// The level named `text` (`error`, `warn`, `info` or `debug`).
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "error" => Some(Self::Error),
            "warn" => Some(Self::Warn),
            "info" => Some(Self::Info),
            "debug" => Some(Self::Debug),
            _ => None,
        }
    }

    /// The next level with more lines, after `debug` again `error` (D-269).
    pub fn next(self) -> Self {
        Self::ALL[(self as usize + 1) % Self::ALL.len()]
    }

    /// The level before, with fewer lines, before `error` again `debug` (D-269).
    pub fn previous(self) -> Self {
        Self::ALL[(self as usize + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    /// The level's name, as in the setting.
    pub fn name(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Debug => "debug",
        }
    }

    fn filter(self) -> LevelFilter {
        match self {
            Self::Error => LevelFilter::ERROR,
            Self::Warn => LevelFilter::WARN,
            Self::Info => LevelFilter::INFO,
            Self::Debug => LevelFilter::DEBUG,
        }
    }
}

/// The installed logger; its level can change while egsob runs, and the player's follows it.
#[derive(Clone)]
pub struct Logging {
    level: reload::Handle<LevelFilter, Registry>,
    player: Arc<OnceLock<Playback>>,
}

impl Logging {
    /// Installs the logger for the whole process at [`LogLevel::Info`].
    pub fn init() -> Self {
        let (filter, level) = reload::Layer::new(LogLevel::default().filter());
        let lines = tracing_subscriber::fmt::layer()
            .event_format(Line)
            .with_writer(std::io::stderr);
        if let Err(error) = tracing_subscriber::registry()
            .with(filter)
            .with(lines)
            .try_init()
        {
            eprintln!("egsob: error: logging: {error}");
        }
        let handle = level.clone();
        log::on_level(move |name| {
            if let Some(level) = LogLevel::parse(name) {
                handle.modify(|filter| *filter = level.filter()).ok();
            }
        });
        Self {
            level,
            player: Arc::default(),
        }
    }

    /// Makes mpv's messages follow the level from now on, starting with the current one.
    pub fn follow(&self, playback: Playback) {
        if self.player.set(playback).is_ok() {
            self.set_player_level(self.level());
        }
    }

    /// The player it follows, once it follows one.
    pub fn playback(&self) -> Option<Playback> {
        self.player.get().copied()
    }

    /// The level it logs at; [`LogLevel::Info`] when the logger is not installed.
    pub fn level(&self) -> LogLevel {
        let current = self.level.clone_current();
        (LogLevel::ALL.into_iter())
            .find(|level| Some(level.filter()) == current)
            .unwrap_or_default()
    }

    /// Logs at `level` from now on, as do mpv and the Widevine helper.
    pub fn set_level(&self, level: LogLevel) {
        if let Err(error) = self.level.modify(|filter| *filter = level.filter()) {
            eprintln!("egsob: error: logging: {error}");
        }
        self.set_player_level(level);
        set_widevine_log_level(level.name());
    }

    /// Writes mpv's messages at `level`, once it follows the logger.
    fn set_player_level(&self, level: LogLevel) {
        if let Some(playback) = self.player.get()
            && let Err(error) = playback.set_log_level(level.name())
        {
            log::warn(&format!("mpv log level: {error}"));
        }
    }
}

/// The line format: `egsob: [warning: |error: ]<message>`.
pub struct Line;

impl<S, N> FormatEvent<S, N> for Line
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        context: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let prefix = match *event.metadata().level() {
            Level::ERROR => "error: ",
            Level::WARN => "warning: ",
            _ => "",
        };
        write!(writer, "egsob: {prefix}")?;
        context
            .field_format()
            .format_fields(writer.by_ref(), event)?;
        writeln!(writer)
    }
}

#[cfg(test)]
mod tests;
