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
