// SPDX-License-Identifier: GPL-3.0-only
//! The M1 test list in `/etc/egsob/test-media.toml` (Chat Master D-161, D-186, D-233).

use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::CoreError;
use crate::live::AddonScript;
use crate::widevine::WidevineStream;

/// Where the image installs the test list.
pub const TEST_MEDIA_PATH: &str = "/etc/egsob/test-media.toml";

/// Where an item's stream comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestSource {
    /// A file path, or an HTTP or HLS URL, given to the player as it is.
    Url(String),
    /// The live stream of a video channel, by its handle (e.g. `@euronewspt`), resolved each time
    /// it plays.
    YouTube(String),
    /// An add-on channel whose script gives the stream each time it plays (D-287).
    Script(AddonScript),
    /// An add-on channel protected by Widevine (D-354), opened each time it plays.
    Widevine(WidevineStream),
    /// A video, by id (a Stremio stream's `ytId`, D-334), resolved each time it plays.
    Video(String),
}

impl TestSource {
    /// Whether the source plays through Google's Widevine module.
    #[must_use]
    pub fn uses_widevine(&self) -> bool {
        match self {
            Self::Widevine(_) => true,
            Self::Script(script) => script.widevine,
            _ => false,
        }
    }
}

/// One entry of the test list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestItem {
    /// Title shown on screen.
    pub title: String,
    /// What the player plays.
    pub source: TestSource,
}

/// One `[[item]]` table as written: a title and exactly one of `url` and `youtube`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ItemTable {
    title: String,
    url: Option<String>,
    youtube: Option<String>,
}

/// The file's layout: a list of `[[item]]` tables.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TestMediaFile {
    item: Vec<ItemTable>,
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
/// When `text` is not a test list (invalid TOML, a missing or unknown field, an item with both
/// or neither of `url` and `youtube`), or lists no item.
pub fn parse_test_media(text: &str) -> Result<Vec<TestItem>, CoreError> {
    let file: TestMediaFile = toml::from_str(text).map_err(CoreError::service)?;
    if file.item.is_empty() {
        return Err(CoreError::message("the test list has no item"));
    }
    file.item.into_iter().map(test_item).collect()
}

/// Turns a table into an item; it must give exactly one of `url` and `youtube`.
fn test_item(table: ItemTable) -> Result<TestItem, CoreError> {
    let source = match (table.url, table.youtube) {
        (Some(url), None) => TestSource::Url(url),
        (None, Some(handle)) => TestSource::YouTube(handle),
        _ => {
            return Err(CoreError::message(&format!(
                "test item \"{}\": give exactly one of url and youtube",
                table.title
            )));
        }
    };
    Ok(TestItem {
        title: table.title,
        source,
    })
}
