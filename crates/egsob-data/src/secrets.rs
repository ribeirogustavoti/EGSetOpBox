// SPDX-License-Identifier: GPL-3.0-only
//! Secrets encrypted in the database (Chat Master D-22, D-266): XChaCha20-Poly1305 with the
//! key file's key, a fresh nonce per write and the secret's name as associated data.

use chacha20poly1305::aead::{Aead, Payload};
use chacha20poly1305::{KeyInit, XChaCha20Poly1305, XNonce};
use rusqlite::{OptionalExtension, params};

use crate::database::{Database, now};
use crate::error::DataError;
use crate::key::SecretKey;

/// The nonce size of XChaCha20-Poly1305 in bytes.
const NONCE_LEN: usize = 24;

/// What a secret holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Secret {
    /// No value is stored.
    NotSet,
    /// The decrypted value.
    Set(String),
    /// The value could not be decrypted (the key changed, D-113) and has been deleted.
    Removed,
}

/// The secrets of `database`, encrypted with `key`.
#[derive(Debug)]
pub struct Secrets<'a> {
    database: &'a Database,
    cipher: XChaCha20Poly1305,
}

impl<'a> Secrets<'a> {
    /// The secrets of `database`, encrypted with `key`.
    #[must_use]
    pub fn new(database: &'a Database, key: &SecretKey) -> Self {
        Self {
            database,
            cipher: XChaCha20Poly1305::new(&key.bytes.into()),
        }
    }

    /// Stores `value` as the secret `name`, replacing any earlier value.
    ///
    /// # Errors
    ///
    /// [`DataError::Crypto`] when no nonce can be made or encryption fails,
    /// [`DataError::Sql`] when it cannot be written.
    pub fn set(&self, name: &str, value: &str) -> Result<(), DataError> {
        let action = || format!("encrypt {name}");
        let mut nonce = [0_u8; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|_| DataError::Crypto { action: action() })?;
        let payload = Payload {
            msg: value.as_bytes(),
            aad: name.as_bytes(),
        };
        let ciphertext = self
            .cipher
            .encrypt(&XNonce::from(nonce), payload)
            .map_err(|_| DataError::Crypto { action: action() })?;
        self.database
            .connection
            .execute(
                "INSERT INTO secrets (name, nonce, ciphertext, updated_at) VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT (name) DO UPDATE SET nonce = ?2, ciphertext = ?3, updated_at = ?4",
                params![name, nonce.as_slice(), ciphertext, now()],
            )
            .map_err(|source| DataError::sql(format!("store {name}"), source))?;
        Ok(())
    }

    /// The secret `name`. A value that does not decrypt is deleted and reads as
    /// [`Secret::Removed`] (D-266).
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be read or deleted.
    pub fn get(&self, name: &str) -> Result<Secret, DataError> {
        let row: Option<(Vec<u8>, Vec<u8>)> = self
            .database
            .connection
            .query_row(
                "SELECT nonce, ciphertext FROM secrets WHERE name = ?1",
                [name],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()
            .map_err(|source| DataError::sql(format!("read {name}"), source))?;
        let Some((nonce, ciphertext)) = row else {
            return Ok(Secret::NotSet);
        };
        if let Some(value) = self.decrypt(name, &nonce, &ciphertext) {
            return Ok(Secret::Set(value));
        }
        self.clear(name)?;
        Ok(Secret::Removed)
    }

    /// Deletes the secret `name`; nothing happens when it is not set.
    ///
    /// # Errors
    ///
    /// [`DataError::Sql`] when it cannot be deleted.
    pub fn clear(&self, name: &str) -> Result<(), DataError> {
        self.database
            .connection
            .execute("DELETE FROM secrets WHERE name = ?1", [name])
            .map_err(|source| DataError::sql(format!("delete {name}"), source))?;
        Ok(())
    }

    fn decrypt(&self, name: &str, nonce: &[u8], ciphertext: &[u8]) -> Option<String> {
        let nonce = XNonce::try_from(nonce).ok()?;
        let payload = Payload {
            msg: ciphertext,
            aad: name.as_bytes(),
        };
        let plain = self.cipher.decrypt(&nonce, payload).ok()?;
        String::from_utf8(plain).ok()
    }
}
