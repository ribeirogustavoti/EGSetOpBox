// SPDX-License-Identifier: GPL-3.0-only
//! What the splash says (Chat Master D-406): the item loading, and whether it waits for the
//! box's clock (D-435), or nothing while the box starts.

use egsob_core::widevine_waits_for_clock;

use super::tile::{hue, initials};
use crate::autoplay::AutoPlay;
use crate::ui::{Placeholder, SplashView};

/// Sets what `autoplay` loads on the splash.
pub(super) fn show(window: &Placeholder, autoplay: &AutoPlay) {
    let waits = widevine_waits_for_clock();
    let splash = autoplay.loading().map(|title| view(title, waits));
    window.set_splash(splash.unwrap_or_default());
}

/// The splash while the item `title` loads, with its tile; `waits` for the box's clock.
fn view(title: &str, waits: bool) -> SplashView {
    SplashView {
        title: title.into(),
        initials: initials(title).into(),
        hue: hue(title),
        waits_for_clock: waits,
    }
}

#[cfg(test)]
mod tests;
