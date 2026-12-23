// SPDX-License-Identifier: GPL-3.0-only
//! The Stremio add-on protocol (Chat Master D-332, D-333): an add-on's manifest, its
//! catalogs, a title's meta, its streams and its subtitles, read over HTTP.

use std::time::Duration;

use serde::de::DeserializeOwned;

use crate::CatalogError;
use crate::stremio_json::{
    RawCatalogAnswer, RawManifest, RawMeta, RawMetaAnswer, RawStream, RawStreamAnswer,
    RawSubtitlesAnswer,
};

/// How long a request may take (D-333).
const TIMEOUT: Duration = Duration::from_secs(10);

/// The most of a manifest that is read: 1 MiB (D-332).
const MAX_MANIFEST: u64 = 1024 * 1024;

/// The most of another answer that is read: 4 MiB (D-333).
const MAX_ANSWER: u64 = 4 * 1024 * 1024;

/// The most of a subtitle file that is read: 2 MiB.
const MAX_SUBTITLE: u64 = 2 * 1024 * 1024;

/// The end of a manifest's URL; the add-on's base is what comes before it.
const MANIFEST: &str = "/manifest.json";

/// What an add-on says it offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioManifest {
    /// The add-on's id.
    pub id: String,
    /// The add-on's name.
    pub name: String,
    /// The resources it answers: `catalog`, `meta`, `stream`…
    pub resources: Vec<StremioResource>,
    /// The types it knows: `movie`, `series`…
    pub types: Vec<String>,
    /// The ids it knows, by prefix, e.g. `tt`; `None` for any.
    pub id_prefixes: Option<Vec<String>>,
    /// Its catalogs.
    pub catalogs: Vec<StremioCatalog>,
}

/// A resource of an add-on, with its own types and id prefixes when it has them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioResource {
    /// The resource, e.g. `stream`.
    pub name: String,
    /// Its types, when they differ from the manifest's.
    pub types: Option<Vec<String>>,
    /// Its id prefixes, when they differ from the manifest's.
    pub id_prefixes: Option<Vec<String>>,
}

/// A catalog of an add-on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioCatalog {
    /// Its type, e.g. `movie`.
    pub kind: String,
    /// Its id.
    pub id: String,
    /// Its name (its id when it has none).
    pub name: String,
    /// Whether it can be searched.
    pub search: bool,
    /// Whether it needs an extra (a search text, a genre…) to answer.
    pub required: bool,
}

/// A title as a catalog lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaPreview {
    /// Its id, e.g. `tt1254207`.
    pub id: String,
    /// Its type, e.g. `movie`.
    pub kind: String,
    /// Its name.
    pub name: String,
    /// Its poster's URL.
    pub poster: Option<String>,
}

/// A title as its meta tells it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meta {
    /// The title as a catalog would list it.
    pub preview: MetaPreview,
    /// The year it came out (the first year of a series).
    pub year: Option<u16>,
    /// Its runtime in minutes.
    pub runtime_minutes: Option<u32>,
    /// Its genres.
    pub genres: Vec<String>,
    /// Its description; empty when there is none.
    pub overview: String,
    /// Its background image's URL.
    pub background: Option<String>,
    /// A series' episodes.
    pub videos: Vec<Video>,
}

/// An episode of a series.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Video {
    /// Its id, asked for its streams, e.g. `tt0944947:1:1`.
    pub id: String,
    /// Its title.
    pub name: String,
    /// Its season.
    pub season: Option<u32>,
    /// Its number in the season.
    pub episode: Option<u32>,
}

/// A stream of a title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioStream {
    /// The stream's name, e.g. the add-on's or the quality.
    pub name: String,
    /// Its title or description.
    pub title: String,
    /// What plays it.
    pub target: StreamTarget,
}

/// A torrent stream: its info hash, which of its files plays, and where its peers are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TorrentTarget {
    /// The info hash (`infoHash`).
    pub info_hash: String,
    /// The file that plays (`fileIdx`); the largest one when not given.
    pub file_index: Option<usize>,
    /// The tracker URLs among the stream's `sources` (`tracker:<url>`).
    pub trackers: Vec<String>,
}

/// A subtitle file an add-on offers for a title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StremioSubtitle {
    /// Its id, unique in the add-on.
    pub id: String,
    /// Where the file is.
    pub url: String,
    /// Its language, usually three letters (`eng`), else any text.
    pub lang: String,
}

/// What plays a stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StreamTarget {
    /// An HTTP(S) URL.
    Url(String),
    /// A video of the video site (`ytId`), by id.
    YouTube(String),
    /// A torrent (D-420).
    Torrent(TorrentTarget),
    /// A page to open elsewhere.
    External(String),
}

impl StremioManifest {
    /// Whether the add-on answers `resource` for titles of `kind` with `id`.
    #[must_use]
    pub fn answers(&self, resource: &str, kind: &str, id: &str) -> bool {
        self.resources
            .iter()
            .filter(|found| found.name == resource)
            .any(|found| {
                let types = found.types.as_ref().unwrap_or(&self.types);
                let prefixes = found.id_prefixes.as_ref().or(self.id_prefixes.as_ref());
                types.iter().any(|known| known == kind)
                    && prefixes.is_none_or(|list| list.iter().any(|p| id.starts_with(p.as_str())))
            })
    }
}

