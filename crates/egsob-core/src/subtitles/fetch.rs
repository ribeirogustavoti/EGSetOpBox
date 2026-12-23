// SPDX-License-Identifier: GPL-3.0-only
//! A subtitle found online, fetched on a background thread: from the files kept on disk,
//! else downloaded and kept (the last 50), within `OpenSubtitles`' daily limit, logged in
//! with the box's account when it has one.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;

use egsob_catalog::Stremio;
use egsob_subtitles::{
    Download, MAX_SUBTITLES, OPENSUBTITLES_API, OpenSubtitles, SUBTITLES_DIR, SubtitleCache,
};

use super::{OPENSUBTITLES_KEY, OnlineSubtitle, SubtitleSource, USER_AGENT};
use crate::log;
use crate::store::Store;

/// What fetching a subtitle gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fetched {
    /// Its file on disk.
    File(PathBuf),
    /// `OpenSubtitles`' downloads of the day are used up, until this time.
    Limit(String),
    /// It could not be fetched, and why.
    Failed(String),
}

/// The box's `OpenSubtitles` key and account, as the store has them.
#[derive(Default)]
struct Account {
    key: Option<String>,
    login: Option<(String, String)>,
}

/// The fetch on its thread.
pub struct SubtitleFetch {
    receiver: Receiver<Fetched>,
}

impl SubtitleFetch {
    /// Starts fetching `subtitle` into the box's subtitle folder, with the key and the
    /// account in `store`.
    #[must_use]
    pub fn start(store: Option<&Store>, subtitle: &OnlineSubtitle) -> Self {
        Self::start_in(Path::new(SUBTITLES_DIR), store, subtitle)
    }

    /// As [`SubtitleFetch::start`], into `dir`.
    #[must_use]
    pub fn start_in(dir: &Path, store: Option<&Store>, subtitle: &OnlineSubtitle) -> Self {
        let secret = |name| store.and_then(|store| store.secret(name).ok().flatten());
        let user = secret("opensubtitles.username");
        let account = Account {
            key: secret(OPENSUBTITLES_KEY),
            login: user.zip(secret("opensubtitles.password")),
        };
        let (sender, receiver) = mpsc::channel();
        let cache = SubtitleCache::new(dir, MAX_SUBTITLES);
        let source = subtitle.source.clone();
        thread::spawn(move || {
            // Nobody waits any more when the video ended.
            sender.send(fetch(&cache, &account, &source)).ok();
        });
        Self { receiver }
    }

    /// What the fetch gave, once it ended.
    #[must_use]
    pub fn poll(&self) -> Option<Fetched> {
        self.receiver.try_recv().ok()
    }
}

/// The file of `source`: kept, or downloaded and kept.
fn fetch(cache: &SubtitleCache, account: &Account, source: &SubtitleSource) -> Fetched {
    let key = cache_key(source);
    if let Some(path) = cache.get(&key) {
        return Fetched::File(path);
    }
    let text = match source {
        SubtitleSource::OpenSubtitles(file_id) => match download(account, *file_id) {
            Ok(Download::File(text)) => text,
            Ok(Download::Limit(until)) => return Fetched::Limit(until),
            Err(reason) => return Fetched::Failed(reason),
        },
        SubtitleSource::Stremio { addon, url } => {
            let text = Stremio::new(addon).map(|addon| addon.subtitle_file(url));
            match text {
                Some(Ok(text)) => text,
                Some(Err(error)) => return Fetched::Failed(error.to_string()),
                None => return Fetched::Failed("not a Stremio add-on".to_owned()),
            }
        }
    };
    cache
        .put(&key, &text)
        .map_or_else(|error| Fetched::Failed(error.to_string()), Fetched::File)
}

/// `OpenSubtitles`' file `file_id`, logged in first when the box has an account (a login
/// that fails writes a warning and the download counts on the key).
fn download(account: &Account, file_id: u64) -> Result<Download, String> {
    let Some(key) = &account.key else {
        return Err("no OpenSubtitles API key".to_owned());
    };
    let mut api = OpenSubtitles::new(OPENSUBTITLES_API, key, USER_AGENT);
    if let Some((user, password)) = &account.login
        && let Err(error) = api.login(user, password)
    {
        log::warn(&format!("opensubtitles: {error}"));
    }
    api.download(file_id).map_err(|error| error.to_string())
}

/// The name `source`'s file is kept under.
pub(crate) fn cache_key(source: &SubtitleSource) -> String {
    match source {
        SubtitleSource::OpenSubtitles(file_id) => format!("opensubtitles-{file_id}"),
        SubtitleSource::Stremio { url, .. } => {
            let mut hasher = DefaultHasher::new();
            url.hash(&mut hasher);
            format!("stremio-{:016x}", hasher.finish())
        }
    }
}
