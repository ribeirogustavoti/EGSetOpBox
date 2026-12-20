// SPDX-License-Identifier: GPL-3.0-only
//! What the splash says (Chat Master D-406): the item loading, or nothing while the box
//! starts.

use super::tile::{hue, initials};
use crate::autoplay::AutoPlay;
use crate::ui::{Placeholder, SplashView};

/// Sets what `autoplay` loads on the splash.
pub(super) fn show(window: &Placeholder, autoplay: &AutoPlay) {
    window.set_splash(autoplay.loading().map_or_else(SplashView::default, view));
}

/// The splash while the item `title` loads, with its tile.
fn view(title: &str) -> SplashView {
    SplashView {
        title: title.into(),
        initials: initials(title).into(),
        hue: hue(title),
    }
}

#[cfg(test)]
mod tests;
