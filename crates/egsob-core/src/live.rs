// SPDX-License-Identifier: GPL-3.0-only
//! Live channels and videos resolved to streams on a background thread (Chat Master D-198,
//! D-231, D-234, D-334), by yt-dlp, by an add-on's script (D-287) or by the Widevine helper
//! (D-354); other HLS and DASH manifests are checked for DRM first (D-309).

use std::path::Path;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Weak};
use std::thread;
use std::time::{Duration, Instant};

use egsob_addons::{ScriptCall, ScriptStream};
use egsob_resolver::{
    Manifest, ResolverError, Tool, ToolPaths, has_drm, resolve_live, resolve_video,
};

use crate::account;
use crate::error::CoreError;
use crate::log;
use crate::tools::STATE_DIR;
use crate::torrent::{self, TorrentSource};
use crate::widevine::{self, WidevineStream};

/// Limit for one yt-dlp run (D-198).
const RESOLVE_TIMEOUT: Duration = Duration::from_secs(30);

/// Limit for each request of a DRM check (D-309).
const DRM_CHECK_TIMEOUT: Duration = Duration::from_secs(10);

/// The reason a stream that asks for DRM is not played (D-309).
pub const DRM_REASON: &str = "DRM-protected – not playable";

/// A stream the player can play: the video URL and, when it is separate, the audio URL.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stream {
    /// The video stream, with the audio when `audio` is `None`.
    pub video: String,
    /// The separate audio stream, if any.
    pub audio: Option<String>,
    /// What the player sends with it.
    pub headers: Headers,
}

/// The `User-Agent` and `Referer` an add-on's script names for its stream (D-465); `None`
/// keeps the player's own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Headers {
    /// The `User-Agent` header.
    pub user_agent: Option<String>,
    /// The `Referer` header.
    pub referer: Option<String>,
}

/// An add-on channel whose stream its script's `resolve` function gives at play time.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AddonScript {
    pub(crate) call: ScriptCall,
    /// The account that the script may read.
    pub(crate) account: Option<String>,
    /// Whether its streams are protected by Widevine.
    pub(crate) widevine: bool,
}

