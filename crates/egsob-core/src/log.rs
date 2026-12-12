// SPDX-License-Identifier: GPL-3.0-only
//! Log lines through `tracing` (Chat Master D-268): one call per line, so callers stay
//! simple; the app installs the subscriber that writes them and filters them by level.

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
