// SPDX-License-Identifier: GPL-3.0-only
//! The catalogs of API 3 add-ons (Chat Master D-470): each one is a row of Home, and its
//! titles are shown and played as a Stremio add-on's are, with the add-on's id as their
//! `addon` and `<add-on id>:<title id>` as their id.

use std::path::Path;

use egsob_addons::{
    AddonError, Catalog, Context, ScriptCall, ScriptMeta, ScriptStreamItem, ScriptTitle,
    run_catalog, run_meta, run_streams_keeping,
};
use egsob_catalog::{ImageCache, Meta, MetaPreview, Video};

use crate::account;
use crate::catalog::TitleDetails;
use crate::catalog_stremio::{StreamChoice, fill};
use crate::home::{HomeRow, MediaKind, Poster, StremioTitle, fetch_image};
use crate::log;
use crate::test_media::TestSource;
use crate::tools::STATE_DIR;
use crate::widevine::WidevineStream;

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
    /// The account that its streams may read (Chat Master D-476).
    pub(crate) account: Option<String>,
}

impl ScriptAddon {
    /// The streams of its title `id`, with its account when it names one; the session that
    /// the script keeps is there at its next run (Chat Master D-476).
    fn streams(&self, id: &str) -> Result<Vec<ScriptStreamItem>, AddonError> {
        let Some(name) = &self.account else {
            return run_streams_keeping(&self.call, &mut Context::default(), id);
        };
        let mut context = account::context(Path::new(STATE_DIR), &self.call.id, name)
            .map_err(|error| AddonError::Script(error.to_string()))?;
        let found = run_streams_keeping(&self.call, &mut context, id);
        account::remember(&self.call.id, context.account, context.session);
        found
    }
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

    /// The add-on `name` whose script `call` gives `catalogs`, and whose streams may read
    /// `account`.
    pub(crate) fn push(
        &mut self,
        name: &str,
        call: ScriptCall,
        catalogs: Vec<Catalog>,
        account: Option<String>,
    ) {
        let name = name.to_owned();
        self.addons.push(ScriptAddon {
            name,
            call,
            catalogs,
            account,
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

    /// The details of `poster` when it is a title of one of these add-ons, from its `meta`.
    pub(crate) fn details(
        &self,
        cache: &ImageCache,
        poster: &Poster,
    ) -> Option<Result<TitleDetails, AddonError>> {
        let title = poster.stremio.as_ref()?;
        let (addon, id) = self.own(&title.id)?;
        let meta = run_meta(&addon.call, &Context::default(), id);
        Some(meta.map(|meta| details(cache, poster.clone(), &addon.call.id, meta)))
    }

    /// The streams of the title or episode `id` when it is one of these add-ons'; a script that
    /// fails gives none and is written to the journal.
    pub(crate) fn streams(&self, id: &str) -> Option<Vec<StreamChoice>> {
        let (addon, own) = self.own(id)?;
        let found = addon.streams(own).unwrap_or_else(|error| {
            log::warn(&format!("add-on {}: streams: {error}", addon.call.id));
            Vec::new()
        });
        let choices = found.into_iter().map(|stream| StreamChoice {
            addon: addon.name.clone(),
            name: stream.name,
            title: stream.title,
            source: Some(match stream.licence {
                Some(licence) => TestSource::Widevine(WidevineStream {
                    manifest: stream.url,
                    licence,
                }),
                None => TestSource::Url(stream.url),
            }),
        });
        Some(choices.collect())
    }

    /// The add-on whose id starts `id`, and the rest of `id`.
    fn own<'a>(&self, id: &'a str) -> Option<(&ScriptAddon, &'a str)> {
        let (addon, own) = id.split_once(':')?;
        let addon = self.addons.iter().find(|a| a.call.id == addon)?;
        Some((addon, own))
    }
}

/// `meta` as the details of `poster`, its episodes' ids starting with `addon:`.
fn details(cache: &ImageCache, mut poster: Poster, addon: &str, meta: ScriptMeta) -> TitleDetails {
    poster.title.clone_from(&meta.title.name);
    poster.poster_url = meta.title.poster.clone().or(poster.poster_url);
    poster.image = fetch_image(cache, poster.poster_url.as_deref());
    let id = format!("{addon}:{}", meta.title.id);
    let videos = (meta.videos.into_iter()).map(|video| Video {
        id: format!("{addon}:{}", video.id),
        name: video.name,
        season: Some(video.season),
        episode: Some(video.episode),
    });
    let meta = Meta {
        preview: MetaPreview {
            id: id.clone(),
            kind: String::new(),
            name: meta.title.name,
            poster: meta.title.poster,
        },
        year: meta.year,
        runtime_minutes: meta.runtime_minutes,
        genres: meta.genres,
        overview: meta.overview,
        background: meta.background,
        videos: videos.collect(),
    };
    let mut details = TitleDetails {
        poster,
        year: None,
        runtime_minutes: None,
        genres: Vec::new(),
        overview: String::new(),
        backdrop: None,
        seasons: Vec::new(),
        stream_id: Some(id),
        episodes: Vec::new(),
    };
    fill(cache, &mut details, meta);
    details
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
