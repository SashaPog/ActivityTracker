//! The seam between the engine and the modules that know more about a sample
//! than the sampler saw.

use crate::draft::Draft;
use crate::model::Heartbeat;

/// Adds what one module knows to the draft of a sample. The engine runs the
/// stages it was given once per heartbeat, in order, while the user is there
/// and tracking isn't paused. Without any, it records what the sampler saw.
///
/// What a stage writes still has to pass the privacy gate.
pub trait Stage: Send + std::fmt::Debug {
    fn run<'a>(&mut self, hb: &'a Heartbeat, draft: &mut Draft<'a>);
}
