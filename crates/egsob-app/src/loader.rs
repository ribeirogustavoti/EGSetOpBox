// SPDX-License-Identifier: GPL-3.0-only
//! Starts the player on an item's source: at once for a URL, after a background resolve for a
//! live channel or an add-on script (Chat Master D-235, D-287).

use egsob_core::{LiveResolve, Playback, TestSource};

/// The resolve of the current live item, while it runs.
#[derive(Default)]
pub struct Loader {
    resolving: Option<LiveResolve>,
}

impl Loader {
    /// Starts `source`, dropping any resolve still running. A URL is loaded at once; for a live
    /// channel the current item is stopped and the resolve starts. The reason when it cannot
    /// start.
    pub fn start(&mut self, source: TestSource, playback: Playback) -> Result<(), String> {
        self.resolving = None;
        match source {
            TestSource::Url(url) => playback.load(&url),
            TestSource::YouTube(handle) => {
                self.resolving = Some(LiveResolve::start(&handle));
                playback.stop()
            }
            TestSource::Script(script) => {
                self.resolving = Some(LiveResolve::start_script(&script));
                playback.stop()
            }
        }
        .map_err(|error| error.to_string())
    }

    /// Loads the stream once the resolve has finished. The reason when the resolve or the load
    /// failed; `Ok` while the resolve runs or when there is none.
    pub fn poll(&mut self, playback: Playback) -> Result<(), String> {
        let Some(result) = self.resolving.as_ref().and_then(LiveResolve::poll) else {
            return Ok(());
        };
        self.resolving = None;
        result
            .and_then(|stream| playback.load_stream(&stream))
            .map_err(|error| error.to_string())
    }
}
