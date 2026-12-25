// SPDX-License-Identifier: GPL-3.0-only
//! An add-on's `manifest.toml` (Chat Master D-285): who it is and the channels it gives.

use serde::Deserialize;

use crate::AddonError;

/// The newest add-on API version this egsob runs; it runs the ones before too.
pub const API: u32 = 3;

/// A checked manifest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifest {
    /// The `[addon]` table.
    pub addon: AddonInfo,
    /// The `[[channel]]` tables, in order; at least one.
    pub channels: Vec<Channel>,
    /// Its catalogs (API 3, Chat Master D-470), shown as rows of Home.
    pub catalogs: Vec<Catalog>,
    /// The `[script]` table, when the add-on has one.
    pub script: Option<Script>,
}

/// The `[addon]` table: who the add-on is.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AddonInfo {
    /// Unique id made of `a-z`, `0-9`, `.` and `-`, e.g. `test.hls`; its folder's name.
    pub id: String,
    /// Name shown on screen.
    pub name: String,
    /// Semantic version, e.g. `1.0.0`.
    pub version: String,
    /// The add-on API it is written for, 1 to [`API`].
    pub api: u32,
    /// What it gives, for people.
    pub description: Option<String>,
    /// Languages of its content, e.g. `en`.
    #[serde(default)]
    pub languages: Vec<String>,
}

/// One channel of an add-on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Channel {
    /// Name shown on the list.
    pub name: String,
    /// Where its stream comes from.
    pub source: ChannelSource,
    /// Default channel number (used by Live TV, M5).
    pub number: Option<u32>,
    /// Channel group, e.g. `News` (used by Live TV, M5).
    pub group: Option<String>,
    /// The licence server of a `url` protected by Widevine (D-354).
    pub licence: Option<String>,
    /// The channel's id in the guide feed (XMLTV), e.g. `JovemPanNews.br@SD` (D-310).
    pub epg_id: Option<String>,
}

/// A catalog of an API 3 add-on (Chat Master D-470): its script's `catalog(id)` gives its
/// titles, shown as a row of Home named `<name> · <add-on name>`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    /// The id given to `catalog`, e.g. `documentaries`.
    pub id: String,
    /// The row's name, e.g. `Documentaries`.
    pub name: String,
}

/// Where a channel's stream comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelSource {
    /// A file path, or an HTTP, HLS or DASH URL, played as it is.
    Url(String),
    /// The live stream of a video channel, by its handle (e.g. `@euronewspt`).
    YouTube(String),
    /// A function of the add-on's script that returns the stream when it plays.
    Resolve(String),
}

/// The `[script]` table: the add-on's Rhai script and the hosts it may reach.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Script {
    /// The script file in the add-on's folder, e.g. `main.rhai`.
    pub entry: String,
    /// Host names the script may reach over HTTPS.
    #[serde(default)]
    pub net_allow: Vec<String>,
    /// The account whose user name and password the script may read (API 2), e.g. `auvio`.
    pub account: Option<String>,
    /// Whether its streams are protected by Widevine; only with an `account`.
    #[serde(default)]
    pub widevine: bool,
    /// The name of the account's user name row in Settings, e.g. `E-mail`; only with an
    /// `account` (D-372).
    pub account_label: Option<String>,
    /// A function that must give a stream, run without the account, before an update of the
    /// add-on is used (D-370).
    pub test: Option<String>,
}

/// The file as written. Tables of the capability kinds of later milestones are accepted
/// and ignored.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ManifestFile {
    addon: AddonInfo,
    #[serde(default)]
    channel: Vec<ChannelTable>,
    script: Option<Script>,
    #[serde(default)]
    catalog: Vec<Catalog>,
    #[serde(default, rename = "stream")]
    _stream: Vec<toml::Table>,
    #[serde(default, rename = "subtitles")]
    _subtitles: Vec<toml::Table>,
    #[serde(default, rename = "stremio")]
    _stremio: Vec<toml::Table>,
}

/// One `[[channel]]` table as written: a name and exactly one of `url`, `youtube` and
/// `resolve`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChannelTable {
    name: String,
    url: Option<String>,
    youtube: Option<String>,
    resolve: Option<String>,
    licence: Option<String>,
    number: Option<u32>,
    group: Option<String>,
    epg_id: Option<String>,
}

/// Whether the semantic version `version` comes after `than` (D-369); a version that is not
/// semantic never does.
#[must_use]
pub fn is_newer(version: &str, than: &str) -> bool {
    match (
        semver::Version::parse(version),
        semver::Version::parse(than),
    ) {
        (Ok(version), Ok(than)) => version > than,
        _ => false,
    }
}

