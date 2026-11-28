// SPDX-License-Identifier: GPL-3.0-only
//! The M1 test list in `/etc/egsob/test-media.toml` (Chat Master D-161, D-186).

use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::CoreError;

/// Where the image installs the test list.
pub const TEST_MEDIA_PATH: &str = "/etc/egsob/test-media.toml";

/// One entry of the test list.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestItem {
    /// Title shown on screen.
    pub title: String,
    /// File path, or HTTP or HLS URL, given to the player.
    pub url: String,
}

/// The file's layout: a list of `[[item]]` tables.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TestMediaFile {
    item: Vec<TestItem>,
}

/// Reads and parses the test list at `path`.
///
/// # Errors
///
/// When the file cannot be read, is not a test list, or lists no item.
pub fn load_test_media(path: &Path) -> Result<Vec<TestItem>, CoreError> {
    let text = fs::read_to_string(path).map_err(CoreError::service)?;
    parse_test_media(&text)
}

/// Parses a test list.
///
/// # Errors
///
/// When `text` is not a test list (invalid TOML, a missing or unknown field), or lists no item.
pub fn parse_test_media(text: &str) -> Result<Vec<TestItem>, CoreError> {
    let file: TestMediaFile = toml::from_str(text).map_err(CoreError::service)?;
    if file.item.is_empty() {
        return Err(CoreError::message("the test list has no item"));
    }
    Ok(file.item)
}