/// A live channel being resolved on its own thread. Dropping it abandons the result.
pub struct LiveResolve {
    receiver: Receiver<Result<Stream, CoreError>>,
    /// Goes with the resolve, so its thread can tell that nobody waits any more.
    _wanted: Arc<()>,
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
        Self::spawn(state_dir, Page::Live(handle.to_owned()))
    }

    /// Starts resolving the video `id` (a Stremio stream's `ytId`, D-334) with the box's
    /// yt-dlp and deno.
    #[must_use]
    pub fn start_video(id: &str) -> Self {
        Self::start_video_in(Path::new(STATE_DIR), id)
    }

    /// Like [`LiveResolve::start_video`], with the tools in `state_dir`.
    #[must_use]
    pub fn start_video_in(state_dir: &Path, id: &str) -> Self {
        Self::spawn(state_dir, Page::Video(id.to_owned()))
    }

    /// Resolves `page` with the tools in `state_dir` on its own thread.
    fn spawn(state_dir: &Path, page: Page) -> Self {
        let paths = ToolPaths::new(state_dir);
        Self::run(move |_| resolve(&paths, &page))
    }

    /// Runs `work` on its own thread; what it is given has no owner left once the resolve is
    /// abandoned.
    fn run(work: impl FnOnce(&Weak<()>) -> Result<Stream, CoreError> + Send + 'static) -> Self {
        let (sender, receiver) = mpsc::channel();
        let wanted = Arc::new(());
        let seen = Arc::downgrade(&wanted);
        thread::spawn(move || {
            // The receiver is gone when the resolve was abandoned; the result is not needed.
            sender.send(work(&seen)).ok();
        });
        Self {
            receiver,
            _wanted: wanted,
        }
    }

    /// Starts running the add-on script of `script`; a `yt:` result is then resolved with
    /// yt-dlp as for [`LiveResolve::start`]. Errors read `add-on <id>: <reason>`.
    #[must_use]
    pub fn start_script(script: &AddonScript) -> Self {
        Self::start_script_in(Path::new(STATE_DIR), script)
    }

    /// Like [`LiveResolve::start_script`], with the tools and the accounts in `state_dir`.
    #[must_use]
    pub fn start_script_in(state_dir: &Path, script: &AddonScript) -> Self {
        let (state_dir, script) = (state_dir.to_owned(), script.clone());
        Self::run(move |wanted| resolve_script(&state_dir, &script, wanted))
    }

    /// Whether `url` is checked for DRM before it plays: an `http(s)` URL ending in `.m3u8`
    /// or `.mpd`.
    #[must_use]
    pub fn checks(url: &str) -> bool {
        Manifest::of(url).is_some()
    }

    /// Starts checking the manifest at `url` for DRM; the stream is `url` itself, or an error
    /// reading [`DRM_REASON`] when it asks for DRM. A check that fails gives the stream, so
    /// the player reports its own error (D-309).
    #[must_use]
    pub fn start_url(url: &str) -> Self {
        let url = url.to_owned();
        Self::run(move |_| {
            check_drm(&url)?;
            Ok(Stream {
                video: url,
                ..Stream::default()
            })
        })
    }

    /// Starts opening the Widevine stream `stream` with the box's module (D-354).
    #[must_use]
    pub fn start_widevine(stream: &WidevineStream) -> Self {
        Self::start_widevine_with(widevine::module_path(), stream)
    }

    /// Like [`LiveResolve::start_widevine`], with the module at `module`.
    #[must_use]
    pub fn start_widevine_with(module: &Path, stream: &WidevineStream) -> Self {
        let (module, stream) = (module.to_owned(), stream.clone());
        Self::run(move |wanted| widevine::open(&module, &stream, wanted))
    }

    /// Starts opening the torrent `source` (D-420); the stream is its local address.
    #[must_use]
    pub fn start_torrent(source: &TorrentSource) -> Self {
        let source = source.clone();
        Self::run(move |wanted| torrent::open(&source, wanted))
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

/// What yt-dlp resolves: a channel's live stream, by handle, or a video, by id.
enum Page {
    Live(String),
    Video(String),
}

/// Runs yt-dlp for `page`; a missing yt-dlp is reported as not installed yet.
fn resolve(paths: &ToolPaths, page: &Page) -> Result<Stream, CoreError> {
    let yt_dlp = paths.binary(Tool::YtDlp);
    if !yt_dlp.exists() {
        return Err(CoreError::message("yt-dlp is not installed yet"));
    }
    let deno = paths.binary(Tool::Deno);
    let live = match page {
        Page::Live(handle) => resolve_live(&yt_dlp, &deno, handle, RESOLVE_TIMEOUT),
        Page::Video(id) => resolve_video(&yt_dlp, &deno, id, RESOLVE_TIMEOUT),
    }
    .map_err(CoreError::service)?;
    Ok(Stream {
        video: live.video,
        audio: live.audio,
        ..Stream::default()
    })
}

/// Runs `script`, writing how long it took; a URL plays as it is, a video channel goes through yt-dlp and a protected
/// stream through the Widevine helper.
fn resolve_script(
    state_dir: &Path,
    script: &AddonScript,
    wanted: &Weak<()>,
) -> Result<Stream, CoreError> {
    let start = Instant::now();
    let result = account::run(state_dir, script);
    let ScriptCall { id, function, .. } = &script.call;
    log::info(&format!("add-on {id}: {function} {}", log::took(start)));
    let (stream, licence, headers) = result?;
    match (stream, licence) {
        (ScriptStream::Url(manifest), Some(licence)) => {
            let stream = WidevineStream { manifest, licence };
            widevine::open(widevine::module_path(), &stream, wanted)
        }
        (ScriptStream::Url(video), None) => {
            check_drm(&video)?;
            let headers = Headers {
                user_agent: headers.user_agent,
                referer: headers.referer,
            };
            Ok(Stream {
                video,
                audio: None,
                headers,
            })
        }
        (ScriptStream::YouTube(handle), _) => {
            resolve(&ToolPaths::new(state_dir), &Page::Live(handle))
        }
    }
}

/// An error reading [`DRM_REASON`] when `url` is a manifest that asks for DRM; a failed check
/// is only logged.
fn check_drm(url: &str) -> Result<(), CoreError> {
    let Some(manifest) = Manifest::of(url) else {
        return Ok(());
    };
    match has_drm(url, manifest, DRM_CHECK_TIMEOUT) {
        Ok(true) => Err(CoreError::message(DRM_REASON)),
        Ok(false) => Ok(()),
        // Without the address, which can hold a token (D-399, D-411).
        Err(ResolverError::Http { message, .. }) => {
            log::warn(&format!("DRM check: {message}"));
            Ok(())
        }
        Err(error) => {
            log::warn(&format!("DRM check: {error}"));
            Ok(())
        }
    }
}
