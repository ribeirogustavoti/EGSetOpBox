// SPDX-License-Identifier: GPL-3.0-only
//! Data: rusqlite, migrations and encrypted secrets.

mod addons;
mod channels;
mod database;
mod error;
mod guide;
mod key;
mod progress;
mod prune;
mod schema;
mod secrets;
mod settings;
mod stremio;

pub use addons::{AddonEntry, Addons};
pub use channels::{ChannelEntry, Channels};
pub use database::Database;
pub use error::DataError;
pub use guide::{ChannelGuide, Guide, GuideProgramme};
pub use key::{KEY_LEN, KeyOrigin, SecretKey, random_id};
pub use progress::{Progress, ProgressEntry};
pub use prune::Pruned;
pub use secrets::{Secret, Secrets};
pub use settings::Settings;
pub use stremio::{StremioAddons, StremioEntry};
