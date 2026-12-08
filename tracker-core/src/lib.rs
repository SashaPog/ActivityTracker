//! Core of the activity tracker: data model, collector (heartbeat merging and
//! the activity state machine), privacy, categories, storage and statistics.
//!
//! See `docs/SPEC.md` for the specification.

pub mod error;
pub mod model;

pub use error::{Error, Result};
