//! Core of the activity tracker: data model, collector (heartbeat merging and
//! the activity state machine), privacy, categories, storage and statistics.
//!
//! See `docs/SPEC.md` for the specification.

pub mod browser;
pub mod collector;
pub mod db;
pub mod error;
pub mod flavour;
pub mod logging;
pub mod model;
pub mod overlay;
pub mod pause;
pub mod platform;
pub mod runtime;
pub mod stats;

pub use error::{Error, Result};

#[cfg(test)]
mod tests;
