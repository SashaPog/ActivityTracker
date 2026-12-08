//! Core of the activity tracker: data model, collector (heartbeat merging and
//! the activity state machine), privacy, categories, storage and statistics.
//!
//! See `docs/SPEC.md` for the specification.

pub mod collector;
pub mod db;
pub mod error;
pub mod logging;
pub mod model;
pub mod platform;
pub mod runtime;

pub use error::{Error, Result};
