//! Core of the activity tracker: data model, collector (heartbeat merging and
//! the activity state machine), privacy, categories, storage and statistics.
//!
//! See `docs/SPEC.md` for the specification.
#![forbid(unsafe_code)]

pub mod collector;
pub mod overlay;
pub mod runtime;
