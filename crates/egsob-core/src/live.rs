// SPDX-License-Identifier: GPL-3.0-only
//! Live channels resolved to streams on a background thread (Chat Master D-198, D-231, D-234),
//! by yt-dlp or by an add-on's script (D-287).

use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::Duration;

use egsob_addons::{ScriptCall, ScriptStream, run_resolve};
use egsob_resolver::{Tool, ToolPaths, resolve_live};

use crate::error::CoreError;
use crate::tools::STATE_DIR;

/// Limit for one yt-dlp run (D-198).
const RESOLVE_TIMEOUT: Duration = Duration::from_secs(30);

/// A stream the player can play: the video URL and, when it is separate, the audio URL.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stream {
    /// The video stream, with the audio when `audio` is `None`.
    pub video: String,
    /// The separate audio stream, if any.
    pub audio: Option<String>,
}

/// An add-on channel whose stream its script's `resolve` function gives at play time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddonScript {
    pub(crate) call: ScriptCall,
}

/// A live channel being resolved on its own thread. Dropping it abandons the result.
pub struct LiveResolve {
    receiver: Receiver<Result<Stream, CoreError>>,
}

impl LiveResolve {
    /// Starts resolving the live stream of channel `handle` (e.g. `@euronewspt`) with the
    /// box's yt-dlp and deno in `/var/lib/egsob`.
    #[must_use]
    pub fn start(handle: &str) -> Self {
        Self::start_in(Path::new(STATE_DIR), handle)
    }

    /// Like [`LiveResolve::start`], with the tools in `state_dir` instead of `/var/lib/egsob`.
    #[must_use]
    pub fn start_in(state_dir: &Path, handle: &str) -> Self {
        let (sender, receiver) = mpsc::channel();
        let paths = ToolPaths::new(state_dir);
        let handle = handle.to_owned();
        thread::spawn(move || {
            // The receiver is gone when the resolve was abandoned; the result is not needed.
            sender.send(resolve(&paths, &handle)).ok();
        });
        Self { receiver }
    }

    /// Starts running the add-on script of `script`; a `yt:` result is then resolved with
    /// yt-dlp as for [`LiveResolve::start`]. Errors read `add-on <id>: <reason>`.
    #[must_use]
    pub fn start_script(script: &AddonScript) -> Self {
        let (sender, receiver) = mpsc::channel();
        let paths = ToolPaths::new(STATE_DIR);
        let call = script.call.clone();
        thread::spawn(move || {
            // The receiver is gone when the resolve was abandoned; the result is not needed.
            sender.send(resolve_script(&paths, &call)).ok();
        });
        Self { receiver }
    }

    /// The result once the resolve has finished, without waiting; `None` while it runs.
    #[must_use]
    pub fn poll(&self) -> Option<Result<Stream, CoreError>> {
        match self.receiver.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err(CoreError::message(
                "the resolve stopped without a result",
            ))),
        }
    }
}

/// Runs yt-dlp for `handle`; a missing yt-dlp is reported as not installed yet.
fn resolve(paths: &ToolPaths, handle: &str) -> Result<Stream, CoreError> {
    let yt_dlp = paths.binary(Tool::YtDlp);
    if !yt_dlp.exists() {
        return Err(CoreError::message("yt-dlp is not installed yet"));
    }
    let deno = paths.binary(Tool::Deno);
    let live = resolve_live(&yt_dlp, &deno, handle, RESOLVE_TIMEOUT).map_err(CoreError::service)?;
    Ok(Stream {
        video: live.video,
        audio: live.audio,
    })
}

/// Runs the script of `call`; a URL plays as it is, a video channel goes through yt-dlp.
fn resolve_script(paths: &ToolPaths, call: &ScriptCall) -> Result<Stream, CoreError> {
    let stream = run_resolve(call)
        .map_err(|error| CoreError::message(&format!("add-on {}: {error}", call.id)))?;
    match stream {
        ScriptStream::Url(video) => Ok(Stream { video, audio: None }),
        ScriptStream::YouTube(handle) => resolve(paths, &handle),
    }
}
