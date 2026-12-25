// SPDX-License-Identifier: GPL-3.0-only
//! An API 3 add-on's titles (Chat Master D-470): its script's `catalog(id)` gives a catalog's
//! titles, `meta(id)` a title's details and episodes, and `streams(id)` what plays it.

use rhai::{Array, Dynamic, Map};

use crate::script::{licence, run_keeping, run_with};
use crate::{AddonError, Context, ScriptCall};

/// A title of a catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptTitle {
    /// Its id in the add-on.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its poster's HTTPS URL.
    pub poster: Option<String>,
    /// A series (it has episodes) rather than a single programme.
    pub series: bool,
}

/// An episode of a series.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptVideo {
    /// Its id in the add-on, given to `streams`.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its season; 1 when the add-on gives none.
    pub season: u32,
    /// Its number in the season.
    pub episode: u32,
}

/// A title's details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptMeta {
    /// The title, as a catalog gives it.
    pub title: ScriptTitle,
    /// Its description.
    pub overview: String,
    /// A wide picture's HTTPS URL.
    pub background: Option<String>,
    /// Its year.
    pub year: Option<u16>,
    /// Its length in minutes.
    pub runtime_minutes: Option<u32>,
    /// Its genres.
    pub genres: Vec<String>,
    /// A series' episodes, in order.
    pub videos: Vec<ScriptVideo>,
}

/// A stream that plays a title or an episode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptStreamItem {
    /// Its HTTPS URL.
    pub url: String,
    /// Its name, e.g. `Arte`.
    pub name: String,
    /// What it is, e.g. `Français · 720p`.
    pub title: String,
    /// The licence server of a DASH stream protected by Widevine, as the helper reads it
    /// (Chat Master D-476).
    pub licence: Option<String>,
}

/// The titles of the catalog `catalog`.
///
/// # Errors
/// [`AddonError::Script`] when the script fails or returns something else; [`AddonError::Told`]
/// when it says why.
pub fn run_catalog(
    call: &ScriptCall,
    context: &Context,
    catalog: &str,
) -> Result<Vec<ScriptTitle>, AddonError> {
    let value = run_named(call, context, "catalog", catalog)?;
    items(&value, "catalog")?
        .iter()
        .map(|item| title(item, "catalog"))
        .collect()
}

/// The details of the title `id`.
///
/// # Errors
/// [`AddonError::Script`] when the script fails or returns something else; [`AddonError::Told`]
/// when it says why.
pub fn run_meta(call: &ScriptCall, context: &Context, id: &str) -> Result<ScriptMeta, AddonError> {
    let value = run_named(call, context, "meta", id)?;
    let map = value
        .read_lock::<Map>()
        .ok_or_else(|| wrong("meta", "a map"))?;
    let videos = match map.get("videos") {
        Some(videos) => (items(videos, "meta")?.iter())
            .map(video)
            .collect::<Result<_, _>>()?,
        None => Vec::new(),
    };
    Ok(ScriptMeta {
        title: title(&value, "meta")?,
        overview: text(&map, "overview").unwrap_or_default(),
        background: https(&map, "background"),
        year: number(&map, "year").and_then(|year| u16::try_from(year).ok()),
        runtime_minutes: number(&map, "runtime_minutes"),
        genres: (map
            .get("genres")
            .and_then(|g| g.read_lock::<Array>().map(|g| g.clone())))
        .map_or_else(Vec::new, |genres| {
            genres.iter().map(ToString::to_string).collect()
        }),
        videos,
    })
}

/// The streams that play the title or episode `id`; those without an HTTPS URL, or with a
/// licence server that is not one, are left out.
///
/// # Errors
/// [`AddonError::Script`] when the script fails or returns something else; [`AddonError::Told`]
/// when it says why.
pub fn run_streams(
    call: &ScriptCall,
    context: &Context,
    id: &str,
) -> Result<Vec<ScriptStreamItem>, AddonError> {
    run_streams_keeping(call, &mut context.clone(), id)
}

/// Like [`run_streams`]; what the script keeps becomes `context`'s session, e.g. a service's
/// token, which the next run finds again (Chat Master D-476).
///
/// # Errors
/// As [`run_streams`].
pub fn run_streams_keeping(
    call: &ScriptCall,
    context: &mut Context,
    id: &str,
) -> Result<Vec<ScriptStreamItem>, AddonError> {
    let call = ScriptCall {
        function: "streams".to_owned(),
        ..call.clone()
    };
    let value = run_keeping(&call, context, (id.to_owned(),))?;
    let items = items(&value, "streams")?;
    let streams = items.iter().filter_map(|item| {
        let map = item.read_lock::<Map>()?;
        let licence = match map.get("licence") {
            Some(given) => Some(licence("streams", given).ok()?),
            None => None,
        };
        Some(ScriptStreamItem {
            url: https(&map, "url")?,
            name: text(&map, "name").unwrap_or_default(),
            title: text(&map, "title").unwrap_or_default(),
            licence,
        })
    });
    Ok(streams.collect())
}

fn run_named(
    call: &ScriptCall,
    context: &Context,
    function: &str,
    arg: &str,
) -> Result<Dynamic, AddonError> {
    let call = ScriptCall {
        function: function.to_owned(),
        ..call.clone()
    };
    run_with(&call, context, (arg.to_owned(),))
}

fn items(value: &Dynamic, function: &str) -> Result<Array, AddonError> {
    (value.read_lock::<Array>().map(|items| items.clone()))
        .ok_or_else(|| wrong(function, "an array"))
}

fn title(value: &Dynamic, function: &str) -> Result<ScriptTitle, AddonError> {
    let map = value
        .read_lock::<Map>()
        .ok_or_else(|| wrong(function, "maps"))?;
    let (Some(id), Some(name)) = (text(&map, "id"), text(&map, "name")) else {
        return Err(wrong(function, "an id and a name for each title"));
    };
    Ok(ScriptTitle {
        id,
        name,
        poster: https(&map, "poster"),
        series: text(&map, "kind").as_deref() == Some("series"),
    })
}

fn video(value: &Dynamic) -> Result<ScriptVideo, AddonError> {
    let map = value
        .read_lock::<Map>()
        .ok_or_else(|| wrong("meta", "maps of videos"))?;
    let (Some(id), Some(episode)) = (text(&map, "id"), number(&map, "episode")) else {
        return Err(wrong("meta", "an id and an episode for each video"));
    };
    Ok(ScriptVideo {
        id,
        name: text(&map, "name").unwrap_or_default(),
        season: number(&map, "season").unwrap_or(1),
        episode,
    })
}

fn text(map: &Map, name: &str) -> Option<String> {
    (map.get(name).filter(|value| !value.is_unit()))
        .map(ToString::to_string)
        .filter(|text| !text.is_empty())
}

fn https(map: &Map, name: &str) -> Option<String> {
    text(map, name).filter(|url| url.starts_with("https://"))
}

fn number(map: &Map, name: &str) -> Option<u32> {
    map.get(name)
        .and_then(|value| value.as_int().ok())
        .and_then(|n| u32::try_from(n).ok())
}

fn wrong(function: &str, what: &str) -> AddonError {
    AddonError::Script(format!("{function} did not return {what}"))
}
