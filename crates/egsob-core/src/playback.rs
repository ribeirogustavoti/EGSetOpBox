// SPDX-License-Identifier: GPL-3.0-only
//! Playback service: the box's one player and its video surface (Chat Master D-181).

mod audio;
#[cfg(test)]
mod tests;
mod tracks;

pub use tracks::{SUBTITLE_SIZE_SETTING, SubtitleSize, Track, TrackKind};

use egsob_player::{Margins, Player, PlayerConfig, PlayerEvent, StreamHeaders, VideoRenderer};

use crate::error::CoreError;
use crate::live::Stream;
use crate::torrent;

/// mpv's message level until the box's own is known: the box's default, info (Chat Master
/// D-268, D-426).
const START_LOG_LEVEL: &str = "info";

/// Where the video shows in the window, in pixels: a picture in a corner (D-438).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picture {
    /// Its left and top edges.
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// What happened to the item that is playing (Chat Master D-187).
#[derive(Debug)]
pub enum PlaybackEvent {
    /// The item was opened and plays.
    Started,
    /// The item played to its end.
    Ended,
    /// The item could not be opened or played.
    Failed(CoreError),
}

/// Frame counters of the playing video (Chat Master D-204). They can go back to 0, e.g. on a
/// new item or a seek.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrameStats {
    /// Frames the decoder dropped.
    pub decoder_dropped: i64,
    /// Late frames the video output dropped.
    pub output_dropped: i64,
    /// Measured frame rate of the decoded video; `None` until it is measured.
    pub fps: Option<f64>,
}

/// The box's single player for the TV, kept for the whole process.
#[derive(Clone, Copy)]
pub struct Playback {
    player: &'static Player,
}

impl Playback {
    /// Creates the TV player (`vo=libmpv`, `ao=alsa`, `hwdec=no`), with mpv's messages at the
    /// box's default level, info, until [`Playback::set_log_level`] changes it. Call it once
    /// per process: the player is never dropped, so that video surfaces can borrow it.
    ///
    /// # Errors
    ///
    /// When libmpv cannot be created.
    pub fn start() -> Result<Self, CoreError> {
        let config = PlayerConfig {
            log_level: START_LOG_LEVEL.to_owned(),
            ..PlayerConfig::tv()
        };
        let player = Player::new(&config).map_err(CoreError::service)?;
        Ok(Self {
            player: Box::leak(Box::new(player)),
        })
    }

    /// Starts playing `url` (a file path, or an HTTP or HLS URL), replacing the current item.
    ///
    /// # Errors
    ///
    /// When libmpv rejects the command.
    pub fn load(self, url: &str) -> Result<(), CoreError> {
        torrent::release_unless(Some(url));
        self.player.load(url).map_err(CoreError::service)
    }

    /// Starts playing a resolved live `stream`, with its separate audio when it has one and
    /// the headers its add-on names, replacing the current item (Chat Master D-232, D-234,
    /// D-465).
    ///
    /// # Errors
    ///
    /// When libmpv rejects the command.
    pub fn load_stream(self, stream: &Stream) -> Result<(), CoreError> {
        torrent::release_unless(Some(&stream.video));
        let headers = StreamHeaders {
            user_agent: stream.headers.user_agent.clone(),
            referer: stream.headers.referer.clone(),
        };
        let audio = stream.audio.as_deref();
        (self
            .player
            .load_with_headers(&stream.video, audio, &headers))
        .map_err(CoreError::service)
    }

    /// Returns the next playback event without waiting, or `None` when there is none.
    #[must_use]
    pub fn next_event(self) -> Option<PlaybackEvent> {
        self.player.next_event().map(|event| match event {
            PlayerEvent::Started => PlaybackEvent::Started,
            PlayerEvent::Ended => PlaybackEvent::Ended,
            PlayerEvent::Failed(error) => PlaybackEvent::Failed(CoreError::service(error)),
        })
    }

    /// Writes mpv's messages at the box's log `level` (`error`, `warn`, `info` or `debug`)
    /// from now on (Chat Master D-426).
    ///
    /// # Errors
    ///
    /// When libmpv rejects the level.
    pub fn set_log_level(self, level: &str) -> Result<(), CoreError> {
        self.player.set_log_level(level).map_err(CoreError::service)
    }

    /// Shows the video in `picture` of a window of `window` pixels (width, height), or in the
    /// whole window with `None` (D-438).
    ///
    /// # Errors
    ///
    /// When the picture is not inside the window, or libmpv rejects it.
    pub fn show_in(self, picture: Option<Picture>, window: (u32, u32)) -> Result<(), CoreError> {
        let margins = match picture {
            Some(picture) => margins(picture, window)?,
            None => Margins::default(),
        };
        self.player.set_margins(margins).map_err(CoreError::service)
    }

