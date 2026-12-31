//! What a setting is (AUDIT A5): one entry with its key, type, default,
//! limits and module. Reading, checking, writing and "back to default" come
//! from it.

use std::ops::RangeInclusive;

use rusqlite::{Connection, OptionalExtension};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use tracker_base::error::Error;

use crate::Result;

/// Who may change a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Writer {
    /// The user, through the one write command.
    Ui,
    /// Only the app itself, such as the version of the database.
    App,
}

/// One setting: a row of `settings` with a JSON value. No row means the
/// default, which is not the same as a row that holds the default: that one
/// stays if a later version has another default.
#[derive(Debug)]
pub struct Setting<T> {
    pub key: &'static str,
    /// The module it belongs to; `core` is always on.
    pub module: &'static str,
    pub writer: Writer,
    pub default: fn() -> T,
    /// The limits. Returns the value in the form to store, or why it is not
    /// valid.
    pub check: fn(T) -> Result<T, &'static str>,
}

/// For `check`: every value of the type is valid.
pub fn any<T>(value: T) -> Result<T, &'static str> {
    Ok(value)
}

/// For `check`: `value` if it is in `range`.
pub fn within<T: PartialOrd>(
    value: T,
    range: RangeInclusive<T>,
    reason: &'static str,
) -> Result<T, &'static str> {
    range.contains(&value).then_some(value).ok_or(reason)
}

/// For `check`: `value` if it is one of `names`.
pub fn one_of(value: String, names: &[&str], reason: &'static str) -> Result<String, &'static str> {
    names.contains(&&*value).then_some(value).ok_or(reason)
}

impl<T: Serialize + DeserializeOwned> Setting<T> {
    /// The stored value; the default if it is unset or not valid.
    pub fn read(&self, conn: &Connection) -> Result<T> {
        Ok(self.read_stored(conn)?.unwrap_or_else(self.default))
    }

    /// The stored value; `None` if it is unset or not valid (logged by
    /// length).
    pub fn read_stored(&self, conn: &Connection) -> Result<Option<T>> {
        let raw: Option<String> = conn
            .prepare_cached("SELECT value FROM settings WHERE key = ?1")?
            .query_row([self.key], |r| r.get(0))
            .optional()?;
        let Some(raw) = raw else { return Ok(None) };
        let value = serde_json::from_str(&raw).ok();
        let valid = value.and_then(|v| (self.check)(v).ok());
        if valid.is_none() {
            tracing::warn!(key = self.key, len = raw.len(), "invalid setting ignored");
        }
        Ok(valid)
    }

    /// Checks `value` and stores it. Returns it as stored.
    pub fn write(&self, conn: &Connection, value: T) -> Result<T> {
        let value = (self.check)(value).map_err(|reason| self.invalid(reason))?;
        let json = serde_json::to_string(&value).map_err(|e| Error::Invariant(e.to_string()))?;
        conn.prepare_cached("INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)")?
            .execute([self.key, json.as_str()])?;
        Ok(value)
    }

    /// Back to the default.
    pub fn reset(&self, conn: &Connection) -> Result<()> {
        conn.prepare_cached("DELETE FROM settings WHERE key = ?1")?
            .execute([self.key])?;
        Ok(())
    }

    fn invalid(&self, reason: &'static str) -> Error {
        Error::InvalidSetting {
            key: self.key,
            reason,
        }
    }
}

/// A setting whose type is not known here, as the lists hold them.
pub trait AnySetting: Sync {
    fn key(&self) -> &'static str;
    fn module(&self) -> &'static str;
    fn writer(&self) -> Writer;
    fn read_json(&self, conn: &Connection) -> Result<Value>;
    fn write_json(&self, conn: &Connection, value: Value) -> Result<()>;
    fn reset(&self, conn: &Connection) -> Result<()>;
}

impl<T: Serialize + DeserializeOwned> AnySetting for Setting<T> {
    fn key(&self) -> &'static str {
        self.key
    }

    fn module(&self) -> &'static str {
        self.module
    }

    fn writer(&self) -> Writer {
        self.writer
    }

    fn read_json(&self, conn: &Connection) -> Result<Value> {
        let value = self.read(conn)?;
        Ok(serde_json::to_value(value).map_err(|e| Error::Invariant(e.to_string()))?)
    }

    fn write_json(&self, conn: &Connection, value: Value) -> Result<()> {
        let value = serde_json::from_value(value).map_err(|_| self.invalid("wrong type"))?;
        self.write(conn, value).map(drop)
    }

    fn reset(&self, conn: &Connection) -> Result<()> {
        Setting::reset(self, conn)
    }
}
