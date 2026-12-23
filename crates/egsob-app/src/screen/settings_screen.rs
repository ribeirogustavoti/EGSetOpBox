// SPDX-License-Identifier: GPL-3.0-only
//! The settings screen on the window, and the Add-ons section on the same screen (M11):
//! opened from the sidebar, its actions and its rows (Chat Master D-269, D-274, D-289,
//! D-332, D-372).

use egsob_core::{Action, Channel, LoadedAddons, Store, channel_list, log};
use slint::{ModelRc, SharedString, VecModel};

use super::entry_screen::{EntryOutcome, EntryScreen};
use super::settings::{Category, Outcome, SettingsFocus};
use super::tile::{hue, initials};
use crate::logging::Logging;
use crate::ui::{AddonsView, Placeholder, SettingsCard, SettingsRow};
use addon_page::AddonPage;
use addon_rows::AddonRow;
use stremio::{STREMIO_URL, StremioRows};

mod addon_page;
mod addon_rows;
mod secrets;
pub mod speakers;
mod stremio;
mod subtitles;
mod torrents;

/// The secret shown without its last characters (D-269).
const PASSWORD: &str = ".password";

/// The settings screen's focus while it is open, the text-entry screen over it, and what
/// its rows show.
pub struct SettingsScreen {
    focus: Option<SettingsFocus>,
    /// Back left the categories: the sidebar takes the focus.
    leaving: bool,
    /// An add-on's page, over the Add-ons category (D-372).
    page: Option<AddonPage>,
    entry: Option<EntryScreen>,
    store: Result<Store, String>,
    logging: Logging,
    addons: LoadedAddons,
    stremio: StremioRows,
    speakers: speakers::SpeakerRows,
}

impl SettingsScreen {
    /// A closed screen over `store` (or why it did not open), `logging` and the loaded
    /// `addons`.
    pub fn new(store: Result<Store, String>, logging: Logging, addons: LoadedAddons) -> Self {
        let stremio = StremioRows::load(store.as_ref().ok());
        subtitles::apply(store.as_ref().ok(), &logging);
        Self {
            focus: None,
            leaving: false,
            page: None,
            entry: None,
            store,
            logging,
            addons,
            stremio,
            speakers: speakers::SpeakerRows::start(),
        }
    }

    /// Takes what the speakers' thread and a Stremio add-on being added sent; true when the
    /// screen must show again.
    pub fn poll(&mut self) -> bool {
        let speakers = self.speakers.poll(&self.logging, self.focus.as_mut());
        self.poll_stremio() || speakers
    }

    /// The Bluetooth speakers.
    pub fn speakers(&self) -> &speakers::SpeakerRows {
        &self.speakers
    }

    /// The store, when it opened.
    pub fn store(&self) -> Option<&Store> {
        self.store.as_ref().ok()
    }

    /// Shows the add-ons loaded again after an update (D-371).
    pub fn set_addons(&mut self, addons: LoadedAddons) {
        self.addons = addons;
        self.page = None;
    }

    /// Whether the screen is open.
    pub fn is_open(&self) -> bool {
        self.focus.is_some()
    }

    /// Whether the text-entry screen is open over it.
    pub fn is_typing(&self) -> bool {
        self.entry.is_some()
    }

    /// Opens the settings on the first category.
    pub fn open(&mut self) {
        self.close();
        self.focus = Some(SettingsFocus::new(self.addon_rows()));
    }

    /// Opens the Add-ons section on its first row (M11).
    pub fn open_addons(&mut self) {
        self.close();
        self.focus = Some(SettingsFocus::addons(self.addon_rows()));
    }

    /// Whether the open screen is the Add-ons section.
    pub fn is_addons(&self) -> bool {
        self.focus.as_ref().is_some_and(SettingsFocus::is_addons)
    }

    /// Whether Back just left the categories, for the sidebar to take the focus (once).
    pub fn take_leaving(&mut self) -> bool {
        std::mem::take(&mut self.leaving)
    }

    /// Closes the screen, its add-on page and its text-entry screen.
    pub fn close(&mut self) {
        self.focus = None;
        self.page = None;
        self.entry = None;
    }

