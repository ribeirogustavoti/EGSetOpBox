// SPDX-License-Identifier: GPL-3.0-only
//! Draws libmpv's video under the Slint scene (Chat Master D-182).

use egsob_core::{Playback, VideoSurface, log};
use slint::{ComponentHandle, GraphicsAPI, RenderingState, SetRenderingNotifierError, Weak};

/// Draws `playback`'s video under every frame of `component`'s window.
///
/// The video surface is created when the window's OpenGL context is set up and dropped at
/// teardown; mpv asks for a redraw when it has a new frame, and is told when each frame goes to
/// the display (Chat Master D-242). Errors go to stderr (journald).
///
/// # Errors
///
/// When Slint cannot install the rendering notifier.
pub fn attach<C: ComponentHandle + 'static>(
    component: &C,
    playback: Playback,
) -> Result<(), SetRenderingNotifierError> {
    let weak = component.as_weak();
    let mut surface: Option<VideoSurface> = None;
    component
        .window()
        .set_rendering_notifier(move |state, api| match state {
            RenderingState::RenderingSetup => surface = create_surface(playback, api, weak.clone()),
            RenderingState::BeforeRendering => draw(surface.as_ref(), &weak),
            RenderingState::AfterRendering => report_swap(surface.as_ref()),
            RenderingState::RenderingTeardown => surface = None,
            _ => {}
        })
}

/// Creates the video surface when Slint renders with OpenGL.
fn create_surface<C: ComponentHandle + 'static>(
    playback: Playback,
    api: &GraphicsAPI<'_>,
    weak: Weak<C>,
) -> Option<VideoSurface> {
    if !matches!(api, GraphicsAPI::NativeOpenGL { .. }) {
        log::warn("video disabled: the Slint renderer does not use OpenGL");
        return None;
    }
    let on_frame = move || {
        if let Err(error) =
            weak.upgrade_in_event_loop(|component| component.window().request_redraw())
        {
            log::warn(&format!("video redraw: {error}"));
        }
    };
    match playback.video_surface(on_frame) {
        Ok(surface) => Some(surface),
        Err(error) => {
            log::warn(&format!("video disabled: {error}"));
            None
        }
    }
}

/// Draws the current video frame at the window's size, before Slint draws the scene.
fn draw<C: ComponentHandle + 'static>(surface: Option<&VideoSurface>, weak: &Weak<C>) {
    let (Some(surface), Some(component)) = (surface, weak.upgrade()) else {
        return;
    };
    let size = component.window().size();
    if let Err(error) = surface.draw(size.width, size.height) {
        log::warn(&format!("video frame: {error}"));
    }
}

/// Tells mpv that the frame goes to the display. Slint has no hook after the buffer swap;
/// `AfterRendering` comes just before it, for every frame the window presents.
fn report_swap(surface: Option<&VideoSurface>) {
    if let Some(surface) = surface {
        surface.report_swap();
    }
}
