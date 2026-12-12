//! Crate-wide error type.

use thiserror::Error;

/// Errors produced by `tracker-core`.
///
/// Variants are added as modules land (database, platform, protocol, ...).
#[derive(Debug, Error)]
pub enum Error {
    /// An invariant inside the tracker was violated. Indicates a bug.
    #[error("internal invariant violated: {0}")]
    Invariant(String),

    /// A SQLite call failed.
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),

    /// The database was migrated by a newer build than this one.
    #[error("database schema version {found} is newer than supported version {supported}")]
    SchemaTooNew { found: i64, supported: i64 },

    /// A row the caller named (by id) does not exist. Holds the kind of row.
    #[error("{0} not found")]
    NotFound(&'static str),

    /// A setting value the caller passed is not valid. Holds the key and why.
    #[error("invalid {key}: {reason}")]
    InvalidSetting {
        key: &'static str,
        reason: &'static str,
    },

    /// An OS API call failed. `code` is the HRESULT.
    #[error("{api} failed with code {code:#010x}")]
    Os { api: &'static str, code: i32 },
}

impl Error {
    /// The file is not a database, or its content is damaged.
    pub fn is_damaged_database(&self) -> bool {
        matches!(
            self,
            Error::Db(e) if matches!(
                e.sqlite_error_code(),
                Some(rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt)
            )
        )
    }
}

/// Convenience alias used throughout the crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invariant_error_displays_message() {
        let err = Error::Invariant("end before start".into());
        assert_eq!(
            err.to_string(),
            "internal invariant violated: end before start"
        );
    }

    #[test]
    fn result_alias_defaults_to_crate_error() {
        let r: Result<u8> = Err(Error::Invariant("x".into()));
        assert!(r.is_err());
    }
}