    /// Pauses (`true`) or resumes (`false`) playback.
    ///
    /// # Errors
    ///
    /// When libmpv rejects the change.
    pub fn set_pause(self, paused: bool) -> Result<(), CoreError> {
        self.player.set_pause(paused).map_err(CoreError::service)
    }

    /// Whether playback is paused.
    ///
    /// # Errors
    ///
    /// When libmpv cannot read the pause state.
    pub fn is_paused(self) -> Result<bool, CoreError> {
        self.player.is_paused().map_err(CoreError::service)
    }

    /// Seeks by `seconds` from the current position (negative = back), to the nearest keyframe.
    ///
    /// # Errors
    ///
    /// When nothing is playing or libmpv rejects the seek.
    pub fn seek_relative(self, seconds: f64) -> Result<(), CoreError> {
        self.player
            .seek_relative(seconds)
            .map_err(CoreError::service)
    }

    /// Seeks to `seconds` from the start, to the nearest keyframe (a title resumed, D-335).
    ///
    /// # Errors
    ///
    /// When nothing is playing or libmpv rejects the seek.
    pub fn seek_to(self, seconds: f64) -> Result<(), CoreError> {
        self.player.seek_to(seconds).map_err(CoreError::service)
    }

    /// Playback position in seconds; `None` when mpv has no position.
    #[must_use]
    pub fn position(self) -> Option<f64> {
        self.player.time_pos()
    }

    /// Duration in seconds; `None` when nothing is loaded or mpv does not know it. Live
    /// streams can have one too: tell them with [`Playback::is_live`].
    #[must_use]
    pub fn duration(self) -> Option<f64> {
        self.player.duration()
    }

    /// Whether the current item is a live stream, in which mpv cannot seek (Chat Master D-239).
    #[must_use]
    pub fn is_live(self) -> bool {
        self.player.is_live()
    }

    /// How full the buffer is, 0 to 100 %, while playback waits for data; `None` while it
    /// plays or nothing is loaded (D-422).
    #[must_use]
    pub fn buffering(self) -> Option<u8> {
        self.player.buffering()
    }

    /// Stops playback and clears the current item.
    ///
    /// # Errors
    ///
    /// When libmpv rejects the command.
    pub fn stop(self) -> Result<(), CoreError> {
        torrent::release_unless(None);
        self.player.stop().map_err(CoreError::service)
    }

    /// Frame statistics of the playing video; `None` when no video plays.
    #[must_use]
    pub fn frame_stats(self) -> Option<FrameStats> {
        self.player.frame_stats().map(|stats| FrameStats {
            decoder_dropped: stats.decoder_dropped,
            output_dropped: stats.output_dropped,
            fps: stats.fps,
        })
    }

    /// Creates the surface that draws the video with the OpenGL context that is current
    /// on this thread. `on_frame` is called, from any thread, when a new frame is ready.
    ///
    /// # Errors
    ///
    /// When libmpv cannot create its render context.
    pub fn video_surface(
        self,
        on_frame: impl Fn() + Send + 'static,
    ) -> Result<VideoSurface, CoreError> {
        let renderer = VideoRenderer::new(self.player, on_frame).map_err(CoreError::service)?;
        Ok(VideoSurface { renderer })
    }
}

/// Draws the player's video into the window's framebuffer.
///
/// Use and drop it on the thread whose OpenGL context created it.
pub struct VideoSurface {
    renderer: VideoRenderer<'static>,
}

impl VideoSurface {
    /// Draws the current video frame over the whole `width` × `height` window.
    ///
    /// # Errors
    ///
    /// When libmpv cannot draw the frame.
    pub fn draw(&self, width: u32, height: u32) -> Result<(), CoreError> {
        let width = i32::try_from(width).unwrap_or(i32::MAX);
        let height = i32::try_from(height).unwrap_or(i32::MAX);
        self.renderer
            .render(width, height)
            .map_err(CoreError::service)
    }

    /// Tells mpv that the window's frame went to the display (Chat Master D-242). Call it for
    /// every frame the window presents, or never.
    pub fn report_swap(&self) {
        self.renderer.report_swap();
    }
}

/// The space around `picture` in a window of `window` pixels, as shares of the window.
fn margins(picture: Picture, window: (u32, u32)) -> Result<Margins, CoreError> {
    let Picture {
        x,
        y,
        width,
        height,
    } = picture;
    let (right, bottom) = (x.checked_add(width), y.checked_add(height));
    let (Some(right), Some(bottom)) = (right, bottom) else {
        return Err(CoreError::message("the picture is not inside the window"));
    };
    if right > window.0 || bottom > window.1 || window.0 == 0 || window.1 == 0 {
        return Err(CoreError::message("the picture is not inside the window"));
    }
    let share = |pixels: u32, of: u32| f64::from(pixels) / f64::from(of);
    Ok(Margins {
        left: share(x, window.0),
        top: share(y, window.1),
        right: share(window.0 - right, window.0),
        bottom: share(window.1 - bottom, window.1),
    })
}
