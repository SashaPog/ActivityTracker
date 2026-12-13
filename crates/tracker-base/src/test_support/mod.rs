//! Helpers shared by the tests of several crates (feature `test-support`).

pub mod rng;

/// How long a test waits for something that has to come. It only ends a test
/// that hangs: no result may depend on real time.
pub const HANG: std::time::Duration = std::time::Duration::from_secs(60);
