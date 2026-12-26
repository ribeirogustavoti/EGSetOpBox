// SPDX-License-Identifier: GPL-3.0-only
//! Settings and secrets for the app (Chat Master D-267), kept in `egsob-data`'s database
//! and encrypted with its key file, both in the state directory.

use std::path::Path;

use egsob_data::{
    AddonEntry, Addons, ChannelEntry, ChannelGuide, Channels, Database, Guide, KeyOrigin, Secret,
    SecretKey, Secrets, Settings, StremioAddons,
};

use crate::account::refusal_of;
use crate::channels::Channel;
use crate::error::CoreError;
use crate::guide::Programme;
use crate::log;
use crate::stremio::StremioAddon;
use crate::tools::STATE_DIR;

/// The database file in the state directory (D-263).
const DATABASE_FILE: &str = "egsob.db";

/// The key file in the state directory (D-265).
const KEY_FILE: &str = "secret.key";

/// Characters of a secret shown to tell which one is stored (D-269).
const HINT_LEN: usize = 4;

/// Whether a secret is stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecretStatus {
    /// No value is stored.
    NotSet,
    /// A value is stored; `hint` holds its last 4 characters.
    Set {
        /// The value's last 4 characters (all of it when shorter).
        hint: String,
    },
}

/// The open database and the key of its secrets.
#[derive(Debug)]
pub struct Store {
    database: Database,
    key: SecretKey,
    schema: u32,
    key_created: bool,
}

impl Store {
    /// Opens the store in the state directory, `/var/lib/egsob`.
    ///
    /// # Errors
    ///
    /// As [`Store::open_in`].
    pub fn open() -> Result<Self, CoreError> {
        Self::open_in(Path::new(STATE_DIR))
    }

    /// Opens or creates `egsob.db` and `secret.key` in `dir`.
    ///
    /// # Errors
    ///
    /// When the database or the key file cannot be opened or created, or the database was
    /// written by a newer egsob.
    pub fn open_in(dir: &Path) -> Result<Self, CoreError> {
        let database = Database::open(&dir.join(DATABASE_FILE)).map_err(CoreError::service)?;
        let (key, origin) =
            SecretKey::load_or_create(&dir.join(KEY_FILE)).map_err(CoreError::service)?;
        let schema = database.schema_version().map_err(CoreError::service)?;
        Ok(Self {
            database,
            key,
            schema,
            key_created: origin == KeyOrigin::Created,
        })
    }

    /// The open database.
    pub(crate) fn database(&self) -> &Database {
        &self.database
    }

    /// The database's schema version.
    #[must_use]
    pub fn schema_version(&self) -> u32 {
        self.schema
    }

    /// Whether the key file was created by this open (none was there).
    #[must_use]
    pub fn key_created(&self) -> bool {
        self.key_created
    }

