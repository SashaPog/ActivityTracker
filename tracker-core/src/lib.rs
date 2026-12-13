//! Core of the activity tracker: data model, collector (heartbeat merging and
//! the activity state machine), privacy, categories, storage and statistics.
//!
//! See `docs/SPEC.md` for the specification.

pub mod browser;
pub mod collector;
pub mod overlay;
pub mod platform;
pub mod runtime;
