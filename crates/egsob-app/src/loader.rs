// SPDX-License-Identifier: GPL-3.0-only
//! Starts the player on an item's source: at once for a URL, after a background resolve for a
//! live channel, a video or an add-on script (Chat Master D-235, D-287, D-334), after a DRM
//! check for an HLS or DASH manifest (D-309).

use egsob_core::{DRM_REASON, LiveResolve, Playback, TestSource, log};

/// The resolve of the current live item, while it runs, and the item's title.
#[derive(Default)]
pub struct Loader {
    resolving: Option<LiveResolve>,
    title: String,
}

impl Loader {
    /// Starts `source` of the item `title`, dropping any resolve still running. A URL is
    /// loaded at once, a manifest after its DRM check; for a live channel the current item is
    /// stopped and the resolve starts. The reason when it cannot start.
    pub fn start(
        &mut self,
        title: &str,
        source: TestSource,
        playback: Playback,
    ) -> Result<(), String> {
        self.resolving = None;
        title.clone_into(&mut self.title);
        match source {
            TestSource::Url(url) if LiveResolve::checks(&url) => {
                self.resolving = Some(LiveResolve::start_url(&url));
                playback.stop()
            }
            TestSource::Url(url) => playback.load(&url),
            TestSource::YouTube(handle) => {
                self.resolving = Some(LiveResolve::start(&handle));
                playback.stop()
            }
            TestSource::Script(script) => {
                self.resolving = Some(LiveResolve::start_script(&script));
                playback.stop()
            }
            TestSource::Widevine(stream) => {
                self.resolving = Some(LiveResolve::start_widevine(&stream));
                playback.stop()
            }
            TestSource::Video(id) => {
                self.resolving = Some(LiveResolve::start_video(&id));
                playback.stop()
            }
            TestSource::Torrent(torrent) => {
                self.resolving = Some(LiveResolve::start_torrent(&torrent));
                playback.stop()
            }
        }
        .map_err(|error| error.to_string())
    }

    /// Loads the stream once the resolve has finished. The reason when the resolve or the load
    /// failed; `Ok` while the resolve runs or when there is none. A stream with DRM writes
    /// `<title>: DRM-protected`.
    pub fn poll(&mut self, playback: Playback) -> Result<(), String> {
        let Some(result) = self.resolving.as_ref().and_then(LiveResolve::poll) else {
            return Ok(());
        };
        self.resolving = None;
        let result = result
            .and_then(|stream| playback.load_stream(&stream))
            .map_err(|error| error.to_string());
        if result.as_ref().is_err_and(|reason| reason == DRM_REASON) {
            log::warn(&format!("{}: DRM-protected", self.title));
        }
        result
    }
}
