// SPDX-License-Identifier: GPL-3.0-only
//! The settings screen on the window: opened from the list's last row, its actions and its
//! rows (Chat Master D-269, D-274).

use egsob_core::Action;
use slint::{ModelRc, SharedString, VecModel};

use super::settings::{CATEGORIES, Outcome, SettingsFocus};
use crate::ui::{Placeholder, SettingsRow};

/// The list's last row, which opens the settings screen (D-269).
pub const SETTINGS_TITLE: &str = "Settings";

/// The settings screen's focus while it is open.
#[derive(Debug, Default)]
pub struct SettingsScreen {
    focus: Option<SettingsFocus>,
}

impl SettingsScreen {
    /// Whether the screen is open.
    pub fn is_open(&self) -> bool {
        self.focus.is_some()
    }

    /// Opens the screen on the first category.
    pub fn open(&mut self) {
        self.focus = Some(SettingsFocus::default());
    }

    /// Does `action` on the open screen; Back on the categories closes it.
    pub fn act(&mut self, action: Action) {
        if let Some(focus) = &mut self.focus
            && focus.act(action) == Outcome::Close
        {
            self.focus = None;
        }
    }

    /// The mouse is over category `index` (D-251).
    pub fn hover_category(&mut self, index: i32) {
        if let (Some(focus), Ok(index)) = (&mut self.focus, usize::try_from(index)) {
            focus.hover_category(index);
        }
    }

    /// The mouse is over row `row` of the focused category (D-251).
    pub fn hover_row(&mut self, row: i32) {
        if let (Some(focus), Ok(row)) = (&mut self.focus, usize::try_from(row)) {
            focus.hover_row(row);
        }
    }

    /// Shows the screen on `window` when it is open and `listing` (the list would show).
    pub fn show(&self, window: &Placeholder, listing: bool) {
        let focus = self.focus.as_ref().filter(|_| listing);
        window.set_settings_visible(focus.is_some());
        let Some(focus) = focus else {
            return;
        };
        let names: Vec<SharedString> = CATEGORIES
            .iter()
            .map(|category| category.name().into())
            .collect();
        let rows: Vec<SettingsRow> = (focus.category().labels().iter())
            .map(|label| SettingsRow {
                label: (*label).into(),
                value: SharedString::new(),
            })
            .collect();
        window.set_settings_categories(ModelRc::new(VecModel::from(names)));
        window.set_settings_category(index(focus.category_index()));
        window.set_settings_rows(ModelRc::new(VecModel::from(rows)));
        window.set_settings_in_rows(focus.row().is_some());
        window.set_settings_row(index(focus.row().unwrap_or_default()));
    }
}

/// `value` as a Slint index.
fn index(value: usize) -> i32 {
    i32::try_from(value).unwrap_or_default()
}
