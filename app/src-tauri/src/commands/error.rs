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
    /// The command belongs to a module that is switched off.
    #[error("{0}")]
    ModuleOff(String),
    /// A protected command while the dashboard is locked (SPEC §6.5).
    #[error("the PIN is needed")]
    PinRequired,
    /// A database call failed.
    #[error("{0}")]
    Db(String),
    /// A bug or broken invariant inside the app.
    #[error("{0}")]
    Internal(String),
}

/// Every `code` a command error can carry, for the UI's `ErrorCode`.
#[cfg(test)]
pub const CODES: [&str; 5] = [
    "invalid_argument",
    "module_off",
    "pin_required",
    "db",
    "internal",
];

impl CommandError {
    /// The stable `code` the UI switches on.
    pub const fn code(&self) -> &'static str {
        match self {
            CommandError::InvalidArgument(_) => "invalid_argument",
            CommandError::ModuleOff(_) => "module_off",
            CommandError::PinRequired => "pin_required",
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn errors_serialize_as_code_and_message() {
        let e = CommandError::InvalidArgument("limit must be at most 100".into());
        assert_eq!(
            serde_json::to_value(&e).expect("json"),
            json!({"code": "invalid_argument", "message": "limit must be at most 100"})
        );
        let db: CommandError = tracker_store::StoreError::Db(rusqlite::Error::InvalidQuery).into();
        assert_eq!(db.code(), "db");
        let internal: CommandError = tracker_base::Error::Invariant("x".into()).into();
        assert_eq!(internal.code(), "internal");
    }

    #[test]
    fn every_code_is_in_the_list_the_ui_gets() {
        let errors = [
            CommandError::InvalidArgument(String::new()),
            CommandError::ModuleOff(String::new()),
            CommandError::PinRequired,
            CommandError::Db(String::new()),
            CommandError::Internal(String::new()),
        ];
        let codes: Vec<_> = errors.iter().map(CommandError::code).collect();
        assert_eq!(codes, CODES);
    }

    #[test]
    fn a_module_that_is_off_has_its_own_code() {
        let e = CommandError::ModuleOff("the Browser module is off".into());
        assert_eq!(e.code(), "module_off");
    }
}
