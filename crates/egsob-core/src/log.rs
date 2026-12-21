// SPDX-License-Identifier: GPL-3.0-only
//! Log lines through `tracing` (Chat Master D-268): one call per line, so callers stay
//! simple; the app installs the subscriber that writes them and filters them by level.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// A way to change the level of this process.
type SetLevel = Box<dyn Fn(&str) + Send + Sync>;

/// The app's way to change the level of this process (Chat Master D-434).
static SET_LEVEL: OnceLock<SetLevel> = OnceLock::new();

/// Lets `set_level` change this process's level, e.g. in the Widevine helper, which gets the
/// level from egsob. Only the first call counts.
pub fn on_level(set_level: impl Fn(&str) + Send + Sync + 'static) {
    SET_LEVEL.set(Box::new(set_level)).ok();
}

/// Logs at the box's `level` (`error`, `warn`, `info` or `debug`) from now on, once the app
/// has said how with [`on_level`].
pub(crate) fn set_level(level: &str) {
    if let Some(set_level) = SET_LEVEL.get() {
        set_level(level);
    }
}

/// Logs `message` as an error.
pub fn error(message: &str) {
    tracing::error!("{message}");
}

/// Logs `message` as a warning.
pub fn warn(message: &str) {
    tracing::warn!("{message}");
}

/// Logs `message` as information.
pub fn info(message: &str) {
    tracing::info!("{message}");
}

/// Logs `message` for debugging.
pub fn debug(message: &str) {
    tracing::debug!("{message}");
}

/// `in 1.23 s`: how long a step took since `start`, for its line (Chat Master D-436).
#[must_use]
pub fn took(start: Instant) -> String {
    took_for(start.elapsed())
}

/// `in 1.23 s` for `time`.
#[must_use]
pub fn took_for(time: Duration) -> String {
    format!("in {:.2} s", time.as_secs_f64())
}
