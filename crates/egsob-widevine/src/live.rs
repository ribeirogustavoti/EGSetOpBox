// SPDX-License-Identifier: GPL-3.0-only
//! Live DASH streams: segments named by their time (`SegmentTemplate` with a
//! `SegmentTimeline`), in a manifest that is read again while the stream plays.

use std::io::Write;
use std::sync::{Mutex, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use crate::WidevineError;
use crate::fetch::Fetcher;
use crate::module::Module;
use crate::mp4::{Protection, clear_init};
use crate::track::decrypt;

mod manifest;
mod pace;

use manifest::error;
pub use manifest::{Representation, Segment, choose, is_live, representations};
use pace::Pace;

/// How many segments before the newest one the stream starts.
const BEHIND: usize = 5;

/// The shortest time between two reads of the manifest, and the pause while nothing is new.
const REFRESH: Duration = Duration::from_millis(1500);
const PAUSE: Duration = Duration::from_millis(250);

/// How long the manifest may fail or have nothing new before the stream ends.
const PATIENCE: Duration = Duration::from_secs(40);

/// The manifest as last read.
struct Timeline {
    read: Instant,
    streams: Vec<Representation>,
}

/// An open live stream.
pub struct Live {
    url: String,
    timeline: Mutex<Timeline>,
    tracks: [LiveTrack; 2],
}

struct LiveTrack {
    id: String,
    init: Vec<u8>,
    protection: Protection,
    /// When the first segment played starts.
    first: u64,
}

impl Live {
    /// Opens the live stream of the manifest `text`, read from `url`.
    ///
    /// # Errors
    ///
    /// What the manifest, the downloads or the init segments report.
    pub fn open(fetcher: &Fetcher, url: &str, text: &str) -> Result<Self, WidevineError> {
        let streams = representations(text, url)?;
        let [video, audio] = choose(&streams)?;
        let at = video.segments.len().saturating_sub(BEHIND);
        let start = video.segments[at].0;
        let from = video.micros(start);
        // The audio segment that starts closest to the video's.
        let sound = (audio.segments.iter())
            .min_by_key(|(time, _)| audio.micros(*time).abs_diff(from))
            .map_or(0, |(time, _)| *time);
        tracing::info!(
            "Widevine live: {} lines, {} kbit/s, audio starts {} us from the video",
            video.height,
            video.bandwidth / 1000,
            audio.micros(sound).abs_diff(from)
        );
        let tracks = [
            LiveTrack::open(fetcher, video, start)?,
            LiveTrack::open(fetcher, audio, sound)?,
        ];
        Ok(Self {
            url: url.to_owned(),
            timeline: Mutex::new(Timeline {
                read: Instant::now(),
                streams,
            }),
            tracks,
        })
    }

    /// The different Widevine boxes of the tracks.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Mp4`] when a track has none.
    pub fn boxes(&self) -> Result<Vec<&[u8]>, WidevineError> {
        let mut boxes = Vec::new();
        for track in &self.tracks {
            let found = (track.protection.pssh.as_deref())
                .ok_or_else(|| crate::mp4::mp4("the stream has no Widevine box"))?;
            if !boxes.contains(&found) {
                boxes.push(found);
            }
        }
        Ok(boxes)
    }

    /// Writes the video or the audio to `out`, clear, until `out` is closed.
    ///
    /// # Errors
    ///
    /// [`WidevineError::Io`] when `out` is closed, or what a download or the module reports.
    pub fn write(
        &self,
        fetcher: &Fetcher,
        module: &Module,
        video: bool,
        out: &mut dyn Write,
    ) -> Result<(), WidevineError> {
        let track = &self.tracks[usize::from(!video)];
        out.write_all(&track.init)?;
        let mut next = track.first;
        let mut news = Instant::now();
        let mut pace = Pace::default();
        loop {
            let (stream, fresh) = self.segments_from(fetcher, &track.id, next);
            if fresh.is_empty() {
                if news.elapsed() > PATIENCE {
                    return Err(error("the live stream has stopped"));
                }
                thread::sleep(PAUSE);
                continue;
            }
            for (time, length) in fresh {
                if time > next {
                    tracing::warn!("Widevine live: {} us missing", stream.micros(time - next));
                }
                let url = stream.url(&stream.media, time);
                let lasts = stream.lasting(length);
                let segment = track.segment(fetcher, module, video, &url, lasts, &mut pace)?;
                out.write_all(&segment)?;
                next = time + length;
            }
            news = Instant::now();
        }
    }

    /// The stream `id` and its segments from `next` on; the manifest is read again when it
    /// has none. A failed read is tried again at the next call.
    fn segments_from(
        &self,
        fetcher: &Fetcher,
        id: &str,
        next: u64,
    ) -> (Representation, Vec<Segment>) {
        let mut timeline = self.timeline.lock().unwrap_or_else(PoisonError::into_inner);
        let found = pick(&timeline.streams, id, next);
        if !found.1.is_empty() || timeline.read.elapsed() < REFRESH {
            return found;
        }
        timeline.read = Instant::now();
        match (fetcher.text(&self.url)).and_then(|text| representations(&text, &self.url)) {
            Ok(streams) => timeline.streams = streams,
            Err(error) => tracing::warn!("Widevine live: {error}"),
        }
        pick(&timeline.streams, id, next)
    }
}

fn pick(streams: &[Representation], id: &str, next: u64) -> (Representation, Vec<Segment>) {
    let stream = (streams.iter().find(|one| one.id == id))
        .cloned()
        .unwrap_or_default();
    let fresh = (stream.segments.iter())
        .filter(|(time, _)| *time >= next)
        .copied()
        .collect();
    (stream, fresh)
}

impl LiveTrack {
    fn open(fetcher: &Fetcher, stream: &Representation, first: u64) -> Result<Self, WidevineError> {
        let mut init = fetcher.whole(&stream.url(&stream.init, 0))?;
        let protection = clear_init(&mut init)?;
        Ok(Self {
            id: stream.id.clone(),
            init,
            protection,
            first,
        })
    }

    /// The segment at `url`, clear; `pace` tells when it took longer than it `lasts`.
    fn segment(
        &self,
        fetcher: &Fetcher,
        module: &Module,
        video: bool,
        url: &str,
        lasts: Duration,
        pace: &mut Pace,
    ) -> Result<Vec<u8>, WidevineError> {
        let asked = Instant::now();
        let mut segment = fetcher.whole(url)?;
        let came = Instant::now();
        decrypt(module, &self.protection, video, &mut segment)?;
        let ready = Instant::now();
        if let Some(slow) = pace.warning(ready, lasts, came - asked, ready - came) {
            tracing::warn!("Widevine live: {slow} (video: {video})");
        }
        Ok(segment)
    }
}
