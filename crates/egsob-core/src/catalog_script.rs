// SPDX-License-Identifier: GPL-3.0-only
//! The catalogs of API 3 add-ons (Chat Master D-470): each one is a row of Home, and its
//! titles are shown and played as a Stremio add-on's are, with the add-on's id as their
//! `addon` and `<add-on id>:<title id>` as their id.

use egsob_addons::{Catalog, Context, ScriptCall, ScriptTitle, run_catalog};

use crate::home::{HomeRow, MediaKind, Poster, StremioTitle};
use crate::log;

/// The add-ons with catalogs that are on.
#[derive(Debug, Clone, Default)]
pub struct ScriptCatalogs {
    pub(crate) addons: Vec<ScriptAddon>,
}

/// An add-on with catalogs: its name, how to run its script, its catalogs.
#[derive(Debug, Clone)]
pub(crate) struct ScriptAddon {
    pub(crate) name: String,
    pub(crate) call: ScriptCall,
    pub(crate) catalogs: Vec<Catalog>,
}

impl ScriptCatalogs {
    /// How many add-ons with catalogs there are.
    #[must_use]
    pub fn len(&self) -> usize {
        self.addons.len()
    }

    /// Whether there is none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.addons.is_empty()
    }

    /// The add-on `name` whose script `call` gives `catalogs`.
    pub(crate) fn push(&mut self, name: &str, call: ScriptCall, catalogs: Vec<Catalog>) {
        let name = name.to_owned();
        self.addons.push(ScriptAddon {
            name,
            call,
            catalogs,
        });
    }

    /// Home's rows: each catalog's titles, as `<catalog> · <add-on>`; a catalog that fails
    /// is left out and written to the journal.
    pub(crate) fn rows(&self) -> Vec<HomeRow> {
        let mut rows = Vec::new();
        for addon in &self.addons {
            for catalog in &addon.catalogs {
                let title = format!("{} · {}", catalog.name, addon.name);
                match run_catalog(&addon.call, &Context::default(), &catalog.id) {
                    Ok(titles) => {
                        log::info(&format!(
                            "add-on catalog \"{title}\": {} titles",
                            titles.len()
                        ));
                        let posters = titles.iter().map(|t| poster(&addon.call.id, t)).collect();
                        rows.push(HomeRow { title, posters });
                    }
                    Err(error) => log::warn(&format!("add-on catalog \"{title}\": {error}")),
                }
            }
        }
        rows
    }
}

/// A title of the add-on `addon` as a poster.
pub(crate) fn poster(addon: &str, title: &ScriptTitle) -> Poster {
    Poster {
        kind: if title.series {
            MediaKind::Series
        } else {
            MediaKind::Movie
        },
        tmdb_id: 0,
        stremio: Some(StremioTitle {
            addon: addon.to_owned(),
            id: format!("{addon}:{}", title.id),
        }),
        title: title.name.clone(),
        poster_url: title.poster.clone(),
        image: None,
    }
}
