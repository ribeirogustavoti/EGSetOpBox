// SPDX-License-Identifier: GPL-3.0-only
//! Stremio's JSON as add-ons send it (Chat Master D-332, D-333), read into the catalog's
//! types.

use serde::Deserialize;

use crate::stremio::{
    Meta, MetaPreview, StreamTarget, StremioCatalog, StremioManifest, StremioResource,
    StremioStream, TorrentTarget, Video,
};

/// A manifest as an add-on sends it; `id`, `name`, `resources` and `types` are required.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawManifest {
    id: String,
    name: String,
    resources: Vec<RawResource>,
    types: Vec<String>,
    #[serde(default)]
    id_prefixes: Option<Vec<String>>,
    #[serde(default)]
    catalogs: Vec<RawCatalog>,
}

/// A resource: its name alone, or with its own types and id prefixes.
#[derive(Deserialize)]
#[serde(untagged)]
enum RawResource {
    Name(String),
    Full {
        name: String,
        types: Option<Vec<String>>,
        #[serde(rename = "idPrefixes")]
        id_prefixes: Option<Vec<String>>,
    },
}

/// A catalog with its extras, in the current form (`extra`) or the older one
/// (`extraSupported`, `extraRequired`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCatalog {
    #[serde(rename = "type")]
    kind: String,
    id: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    extra: Vec<RawExtra>,
    #[serde(default)]
    extra_supported: Vec<String>,
    #[serde(default)]
    extra_required: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawExtra {
    name: String,
    #[serde(default)]
    is_required: bool,
}

impl RawManifest {
    /// The manifest as the catalog reads it.
    pub(crate) fn into_manifest(self) -> StremioManifest {
        let resources = (self.resources.into_iter())
            .map(|resource| match resource {
                RawResource::Name(name) => StremioResource {
                    name,
                    types: None,
                    id_prefixes: None,
                },
                RawResource::Full {
                    name,
                    types,
                    id_prefixes,
                } => StremioResource {
                    name,
                    types,
                    id_prefixes,
                },
            })
            .collect();
        let catalogs = (self.catalogs.into_iter())
            .map(|catalog| {
                let search = catalog.extra.iter().any(|extra| extra.name == "search")
                    || catalog.extra_supported.iter().any(|name| name == "search");
                let required = catalog.extra.iter().any(|extra| extra.is_required)
                    || !catalog.extra_required.is_empty();
                StremioCatalog {
                    name: catalog.name.unwrap_or_else(|| catalog.id.clone()),
                    kind: catalog.kind,
                    id: catalog.id,
                    search,
                    required,
                }
            })
            .collect();
        StremioManifest {
            id: self.id,
            name: self.name,
            resources,
            types: self.types,
            id_prefixes: self.id_prefixes,
            catalogs,
        }
    }
}

/// A catalog's answer.
#[derive(Deserialize)]
pub(crate) struct RawCatalogAnswer {
    #[serde(default)]
    pub(crate) metas: Vec<RawMeta>,
}

/// A meta's answer.
#[derive(Deserialize)]
pub(crate) struct RawMetaAnswer {
    pub(crate) meta: RawMeta,
}

/// A title, as a catalog lists it or as its meta tells it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawMeta {
    id: String,
    #[serde(rename = "type")]
    kind: String,
    name: String,
    poster: Option<String>,
    background: Option<String>,
    description: Option<String>,
    release_info: Option<serde_json::Value>,
    runtime: Option<String>,
    #[serde(default)]
    genres: Vec<String>,
    #[serde(default)]
    videos: Vec<RawVideo>,
}

#[derive(Deserialize)]
struct RawVideo {
    id: String,
    #[serde(alias = "title")]
    name: Option<String>,
    season: Option<u32>,
    #[serde(alias = "number")]
    episode: Option<u32>,
}

impl RawMeta {
    /// The title as a catalog lists it.
    pub(crate) fn into_preview(self) -> MetaPreview {
        MetaPreview {
            id: self.id,
            kind: self.kind,
            name: self.name,
            poster: self.poster,
        }
    }

    /// The title as its meta tells it.
    pub(crate) fn into_meta(self) -> Meta {
        let year = (self.release_info.as_ref())
            .map(|info| match info {
                serde_json::Value::String(text) => text.clone(),
                other => other.to_string(),
            })
            .and_then(|text| leading_number(&text))
            .and_then(|year| u16::try_from(year).ok());
        Meta {
            year,
            runtime_minutes: self.runtime.as_deref().and_then(leading_number),
            genres: self.genres,
            overview: self.description.unwrap_or_default(),
            background: self.background,
            videos: (self.videos.into_iter())
                .map(|video| Video {
                    name: video.name.unwrap_or_default(),
                    id: video.id,
                    season: video.season,
                    episode: video.episode,
                })
                .collect(),
            preview: MetaPreview {
                id: self.id,
                kind: self.kind,
                name: self.name,
                poster: self.poster,
            },
        }
    }
}

/// A stream's answer.
#[derive(Deserialize)]
pub(crate) struct RawStreamAnswer {
    #[serde(default)]
    pub(crate) streams: Vec<RawStream>,
}

/// A stream: a URL, a video (`ytId`), a torrent or a link to open elsewhere.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RawStream {
    name: Option<String>,
    title: Option<String>,
    description: Option<String>,
    url: Option<String>,
    yt_id: Option<String>,
    info_hash: Option<String>,
    file_idx: Option<usize>,
    #[serde(default)]
    sources: Vec<String>,
    external_url: Option<String>,
}

impl RawStream {
    /// The stream as the catalog reads it; `None` when it has nothing to play.
    pub(crate) fn into_stream(self) -> Option<StremioStream> {
        let target = match (self.url, self.yt_id, self.info_hash, self.external_url) {
            (Some(url), ..) => StreamTarget::Url(url),
            (None, Some(id), ..) => StreamTarget::YouTube(id),
            (None, None, Some(info_hash), _) => StreamTarget::Torrent(TorrentTarget {
                info_hash,
                file_index: self.file_idx,
                trackers: (self.sources.iter())
                    .filter_map(|source| source.strip_prefix("tracker:"))
                    .map(str::to_owned)
                    .collect(),
            }),
            (None, None, None, Some(url)) => StreamTarget::External(url),
            (None, None, None, None) => return None,
        };
        Some(StremioStream {
            name: self.name.unwrap_or_default(),
            title: self.title.or(self.description).unwrap_or_default(),
            target,
        })
    }
}

/// The number `text` starts with, e.g. `2008` of `2008–2012` or `10` of `10 min`.
fn leading_number(text: &str) -> Option<u32> {
    let digits: String = text
        .trim()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect();
    digits.parse().ok()
}

/// The answer of `subtitles/<type>/<id>.json`.
#[derive(Deserialize)]
pub(crate) struct RawSubtitlesAnswer {
    #[serde(default)]
    pub(crate) subtitles: Vec<RawSubtitle>,
}

/// A subtitle file: its id, URL and language.
#[derive(Deserialize)]
pub(crate) struct RawSubtitle {
    #[serde(default)]
    pub(crate) id: String,
    #[serde(default)]
    pub(crate) url: String,
    #[serde(default)]
    pub(crate) lang: String,
}
