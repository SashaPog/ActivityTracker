//! Core of the activity tracker: data model, collector (heartbeat merging and
//! the activity state machine), privacy, categories, storage and statistics.
//!
//! See `docs/SPEC.md` for the specification.

pub mod browser;
pub mod browsers;
pub mod collector;
pub mod db;
pub mod error;
pub mod flavour;
pub mod live;
pub mod logging;
pub mod model;
pub mod overlay;
pub mod pause;
pub mod platform;
pub mod runtime;
pub mod source;
pub mod stats;
pub mod web;

pub use error::{Error, Result};

#[cfg(test)]
mod tests;
