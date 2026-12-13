//! The error every command returns.

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use tracker_base::Error;
use tracker_store::StoreError;

/// Error returned by every command, serialized as `{code, message}`.
///
/// Messages never contain titles, URLs or rule patterns (SPEC §10).
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// The UI passed a value the command does not accept.
    #[error("{0}")]
    InvalidArgument(String),
    /// A database call failed.
    #[error("{0}")]
    Db(String),
    /// A bug or broken invariant inside the app.
    #[error("{0}")]
    Internal(String),
}

impl CommandError {
    /// The stable `code` the UI switches on.
    pub const fn code(&self) -> &'static str {
        match self {
            CommandError::InvalidArgument(_) => "invalid_argument",
            CommandError::Db(_) => "db",
            CommandError::Internal(_) => "internal",
        }
    }
}

impl Serialize for CommandError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("CommandError", 2)?;
        s.serialize_field("code", self.code())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}

impl From<Error> for CommandError {
    fn from(e: Error) -> Self {
        match e {
            Error::NotFound(_) | Error::InvalidSetting { .. } => {
                CommandError::InvalidArgument(e.to_string())
            }
            _ => CommandError::Internal(e.to_string()),
        }
    }
}

impl From<StoreError> for CommandError {
    fn from(e: StoreError) -> Self {
        match e {
            StoreError::Db(_) | StoreError::SchemaTooNew { .. } => CommandError::Db(e.to_string()),
            StoreError::File { .. } => CommandError::Internal(e.to_string()),
            StoreError::Base(e) => e.into(),
        }
    }
}
