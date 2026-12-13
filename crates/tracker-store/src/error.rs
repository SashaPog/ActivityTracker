//! The store's error type: what SQLite reports, or one of the shared errors.

use thiserror::Error;

/// Errors of everything that reads or writes the database.
#[derive(Debug, Error)]
pub enum StoreError {
    /// A SQLite call failed.
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),

    /// The database was migrated by a newer build than this one.
    #[error("database schema version {found} is newer than supported version {supported}")]
    SchemaTooNew { found: i64, supported: i64 },

    /// A file of a backup could not be made or read. Holds what was tried.
    #[error("{what}: {source}")]
    File {
        what: &'static str,
        #[source]
        source: std::io::Error,
    },

    /// Nothing to do with SQLite.
    #[error(transparent)]
    Base(#[from] tracker_base::error::Error),
}

impl StoreError {
    /// The file is not a database, or its content is damaged.
    pub fn is_damaged_database(&self) -> bool {
        matches!(
            self,
            StoreError::Db(e) if matches!(
                e.sqlite_error_code(),
                Some(rusqlite::ErrorCode::NotADatabase | rusqlite::ErrorCode::DatabaseCorrupt)
            )
        )
    }
}

/// The result of anything that uses the database.
pub type Result<T, E = StoreError> = std::result::Result<T, E>;
