// SPDX-License-Identifier: GPL-3.0-only
//! Data: rusqlite, migrations and encrypted secrets.

mod database;
mod error;
mod key;
mod schema;
mod secrets;

pub use database::Database;
pub use error::DataError;
pub use key::{KEY_LEN, KeyOrigin, SecretKey};
pub use secrets::{Secret, Secrets};
