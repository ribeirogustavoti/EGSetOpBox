// SPDX-License-Identifier: GPL-3.0-only
//! The add-ons' channels, their groups and favourites (Chat Master D-264, D-306): the
//! `channels` and `groups` tables follow the channels the add-ons ship.

use rusqlite::{OptionalExtension, Transaction, params};

use crate::database::Database;
use crate::error::DataError;

/// An add-on's channel, as the table records it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChannelEntry<'s> {
    /// The add-on's id; with `name` it names the channel.
    pub addon: &'s str,
    /// The channel's name.
    pub name: &'s str,
    /// Its number on the list; `None` when it is not on the list (its add-on is disabled).
    pub number: Option<u32>,
    /// Its group.
    pub group: &'s str,
    /// Where its stream comes from, e.g. `youtube:@euronewspt`.
    pub source: &'s str,
}

/// The `channels` and `groups` tables of `database`.
#[derive(Debug, Clone, Copy)]
pub struct Channels<'a> {
    database: &'a Database,
}

impl<'a> Channels<'a> {
    /// The channels of `database`.
    #[must_use]
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }

    /// Makes the tables match `shipped`, in one transaction: a new channel is added, not a
    /// favourite; a known one (same add-on and name) gets its number, group and source and
    /// keeps its favourite flag; channels no longer shipped are removed. The groups are
    /// those of `shipped`, ordered as they first appear.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when the tables cannot be read or written, e.g. when a channel's
    /// add-on is not in the add-ons table.
    pub fn sync(&self, shipped: &[ChannelEntry<'_>]) -> Result<(), DataError> {
        let sql = |source| DataError::sql("sync the channels", source);
        let transaction = self
            .database
            .connection
            .unchecked_transaction()
            .map_err(sql)?;
        // Numbers are unique: clear them first, so channels can swap numbers. The groups are
        // made again in order (their channels' group ids become NULL until updated).
        transaction
            .execute_batch("UPDATE channels SET number = NULL; DELETE FROM groups;")
            .map_err(sql)?;
        let mut kept = Vec::new();
        for channel in shipped {
            let group = group_id(&transaction, channel.group).map_err(sql)?;
            kept.push(upsert(&transaction, channel, group).map_err(sql)?);
        }
        remove_others(&transaction, &kept).map_err(sql)?;
        transaction.commit().map_err(sql)
    }

    /// Whether the channel `name` of add-on `addon` is a favourite; `None` when the table
    /// does not know it.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be read.
    pub fn favourite(&self, addon: &str, name: &str) -> Result<Option<bool>, DataError> {
        self.database
            .connection
            .query_row(
                "SELECT favourite FROM channels WHERE addon_id = ?1 AND name = ?2",
                [addon, name],
                |row| row.get(0),
            )
            .optional()
            .map_err(|source| DataError::sql(format!("read the channel {name}"), source))
    }

    /// Marks the channel `name` of add-on `addon` as a favourite or not; nothing happens when
    /// the table does not know it.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be written.
    pub fn set_favourite(&self, addon: &str, name: &str, favourite: bool) -> Result<(), DataError> {
        self.database
            .connection
            .execute(
                "UPDATE channels SET favourite = ?3 WHERE addon_id = ?1 AND name = ?2",
                params![addon, name, favourite],
            )
            .map_err(|source| DataError::sql(format!("write the channel {name}"), source))?;
        Ok(())
    }
}

/// The id of the group `name`, added after the others when it is new.
fn group_id(transaction: &Transaction<'_>, name: &str) -> rusqlite::Result<i64> {
    transaction.execute(
        "INSERT INTO groups (name, position)
         VALUES (?1, (SELECT COALESCE(MAX(position), 0) + 1 FROM groups))
         ON CONFLICT (name) DO NOTHING",
        [name],
    )?;
    transaction.query_row("SELECT id FROM groups WHERE name = ?1", [name], |row| {
        row.get(0)
    })
}

/// Adds or updates `channel` in `group`; returns its row id.
fn upsert(
    transaction: &Transaction<'_>,
    channel: &ChannelEntry<'_>,
    group: i64,
) -> rusqlite::Result<i64> {
    let known: Option<i64> = transaction
        .query_row(
            "SELECT id FROM channels WHERE addon_id = ?1 AND name = ?2",
            [channel.addon, channel.name],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(id) = known {
        transaction.execute(
            "UPDATE channels SET number = ?2, group_id = ?3, source = ?4 WHERE id = ?1",
            params![id, channel.number, group, channel.source],
        )?;
        return Ok(id);
    }
    transaction.execute(
        "INSERT INTO channels (number, name, group_id, favourite, addon_id, source)
         VALUES (?1, ?2, ?3, 0, ?4, ?5)",
        params![
            channel.number,
            channel.name,
            group,
            channel.addon,
            channel.source
        ],
    )?;
    Ok(transaction.last_insert_rowid())
}

/// Removes the channels not in `kept` (row ids).
fn remove_others(transaction: &Transaction<'_>, kept: &[i64]) -> rusqlite::Result<()> {
    let ids: Vec<i64> = transaction
        .prepare("SELECT id FROM channels")?
        .query_map([], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    for id in ids.iter().filter(|id| !kept.contains(id)) {
        transaction.execute("DELETE FROM channels WHERE id = ?1", [id])?;
    }
    Ok(())
}
