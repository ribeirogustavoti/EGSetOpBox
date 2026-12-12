// SPDX-License-Identifier: GPL-3.0-only
//! Data: rusqlite, migrations and encrypted secrets.

mod database;
mod error;
mod key;
mod schema;

pub use database::Database;
pub use error::DataError;
pub use key::{KEY_LEN, KeyOrigin, SecretKey};
