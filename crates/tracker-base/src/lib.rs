//! What every crate of the tracker shares: the model, the clock, the traits
//! between the parts, and the rules for sites and browsers. Uses nothing else
//! of ours, and no database.
#![forbid(unsafe_code)]

pub mod browsers;
pub mod draft;
pub mod error;
pub mod flavour;
pub mod live;
pub mod logging;
pub mod model;
pub mod modules;
pub mod pause;
pub mod privacy;
pub mod source;
pub mod stage;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
pub mod unlock;
pub mod web;

pub use error::{Error, Result};
