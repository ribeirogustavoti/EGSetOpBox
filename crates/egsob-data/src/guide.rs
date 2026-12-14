// SPDX-License-Identifier: GPL-3.0-only
//! The programme guide (Chat Master D-264, D-311): the `epg_programmes` rows of the add-ons'
//! channels, replaced each time a new guide is read.

use rusqlite::{OptionalExtension, Transaction, params};

use crate::database::Database;
use crate::error::DataError;

/// One programme of a channel; times are Unix seconds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuideProgramme {
    /// When it starts.
    pub start: i64,
    /// When it ends.
    pub stop: i64,
    /// Its title.
    pub title: String,
    /// Its description, if any.
    pub description: Option<String>,
}

/// The programmes of one add-on channel, for [`Guide::replace`].
#[derive(Debug, Clone, Copy)]
pub struct ChannelGuide<'s> {
    /// The add-on's id; with `name` it names the channel.
    pub addon: &'s str,
    /// The channel's name.
    pub name: &'s str,
    /// Its programmes.
    pub programmes: &'s [GuideProgramme],
}

/// The `epg_programmes` table of `database`.
#[derive(Debug, Clone, Copy)]
pub struct Guide<'a> {
    database: &'a Database,
}

impl<'a> Guide<'a> {
    /// The guide of `database`.
    #[must_use]
    pub fn new(database: &'a Database) -> Self {
        Self { database }
    }

    /// Replaces the programmes of each channel in `guide` with the ones given, in one
    /// transaction; a channel the channels table does not know is skipped. The number of
    /// programmes stored.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when the table cannot be written; nothing changes then.
    pub fn replace(&self, guide: &[ChannelGuide<'_>]) -> Result<usize, DataError> {
        let sql = |source| DataError::sql("replace the guide", source);
        let transaction = self
            .database
            .connection
            .unchecked_transaction()
            .map_err(sql)?;
        let mut stored = 0;
        for channel in guide {
            stored += replace_channel(&transaction, channel).map_err(sql)?;
        }
        transaction.commit().map_err(sql)?;
        Ok(stored)
    }

    /// The programmes of the channel `name` of add-on `addon` that overlap `from`…`to`, by
    /// start time; none when the table does not know the channel.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when the table cannot be read.
    pub fn between(
        &self,
        addon: &str,
        name: &str,
        from: i64,
        to: i64,
    ) -> Result<Vec<GuideProgramme>, DataError> {
        let sql = |source| DataError::sql(format!("read the guide of {name}"), source);
        let mut statement = self
            .database
            .connection
            .prepare(
                "SELECT p.start, p.stop, p.title, p.description FROM epg_programmes p
                 JOIN channels c ON c.id = p.channel_id
                 WHERE c.addon_id = ?1 AND c.name = ?2 AND p.stop > ?3 AND p.start < ?4
                 ORDER BY p.start",
            )
            .map_err(sql)?;
        let rows = statement
            .query_map(params![addon, name, from, to], |row| {
                Ok(GuideProgramme {
                    start: row.get(0)?,
                    stop: row.get(1)?,
                    title: row.get(2)?,
                    description: row.get(3)?,
                })
            })
            .map_err(sql)?;
        rows.collect::<Result<_, _>>().map_err(sql)
    }
}

/// Replaces the programmes of `channel`; the number stored, 0 when the channel is unknown.
fn replace_channel(
    transaction: &Transaction<'_>,
    channel: &ChannelGuide<'_>,
) -> rusqlite::Result<usize> {
    let id: Option<i64> = transaction
        .query_row(
            "SELECT id FROM channels WHERE addon_id = ?1 AND name = ?2",
            [channel.addon, channel.name],
            |row| row.get(0),
        )
        .optional()?;
    let Some(id) = id else {
        return Ok(0);
    };
    transaction.execute("DELETE FROM epg_programmes WHERE channel_id = ?1", [id])?;
    for programme in channel.programmes {
        transaction.execute(
            "INSERT INTO epg_programmes (channel_id, start, stop, title, description)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                id,
                programme.start,
                programme.stop,
                programme.title,
                programme.description
            ],
        )?;
    }
    Ok(channel.programmes.len())
}
