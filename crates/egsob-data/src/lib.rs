// SPDX-License-Identifier: GPL-3.0-only
//! Data: rusqlite, migrations and encrypted secrets.

mod database;
mod error;

pub use database::Database;
pub use error::DataError;
