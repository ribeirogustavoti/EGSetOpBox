// SPDX-License-Identifier: GPL-3.0-only
//! The schema migrations (Chat Master D-264, D-336, D-483). Times are Unix seconds (UTC).

/// The migrations, in order: entry `n` brings the schema to version `n + 1`. Never change
/// an entry once released; add a new one.
pub(crate) const MIGRATIONS: &[&str] = &[V1, V2, V3];

/// Schema 1: every table of Chat Master §4.4.
const V1: &str = "
CREATE TABLE settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE secrets (
    name TEXT PRIMARY KEY,
    nonce BLOB NOT NULL,
    ciphertext BLOB NOT NULL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE addons (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    installed_at INTEGER NOT NULL
);
CREATE TABLE groups (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    position INTEGER NOT NULL
);
CREATE TABLE channels (
    id INTEGER PRIMARY KEY,
    number INTEGER UNIQUE,
    name TEXT NOT NULL,
    group_id INTEGER REFERENCES groups(id) ON DELETE SET NULL,
    favourite INTEGER NOT NULL DEFAULT 0,
    addon_id TEXT REFERENCES addons(id) ON DELETE CASCADE,
    source TEXT NOT NULL
);
CREATE TABLE epg_programmes (
    id INTEGER PRIMARY KEY,
    channel_id INTEGER NOT NULL REFERENCES channels(id) ON DELETE CASCADE,
    start INTEGER NOT NULL,
    stop INTEGER NOT NULL,
    title TEXT NOT NULL,
    description TEXT
);
CREATE INDEX epg_programmes_channel_start ON epg_programmes (channel_id, start);
CREATE TABLE watch_progress (
    media_id TEXT PRIMARY KEY,
    position_s REAL NOT NULL,
    duration_s REAL,
    updated_at INTEGER NOT NULL
);
CREATE TABLE history (
    id INTEGER PRIMARY KEY,
    media_id TEXT NOT NULL,
    title TEXT NOT NULL,
    watched_at INTEGER NOT NULL
);
CREATE TABLE remote_tokens (
    token_hash BLOB PRIMARY KEY,
    name TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    last_used INTEGER
);
";

/// Schema 2: the Stremio add-ons typed in Settings, and what the Continue watching row shows
/// of a title in progress (D-336).
const V2: &str = "
CREATE TABLE stremio_addons (
    id INTEGER PRIMARY KEY,
    url TEXT NOT NULL UNIQUE,
    name TEXT NOT NULL,
    enabled INTEGER NOT NULL DEFAULT 1,
    position INTEGER NOT NULL,
    added_at INTEGER NOT NULL
);
ALTER TABLE watch_progress ADD COLUMN kind TEXT;
ALTER TABLE watch_progress ADD COLUMN title TEXT;
ALTER TABLE watch_progress ADD COLUMN poster_url TEXT;
ALTER TABLE watch_progress ADD COLUMN tmdb_id INTEGER;
";

/// Schema 3: whether a Stremio add-on came from the Stremio account, and whether it was
/// removed on the box while it is still in the account (D-483).
const V3: &str = "
ALTER TABLE stremio_addons ADD COLUMN from_account INTEGER NOT NULL DEFAULT 0;
ALTER TABLE stremio_addons ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0;
";
