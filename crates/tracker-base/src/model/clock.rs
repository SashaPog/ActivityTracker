//! The [`Clock`]: real, and fake for tests (SPEC §1).

use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Source of time for the collector. Tests use [`FakeClock`].
pub trait Clock: Send + Sync {
    /// Wall clock, UTC epoch ms. May jump (time change, NTP).
    fn now_ms(&self) -> i64;
    /// Monotonic ms since an arbitrary origin. Never goes backwards.
    fn mono_ms(&self) -> u64;
}

/// The real clock: `SystemTime` for wall time, `Instant` for monotonic time.
#[derive(Debug, Clone, Copy)]
pub struct SystemClock {
    origin: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> i64 {
        match SystemTime::now().duration_since(UNIX_EPOCH) {
            Ok(d) => i64::try_from(d.as_millis()).unwrap_or(i64::MAX),
            // System clock set before 1970: report negative ms rather than panic.
            Err(e) => -i64::try_from(e.duration().as_millis()).unwrap_or(i64::MAX),
        }
    }

    fn mono_ms(&self) -> u64 {
        u64::try_from(self.origin.elapsed().as_millis()).unwrap_or(u64::MAX)
    }
}

/// A manually driven clock for deterministic tests.
///
/// [`advance`](Self::advance) moves both clocks together; [`jump_wall`](Self::jump_wall)
/// moves only the wall clock, simulating a time change.
#[derive(Debug, Default)]
pub struct FakeClock {
    wall_ms: AtomicI64,
    mono_ms: AtomicU64,
}

impl FakeClock {
    /// Starts at wall time `wall_ms` and monotonic time 0.
    pub fn new(wall_ms: i64) -> Self {
        Self {
            wall_ms: AtomicI64::new(wall_ms),
            mono_ms: AtomicU64::new(0),
        }
    }

    /// Advances wall and monotonic time by `ms`.
    pub fn advance(&self, ms: u64) {
        self.mono_ms.fetch_add(ms, Ordering::SeqCst);
        self.wall_ms
            .fetch_add(i64::try_from(ms).unwrap_or(i64::MAX), Ordering::SeqCst);
    }

    /// Shifts only the wall clock by `delta_ms` (may be negative).
    pub fn jump_wall(&self, delta_ms: i64) {
        self.wall_ms.fetch_add(delta_ms, Ordering::SeqCst);
    }
}

impl Clock for FakeClock {
    fn now_ms(&self) -> i64 {
        self.wall_ms.load(Ordering::SeqCst)
    }

    fn mono_ms(&self) -> u64 {
        self.mono_ms.load(Ordering::SeqCst)
    }
}