    /// Does `action` on the open screen, or on the text-entry screen over it; Back on the
    /// categories closes it. True when an add-on was enabled or disabled.
    pub fn act(&mut self, action: Action) -> bool {
        if let Some(entry) = &mut self.entry {
            let outcome = entry.act(action);
            self.finish_entry(outcome);
            return false;
        }
        if self.page.is_some() {
            return self.on_page(action);
        }
        let Some(focus) = &mut self.focus else {
            return false;
        };
        match focus.act(action) {
            Outcome::Close => self.leaving = true,
            Outcome::Row {
                category: Category::Logging,
                action,
                ..
            } => self.step_level(action == Action::Left),
            Outcome::Row {
                category: Category::Torrents,
                row,
                action,
            } => self.step_torrent(row, action == Action::Left),
            Outcome::Row {
                category: Category::Subtitles,
                action,
                ..
            } => self.step_subtitle_size(action == Action::Left),
            Outcome::Row {
                category: Category::Bluetooth,
                row,
                action,
            } => self.speakers.act(row, action == Action::Left),
            Outcome::Row {
                category: Category::Addons,
                row,
                action,
            } => return self.on_addon_row(row, action),
            Outcome::Row {
                category,
                row,
                action: Action::Ok,
            } => {
                self.edit(category, row);
                self.clear(category, row);
            }
            Outcome::Stay | Outcome::Row { .. } => {}
        }
        false
    }

    /// Marks `channel` as a favourite or not and writes `channel "<name>" favourite on|off`
    /// (D-308); with a database only. True when it was stored.
    pub fn set_favourite(&self, channel: &Channel, favourite: bool) -> bool {
        let name = &channel.name;
        let stored = match &self.store {
            Ok(store) => store
                .set_favourite(channel, favourite)
                .map_err(|error| error.to_string()),
            Err(error) => Err(error.clone()),
        };
        match stored {
            Ok(()) => {
                let state = if favourite { "on" } else { "off" };
                log::info(&format!("channel \"{name}\" favourite {state}"));
                true
            }
            Err(error) => {
                log::warn(&format!("channel \"{name}\": {error}"));
                false
            }
        }
    }

    /// The channel list of the enabled add-ons, with the favourites (D-305).
    pub fn channels(&self) -> Vec<Channel> {
        channel_list(&self.addons, self.store.as_ref().ok())
    }

    /// The mouse is over key `index` of the text-entry screen (D-251).
    pub fn hover_key(&mut self, index: i32) {
        if let (Some(entry), Ok(index)) = (&mut self.entry, usize::try_from(index)) {
            entry.hover(index);
        }
    }

    /// Takes what a USB keyboard typed on the text-entry screen (D-270).
    pub fn typed(&mut self, text: &str) {
        if let Some(entry) = &mut self.entry {
            let outcome = entry.typed(text);
            self.finish_entry(outcome);
        }
    }

    /// Closes the text-entry screen on Done, storing the text, or on Cancel.
    fn finish_entry(&mut self, outcome: EntryOutcome) {
        let Some(entry) = &self.entry else {
            return;
        };
        let name = entry.name();
        match outcome {
            EntryOutcome::Stay => return,
            EntryOutcome::Done(text) if name == STREMIO_URL => self.stremio.add(&text),
            EntryOutcome::Done(text) => self.store_secret(name, &text),
            EntryOutcome::Cancel => {}
        }
        self.entry = None;
    }

    /// The mouse is over category `index` (D-251).
    pub fn hover_category(&mut self, index: i32) {
        if self.page.is_some() {
            return;
        }
        if let (Some(focus), Ok(index)) = (&mut self.focus, usize::try_from(index)) {
            focus.hover_category(index);
        }
    }

    /// The mouse is over row `row` of the focused category (D-251).
    pub fn hover_row(&mut self, row: i32) {
        if let Some(page) = &mut self.page {
            let rows = self
                .addons
                .facts(page.index())
                .map_or(0, |facts| addon_page::page_rows(&facts).len());
            page.hover(usize::try_from(row).unwrap_or(usize::MAX), rows);
        } else if let (Some(focus), Ok(row)) = (&mut self.focus, usize::try_from(row)) {
            focus.hover_row(row);
        }
    }

