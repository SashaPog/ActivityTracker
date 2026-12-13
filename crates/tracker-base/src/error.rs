//! The shared error type. It knows nothing of SQLite: the store has its own
//! (`tracker_store::StoreError`), which takes this one in.

use thiserror::Error;

/// Errors shared by all crates of the tracker.
///
/// Variants are added as modules land (database, platform, protocol, ...).
#[derive(Debug, Error)]
pub enum Error {
    /// An invariant inside the tracker was violated. Indicates a bug.
    #[error("internal invariant violated: {0}")]
    Invariant(String),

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