/// Parses and checks a manifest.
///
/// # Errors
///
/// [`AddonError::Toml`] when `text` is not a manifest (invalid TOML, a missing or unknown
/// field); [`AddonError::Invalid`] when the id, the version, the API or a channel breaks a
/// rule, there is no channel, or a channel uses `resolve` without a `[script]`.
pub fn parse_manifest(text: &str) -> Result<Manifest, AddonError> {
    let file: ManifestFile = toml::from_str(text).map_err(AddonError::Toml)?;
    check_addon(&file.addon)?;
    if let Some(script) = &file.script {
        check_script(script, file.addon.api)?;
    }
    check_catalogs(&file)?;
    if file.channel.is_empty() && file.catalog.is_empty() {
        return Err(invalid("there is no [[channel]] or [[catalog]]".to_owned()));
    }
    let channels = file
        .channel
        .into_iter()
        .map(|table| channel(table, file.script.is_some()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Manifest {
        addon: file.addon,
        channels,
        catalogs: file.catalog,
        script: file.script,
    })
}

/// Checks that catalogs come with API 3 and a `[script]`, and that their ids are unique.
fn check_catalogs(file: &ManifestFile) -> Result<(), AddonError> {
    if file.catalog.is_empty() {
        return Ok(());
    }
    if file.addon.api < 3 || file.script.is_none() {
        return Err(invalid("[[catalog]] needs api 3 and a [script]".to_owned()));
    }
    for (index, catalog) in file.catalog.iter().enumerate() {
        if catalog.id.is_empty() || file.catalog[..index].iter().any(|c| c.id == catalog.id) {
            return Err(invalid(format!(
                "catalog id \"{}\" is empty or repeated",
                catalog.id
            )));
        }
    }
    Ok(())
}

/// Checks the id's characters, the version and the API.
fn check_addon(addon: &AddonInfo) -> Result<(), AddonError> {
    let id_ok = !addon.id.is_empty()
        && addon
            .id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-');
    if !id_ok {
        return Err(invalid(format!(
            "id \"{}\": use only a-z, 0-9, . and -",
            addon.id
        )));
    }
    if semver::Version::parse(&addon.version).is_err() {
        return Err(invalid(format!(
            "version \"{}\" is not a semantic version",
            addon.version
        )));
    }
    if !(1..=API).contains(&addon.api) {
        return Err(invalid(format!(
            "api {} is not supported; this egsob runs api 1 to {API}",
            addon.api
        )));
    }
    Ok(())
}

/// Checks that an add-on of API `api` may have what `script` asks for.
fn check_script(script: &Script, api: u32) -> Result<(), AddonError> {
    if script.account.is_some() && api < 2 {
        return Err(invalid("[script] account needs api 2".to_owned()));
    }
    if script.widevine && script.account.is_none() {
        return Err(invalid("[script] widevine needs an account".to_owned()));
    }
    if script.account_label.is_some() && script.account.is_none() {
        return Err(invalid(
            "[script] account_label needs an account".to_owned(),
        ));
    }
    Ok(())
}

/// Turns a table into a channel; it must give exactly one source, `resolve` needs a script,
/// and `licence` is an HTTPS URL that goes with `url`.
fn channel(table: ChannelTable, has_script: bool) -> Result<Channel, AddonError> {
    let source = match (table.url, table.youtube, table.resolve) {
        (Some(url), None, None) => ChannelSource::Url(url),
        (None, Some(handle), None) => ChannelSource::YouTube(handle),
        (None, None, Some(function)) if has_script => ChannelSource::Resolve(function),
        (None, None, Some(_)) => {
            return Err(invalid(format!(
                "channel \"{}\" uses resolve but there is no [script]",
                table.name
            )));
        }
        _ => {
            return Err(invalid(format!(
                "channel \"{}\": give exactly one of url, youtube and resolve",
                table.name
            )));
        }
    };
    let licence = licence(&table.name, &source, table.licence)?;
    Ok(Channel {
        name: table.name,
        source,
        licence,
        number: table.number,
        group: table.group,
        epg_id: table.epg_id,
    })
}

/// The licence server of the channel `name`, checked.
fn licence(
    name: &str,
    source: &ChannelSource,
    licence: Option<String>,
) -> Result<Option<String>, AddonError> {
    match (&licence, source) {
        (None, _) => Ok(None),
        (Some(url), ChannelSource::Url(_)) if url.starts_with("https://") => Ok(licence),
        (Some(_), ChannelSource::Url(_)) => Err(invalid(format!(
            "channel \"{name}\": licence is not an HTTPS URL"
        ))),
        (Some(_), _) => Err(invalid(format!(
            "channel \"{name}\": licence goes only with url"
        ))),
    }
}

fn invalid(reason: String) -> AddonError {
    AddonError::Invalid(reason)
}