    /// The mouse is over the Add-ons row at place `place` on screen, on its trash or not
    /// (D-251); only a Stremio add-on has one.
    pub fn hover_addon(&mut self, place: i32, on_trash: bool) {
        self.hover_row(place);
        let row = self.focus.as_ref().and_then(SettingsFocus::row);
        let stremio = row.is_some_and(|row| matches!(self.addon_at(row), AddonRow::Stremio(_)));
        if let Some(focus) = &mut self.focus {
            focus.set_on_trash(on_trash && stremio);
        }
    }

    /// Shows the screen on `window` when it is open and `listing` (the list would show),
    /// with its text-entry screen; when closed it leaves the text-entry screen to Home
    /// (D-342).
    pub fn show(&self, window: &Placeholder, listing: bool) {
        let focus = self.focus.as_ref().filter(|_| listing);
        window.set_settings_visible(focus.is_some());
        let Some(focus) = focus else {
            return;
        };
        window.set_entry_visible(self.entry.is_some());
        if let Some(entry) = &self.entry {
            entry.show(window);
        }
        if let Some(page) = self.page
            && let Some((name, rows)) = self.page_view(page)
        {
            window.set_addons(AddonsView::default());
            window.set_settings_card(SettingsCard {
                initials: initials(&name).into(),
                hue: hue(&name),
                title: name.as_str().into(),
            });
            show_rows(window, vec![name.into()], 0, rows, Some(page.row()));
            return;
        }
        window.set_addons(self.addons_view(focus));
        if focus.is_addons() {
            return;
        }
        let names: Vec<SharedString> = focus
            .categories()
            .iter()
            .map(|category| category.name().into())
            .collect();
        let category = focus.category();
        let rows = if category == Category::Bluetooth {
            self.speakers.rows()
        } else {
            (category.labels().iter().enumerate())
                .map(|(row, &label)| text_row(label.to_owned(), self.value(window, category, row)))
                .collect()
        };
        window.set_settings_card(SettingsCard {
            title: category.name().into(),
            ..SettingsCard::default()
        });
        show_rows(window, names, focus.category_index(), rows, focus.row());
    }

    /// The value of row `row` of `category` (D-274).
    fn value(&self, window: &Placeholder, category: Category, row: usize) -> String {
        match (category, row) {
            (Category::Logging, _) => self.logging.level().name().to_owned(),
            (Category::Torrents, row) => self.torrent_value(row),
            (Category::Subtitles, _) => self.subtitle_size().name().to_owned(),
            (Category::About, 0) => {
                format!("{} ({})", env!("CARGO_PKG_VERSION"), env!("EGSOB_GIT_HASH"))
            }
            (Category::About, 1) => window.get_address().into(),
            (Category::About, 2) => match &self.store {
                Ok(store) => format!("ready (schema {})", store.schema_version()),
                Err(error) => error.clone(),
            },
            (Category::About, _) => match &self.store {
                Ok(store) if store.key_created() => "created".to_owned(),
                Ok(_) => "present".to_owned(),
                Err(_) => "unavailable".to_owned(),
            },
            (category, row) => category
                .secret(row)
                .map_or_else(String::new, |name| self.secret_value(name)),
        }
    }
}

/// A row with a label and a value.
fn text_row(label: String, value: String) -> SettingsRow {
    SettingsRow {
        label: label.into(),
        value: value.into(),
        ..SettingsRow::default()
    }
}

/// Shows `names` on the left with `category` focused, and `rows` on the right with `row`
/// focused, if any.
fn show_rows(
    window: &Placeholder,
    names: Vec<SharedString>,
    category: usize,
    rows: Vec<SettingsRow>,
    row: Option<usize>,
) {
    window.set_settings_categories(ModelRc::new(VecModel::from(names)));
    window.set_settings_category(index(category));
    window.set_settings_rows(ModelRc::new(VecModel::from(rows)));
    window.set_settings_in_rows(row.is_some());
    window.set_settings_row(index(row.unwrap_or_default()));
}

/// `value` as a Slint index.
fn index(value: usize) -> i32 {
    i32::try_from(value).unwrap_or_default()
}
