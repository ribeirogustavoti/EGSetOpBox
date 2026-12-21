// SPDX-License-Identifier: GPL-3.0-only
//! The programme guide (Chat Master D-311): the feed is downloaded at start and every 24 h
//! on a background thread, and the programmes of the add-on channels with a guide id are
//! stored; on failure the last stored guide stays.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

use egsob_data::{ChannelGuide, GuideProgramme};
use egsob_epg::download_guide;

use crate::channels::Channel;
use crate::error::CoreError;
use crate::log;
use crate::store::Store;
use crate::tools::STATE_DIR;

/// The guide feed, replaced every day by the `epg` workflow (D-310).
pub const GUIDE_URL: &str =
    "https://github.com/ribeirogustavoti/EGSetOpBox/releases/download/epg/guide.xml.gz";

/// Limit for the guide download.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_mins(1);

/// Time between two guide downloads.
const REFRESH: Duration = Duration::from_hours(24);

/// How far ahead the next programme is looked for: a day, in seconds.
const AHEAD: i64 = 24 * 3_600;

/// One programme of a channel; times are Unix seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Programme {
    /// When it starts.
    pub start: i64,
    /// When it ends.
    pub stop: i64,
    /// Its title.
    pub title: String,
    /// Its description, if any.
    pub description: Option<String>,
}

impl Programme {
    /// How much of it has gone by at `at` (Unix seconds), from 0 to 1.
    #[must_use]
    #[expect(
        clippy::cast_precision_loss,
        reason = "a programme's length in seconds fits in f64"
    )]
    pub fn share(&self, at: i64) -> f64 {
        let length = (self.stop - self.start).max(1);
        ((at - self.start) as f64 / length as f64).clamp(0.0, 1.0)
    }
}

/// What the stored guide has on a channel at a moment (M11).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OnAir {
    /// The programme on.
    pub now: Option<Programme>,
    /// The first one that starts later, within a day.
    pub next: Option<Programme>,
}

impl Store {
    /// The programme on `channel` at `at` (Unix seconds) and the next one, from the stored
    /// guide (M11).
    ///
    /// # Errors
    ///
    /// When the database cannot be read.
    pub fn on_air(&self, channel: &Channel, at: i64) -> Result<OnAir, CoreError> {
        let mut on_air = OnAir::default();
        for programme in self.programmes(channel, at, at + AHEAD)? {
            if programme.start > at {
                on_air.next = Some(programme);
                break;
            }
            on_air.now.get_or_insert(programme);
        }
        Ok(on_air)
    }
}

/// An add-on channel whose manifest gives its id in the guide feed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideChannel {
    pub(crate) addon: String,
    pub(crate) name: String,
    pub(crate) epg_id: String,
}

/// The guide downloads running on their own thread.
pub struct GuideUpdates {
    receiver: Receiver<usize>,
}

impl GuideUpdates {
    /// Starts downloading the guide feed for `channels` now and every 24 h, into the store
    /// in `/var/lib/egsob`.
    #[must_use]
    pub fn start(channels: Vec<GuideChannel>) -> Self {
        Self::start_from(GUIDE_URL, Path::new(STATE_DIR), channels)
    }

    /// Like [`GuideUpdates::start`], from `url` into the store in `state_dir`. Each update
    /// writes `guide ready (<count> programmes) in 3.21 s` (D-436) or `warning: guide: <reason>`.
    #[must_use]
    pub fn start_from(url: &str, state_dir: &Path, channels: Vec<GuideChannel>) -> Self {
        let (sender, receiver) = mpsc::channel();
        let url = url.to_owned();
        let state_dir: PathBuf = state_dir.to_owned();
        thread::spawn(move || {
            loop {
                let start = Instant::now();
                let result = Store::open_in(&state_dir)
                    .and_then(|store| update_guide(&store, &url, &channels));
                match result {
                    Ok(count) => {
                        let took = log::took(start);
                        log::info(&format!("guide ready ({count} programmes) {took}"));
                        if sender.send(count).is_err() {
                            return;
                        }
                    }
                    Err(error) => log::warn(&format!("guide: {error}")),
                }
                thread::sleep(REFRESH);
            }
        });
        Self { receiver }
    }

    /// Whether a new guide was stored since the last call.
    #[must_use]
    pub fn updated(&self) -> bool {
        self.receiver.try_iter().count() > 0
    }
}

/// Downloads the guide at `url` and replaces the programmes of `channels` in `store`; the
/// number of programmes stored.
///
/// # Errors
///
/// When the download or the guide fails, or the store cannot be written; the stored guide
/// is kept then.
pub fn update_guide(
    store: &Store,
    url: &str,
    channels: &[GuideChannel],
) -> Result<usize, CoreError> {
    let ids: Vec<&str> = channels
        .iter()
        .map(|channel| channel.epg_id.as_str())
        .collect();
    let programmes = download_guide(url, &ids, DOWNLOAD_TIMEOUT).map_err(CoreError::service)?;
    let per_channel: Vec<Vec<GuideProgramme>> = (channels.iter())
        .map(|channel| {
            (programmes.iter())
                .filter(|programme| programme.channel == channel.epg_id)
                .map(|programme| GuideProgramme {
                    start: programme.start,
                    stop: programme.stop,
                    title: programme.title.clone(),
                    description: programme.description.clone(),
                })
                .collect()
        })
        .collect();
    let guide: Vec<ChannelGuide<'_>> = (channels.iter().zip(&per_channel))
        .map(|(channel, programmes)| ChannelGuide {
            addon: &channel.addon,
            name: &channel.name,
            programmes,
        })
        .collect();
    store.replace_guide(&guide)
}
