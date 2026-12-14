// SPDX-License-Identifier: GPL-3.0-only
//! Stremio's JSON as add-ons send it (Chat Master D-332, D-333), read into the catalog's
//! types: the manifest.

use serde::Deserialize;

use crate::stremio::{StremioCatalog, StremioManifest, StremioResource};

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
