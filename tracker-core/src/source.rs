//! The seams between the operating system and the engine: who samples, and
//! where system events go. The shell connects the two sides.

use std::time::Duration;

use crate::model::{Heartbeat, SystemEventKind};

/// Produces one heartbeat per tick. Implemented by the Win32 sources; tests
/// use a fake.
pub trait HeartbeatSource {
    /// Samples all signals at wall time `ts_ms` / monotonic time `mono_ms`.
    fn sample(&mut self, ts_ms: i64, mono_ms: u64) -> Heartbeat;
}

/// Takes system events. Implemented by the engine's channel; tests use a fake.
pub trait SystemEventSink: Send {
    /// The engine's wall clock, UTC epoch ms.
    fn now_ms(&self) -> i64;
    /// Sends an event stamped with the current time. False once the engine
    /// has stopped.
    fn send(&self, kind: SystemEventKind) -> bool;
    /// Waits until everything sent before is stored, at most `timeout`. True
    /// on success.
    fn flush(&self, timeout: Duration) -> bool;
}