    /// The setting `key`, or `None` when it is not set.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn setting(&self, key: &str) -> Result<Option<String>, CoreError> {
        Settings::new(&self.database)
            .get(key)
            .map_err(CoreError::service)
    }

    /// Sets the setting `key` to `value`.
    ///
    /// # Errors
    ///
    /// When it cannot be written.
    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), CoreError> {
        Settings::new(&self.database)
            .set(key, value)
            .map_err(CoreError::service)
    }

    /// Whether the secret `name` is stored. One that cannot be decrypted is removed, with
    /// the warning `secret <name> cannot be read; removed`, and reads as not set (D-266).
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub fn secret_status(&self, name: &str) -> Result<SecretStatus, CoreError> {
        let secret = self.secrets().get(name).map_err(CoreError::service)?;
        Ok(match secret {
            Secret::Set(value) => SecretStatus::Set { hint: hint(&value) },
            Secret::NotSet => SecretStatus::NotSet,
            Secret::Removed => {
                log::warn(&format!("secret {name} cannot be read; removed"));
                SecretStatus::NotSet
            }
        })
    }

    /// The value of the secret `name`, when it is stored and can be read.
    ///
    /// # Errors
    ///
    /// When it cannot be read.
    pub(crate) fn secret(&self, name: &str) -> Result<Option<String>, CoreError> {
        Ok(match self.status_and_value(name)? {
            Secret::Set(value) => Some(value),
            Secret::NotSet | Secret::Removed => None,
        })
    }

    /// Stores `value` as the secret `name`; an account typed again may be used again.
    ///
    /// # Errors
    ///
    /// When it cannot be encrypted or written.
    pub fn set_secret(&self, name: &str, value: &str) -> Result<(), CoreError> {
        (self.secrets().set(name, value)).map_err(CoreError::service)?;
        match refusal_of(name) {
            Some(refusal) => self.clear_secret(&refusal),
            None => Ok(()),
        }
    }

    /// Deletes the secret `name`.
    ///
    /// # Errors
    ///
    /// When it cannot be deleted.
    pub fn clear_secret(&self, name: &str) -> Result<(), CoreError> {
        self.secrets().clear(name).map_err(CoreError::service)
    }

    /// Makes the add-ons table match the add-ons loaded at start (D-286).
    pub(crate) fn sync_addons(&self, shipped: &[AddonEntry<'_>]) -> Result<(), CoreError> {
        Addons::new(&self.database)
            .sync(shipped)
            .map_err(CoreError::service)
    }

    /// Whether the add-on `id` is enabled; `None` when the table does not know it.
    ///
    /// # Errors
    ///
    /// When the database cannot be read.
    pub fn addon_enabled(&self, id: &str) -> Result<Option<bool>, CoreError> {
        Addons::new(&self.database)
            .enabled(id)
            .map_err(CoreError::service)
    }

    /// Makes the channels table match the add-ons' channels (D-306).
    pub(crate) fn sync_channels(&self, shipped: &[ChannelEntry<'_>]) -> Result<(), CoreError> {
        Channels::new(&self.database)
            .sync(shipped)
            .map_err(CoreError::service)
    }

    /// Whether the channel `name` of add-on `addon` is a favourite (D-306).
    pub(crate) fn favourite(&self, addon: &str, name: &str) -> Result<Option<bool>, CoreError> {
        Channels::new(&self.database)
            .favourite(addon, name)
            .map_err(CoreError::service)
    }

    /// Marks `channel` as a favourite or not (D-308).
    ///
    /// # Errors
    ///
    /// When the database cannot be written.
    pub fn set_favourite(&self, channel: &Channel, favourite: bool) -> Result<(), CoreError> {
        Channels::new(&self.database)
            .set_favourite(&channel.addon, &channel.name, favourite)
            .map_err(CoreError::service)
    }

    /// Replaces the stored programmes of the channels in `guide` (D-311); the number stored.
    pub(crate) fn replace_guide(&self, guide: &[ChannelGuide<'_>]) -> Result<usize, CoreError> {
        Guide::new(&self.database)
            .replace(guide)
            .map_err(CoreError::service)
    }

    /// The programmes of `channel` that overlap `from`…`to` (Unix seconds), by start time
    /// (D-311).
    ///
    /// # Errors
    ///
    /// When the database cannot be read.
    pub fn programmes(
        &self,
        channel: &Channel,
        from: i64,
        to: i64,
    ) -> Result<Vec<Programme>, CoreError> {
        let stored = Guide::new(&self.database)
            .between(&channel.addon, &channel.name, from, to)
            .map_err(CoreError::service)?;
        Ok((stored.into_iter())
            .map(|programme| Programme {
                start: programme.start,
                stop: programme.stop,
                title: programme.title,
                description: programme.description,
            })
            .collect())
    }

    /// Enables or disables the add-on `id` (D-289).
    ///
    /// # Errors
    ///
    /// When the database cannot be written.
    pub fn set_addon_enabled(&self, id: &str, enabled: bool) -> Result<(), CoreError> {
        Addons::new(&self.database)
            .set_enabled(id, enabled)
            .map_err(CoreError::service)
    }

    /// The Stremio add-ons but the hidden ones: the account's first, in its order, then the
    /// box's in the order they were added (D-332, D-483).
    ///
    /// # Errors
    ///
    /// When the database cannot be read.
    pub fn stremio_addons(&self) -> Result<Vec<StremioAddon>, CoreError> {
        let stored = (StremioAddons::new(&self.database).list()).map_err(CoreError::service)?;
        Ok((stored.into_iter())
            .map(|entry| StremioAddon {
                id: entry.id,
                url: entry.url,
                name: entry.name,
                enabled: entry.enabled,
                from_account: entry.from_account,
            })
            .collect())
    }

    /// Makes the account's Stremio add-ons those of `addons` (URL and name, in order,
    /// D-483).
    pub(crate) fn mirror_stremio(&self, addons: &[(&str, &str)]) -> Result<(), CoreError> {
        (StremioAddons::new(&self.database).mirror(addons)).map_err(CoreError::service)
    }

    /// Stores the Stremio add-on at `url` named `name`, on and last.
    pub(crate) fn add_stremio(&self, url: &str, name: &str) -> Result<(), CoreError> {
        (StremioAddons::new(&self.database).add(url, name)).map_err(CoreError::service)
    }

    /// Turns the Stremio add-on `id` on or off.
    pub(crate) fn set_stremio_enabled(&self, id: i64, enabled: bool) -> Result<(), CoreError> {
        (StremioAddons::new(&self.database).set_enabled(id, enabled)).map_err(CoreError::service)
    }

    /// Removes the Stremio add-on `id`.
    pub(crate) fn remove_stremio(&self, id: i64) -> Result<(), CoreError> {
        (StremioAddons::new(&self.database).remove(id)).map_err(CoreError::service)
    }

    /// The secret `name` as the database gives it.
    fn status_and_value(&self, name: &str) -> Result<Secret, CoreError> {
        self.secrets().get(name).map_err(CoreError::service)
    }

    fn secrets(&self) -> Secrets<'_> {
        Secrets::new(&self.database, &self.key)
    }
}

/// The last [`HINT_LEN`] characters of `value`.
fn hint(value: &str) -> String {
    let skip = value.chars().count().saturating_sub(HINT_LEN);
    value.chars().skip(skip).collect()
}
