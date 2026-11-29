// SPDX-License-Identifier: GPL-3.0-only
//! Playback service: the box's one player and its video surface (Chat Master D-181).

use egsob_player::{Player, PlayerConfig, PlayerEvent, VideoRenderer};

use crate::error::CoreError;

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

/// The box's single player for the TV, kept for the whole process.
#[derive(Clone, Copy)]
pub struct Playback {
    player: &'static Player,
}

impl Playback {
    /// Creates the TV player (`vo=libmpv`, `ao=alsa`, `hwdec=no`). Call it once per process:
    /// the player is never dropped, so that video surfaces can borrow it.
    ///
    /// # Errors
    ///
    /// When libmpv cannot be created.
    pub fn start() -> Result<Self, CoreError> {
        let player = Player::new(&PlayerConfig::tv()).map_err(CoreError::service)?;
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
        self.player.load(url).map_err(CoreError::service)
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

    /// Playback position in seconds; `None` when mpv has no position.
    #[must_use]
    pub fn position(self) -> Option<f64> {
        self.player.time_pos()
    }

    /// Duration in seconds; `None` for live streams or when nothing is loaded.
    #[must_use]
    pub fn duration(self) -> Option<f64> {
        self.player.duration()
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
}
