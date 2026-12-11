// SPDX-License-Identifier: GPL-3.0-only
//! Video output through libmpv's OpenGL render API (Chat Master D-180).

use std::ffi::c_void;
use std::ptr;

use khronos_egl as egl;
use libmpv2::render::{OpenGLInitParams, RenderContext, RenderParam, RenderParamApiType};

use crate::error::PlayerError;
use crate::player::Player;

/// EGL instance that libmpv uses to look up OpenGL functions.
type Egl = egl::Instance<egl::Static>;

/// Draws a player's video with OpenGL into the current EGL context.
///
/// Create, use and drop it on the thread whose OpenGL context is current.
pub struct VideoRenderer<'a> {
    context: RenderContext<'a>,
}

impl<'a> VideoRenderer<'a> {
    /// Creates libmpv's OpenGL render context for `player`.
    ///
    /// `on_update` is called, from any thread, when mpv has a new frame to draw.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Render`] when libmpv cannot create the render context.
    pub fn new(
        player: &'a Player,
        on_update: impl Fn() + Send + 'static,
    ) -> Result<Self, PlayerError> {
        let params = [
            RenderParam::ApiType(RenderParamApiType::OpenGl),
            RenderParam::InitParams(OpenGLInitParams {
                get_proc_address,
                ctx: egl::Instance::new(egl::Static),
            }),
        ];
        let mut context = player
            .mpv()
            .create_render_context(params)
            .map_err(PlayerError::Render)?;
        context.set_update_callback(on_update);
        Ok(Self { context })
    }

    /// Draws the current video frame into framebuffer 0 (the window), `width` × `height` pixels.
    ///
    /// # Errors
    ///
    /// [`PlayerError::Render`] when libmpv cannot draw the frame.
    pub fn render(&self, width: i32, height: i32) -> Result<(), PlayerError> {
        self.context
            .render::<Egl>(0, width, height, true)
            .map_err(PlayerError::Render)
    }

    /// Tells mpv that the frame drawn last went to the display (Chat Master D-242).
    ///
    /// Call it after every buffer swap, or never: mpv expects regular reports once it gets one.
    pub fn report_swap(&self) {
        self.context.report_swap();
    }
}

/// Looks up an OpenGL or EGL function for libmpv; null when EGL does not know it.
fn get_proc_address(egl: &Egl, name: &str) -> *mut c_void {
    egl.get_proc_address(name)
        .map_or(ptr::null_mut(), |function| function as *mut c_void)
}
