//! Categories and productivity (SPEC §5.3). A category is resolved once per
//! distinct activity, from the names that the privacy gate let into the
//! database, so this module never sees anything that was not stored.
//!
//! Patterns, titles and addresses are never logged.
#![forbid(unsafe_code)]

mod model;
mod resolve;

pub use model::{MatchType, Outcome, Productivity, Rule, Subject};
pub use resolve::Rules;