/// A Stremio add-on at its base URL.
pub struct Stremio {
    base: String,
    agent: ureq::Agent,
}

impl Stremio {
    /// The add-on whose manifest is at `url`, which ends in `/manifest.json`; `None` for
    /// another URL.
    #[must_use]
    pub fn new(url: &str) -> Option<Self> {
        let base = url.strip_suffix(MANIFEST)?;
        let web = base.starts_with("https://") || base.starts_with("http://");
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build()
            .into();
        web.then(|| Self {
            base: base.to_owned(),
            agent,
        })
    }

    /// The add-on's manifest.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] when it cannot be read, [`CatalogError::Json`] when it is not
    /// a Stremio manifest.
    pub fn manifest(&self) -> Result<StremioManifest, CatalogError> {
        let raw: RawManifest = self.get("manifest.json", MAX_MANIFEST)?;
        Ok(raw.into_manifest())
    }

    /// The titles of catalog `id` of type `kind`, with `extra` (e.g. `search=<text>`).
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] or [`CatalogError::Json`] as for [`Stremio::manifest`].
    pub fn catalog(
        &self,
        kind: &str,
        id: &str,
        extra: Option<(&str, &str)>,
    ) -> Result<Vec<MetaPreview>, CatalogError> {
        let path = match extra {
            Some((name, value)) => format!("catalog/{kind}/{id}/{name}={}.json", encode(value)),
            None => format!("catalog/{kind}/{id}.json"),
        };
        let raw: RawCatalogAnswer = self.get(&path, MAX_ANSWER)?;
        Ok(raw.metas.into_iter().map(RawMeta::into_preview).collect())
    }

    /// The meta of title `id` of type `kind`.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] or [`CatalogError::Json`] as for [`Stremio::manifest`].
    pub fn meta(&self, kind: &str, id: &str) -> Result<Meta, CatalogError> {
        let raw: RawMetaAnswer =
            self.get(&format!("meta/{kind}/{}.json", encode(id)), MAX_ANSWER)?;
        Ok(raw.meta.into_meta())
    }

    /// The streams of title (or episode) `id` of type `kind`; those with nothing to play
    /// are left out.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] or [`CatalogError::Json`] as for [`Stremio::manifest`].
    pub fn streams(&self, kind: &str, id: &str) -> Result<Vec<StremioStream>, CatalogError> {
        let path = format!("stream/{kind}/{}.json", encode(id));
        let raw: RawStreamAnswer = self.get(&path, MAX_ANSWER)?;
        Ok(raw
            .streams
            .into_iter()
            .filter_map(RawStream::into_stream)
            .collect())
    }

    /// The subtitle files of title (or episode) `id` of type `kind`; those without a URL are
    /// left out.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] or [`CatalogError::Json`] as for [`Stremio::manifest`].
    pub fn subtitles(&self, kind: &str, id: &str) -> Result<Vec<StremioSubtitle>, CatalogError> {
        let path = format!("subtitles/{kind}/{}.json", encode(id));
        let raw: RawSubtitlesAnswer = self.get(&path, MAX_ANSWER)?;
        Ok((raw.subtitles.into_iter())
            .filter(|subtitle| !subtitle.url.is_empty())
            .map(|subtitle| StremioSubtitle {
                id: subtitle.id,
                url: subtitle.url,
                lang: subtitle.lang,
            })
            .collect())
    }

    /// The text of the subtitle file at `url` (an add-on's, from [`Stremio::subtitles`]), at
    /// most 2 MiB.
    ///
    /// # Errors
    ///
    /// [`CatalogError::Http`] when it cannot be read.
    pub fn subtitle_file(&self, url: &str) -> Result<String, CatalogError> {
        let http = |error: ureq::Error| CatalogError::Http {
            what: "subtitle file".to_owned(),
            message: error.to_string(),
        };
        let mut response = self.agent.get(url).call().map_err(http)?;
        (response.body_mut().with_config())
            .limit(MAX_SUBTITLE)
            .read_to_string()
            .map_err(http)
    }

    /// The JSON answer of `path` under the base, read up to `limit` bytes.
    fn get<T: DeserializeOwned>(&self, path: &str, limit: u64) -> Result<T, CatalogError> {
        let http = |error: ureq::Error| CatalogError::Http {
            what: path.to_owned(),
            message: error.to_string(),
        };
        let mut response = self
            .agent
            .get(format!("{}/{path}", self.base))
            .call()
            .map_err(http)?;
        let text = (response.body_mut().with_config())
            .limit(limit)
            .read_to_string()
            .map_err(http)?;
        serde_json::from_str(&text).map_err(|error| CatalogError::Json {
            what: path.to_owned(),
            message: error.to_string(),
        })
    }
}

/// `text` for a URL path: letters, digits, `-`, `.`, `_`, `~` and `:` as they are, other
/// bytes as `%XX`.
fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b':' => {
                char::from(byte).to_string()
            }
            other => format!("%{other:02X}"),
        })
        .collect()
}
