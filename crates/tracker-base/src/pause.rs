//! Pausing tracking (SPEC §6.6, task 3.7): no samples at all while paused.
//!
//! [`PauseSwitch`] is shared by the runtime handle (pause/resume commands)
//! and the sampler, which reads it every tick without locking and ends a
//! timed pause itself once its time has come.

use std::sync::atomic::{AtomicI64, Ordering};

/// How long tracking is paused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pause {
    /// Until this wall time, UTC epoch ms; then tracking resumes by itself.
    Until(i64),
    /// Until resumed by hand.
    UntilResumed,
}

impl Pause {
    /// A pause of `minutes` from `now_ms`, or until resumed for `None`.
    pub fn for_minutes(now_ms: i64, minutes: Option<u32>) -> Self {
        match minutes {
            Some(m) => Pause::Until(now_ms.saturating_add(i64::from(m) * 60_000)),
            None => Pause::UntilResumed,
        }
    }

    /// True once a timed pause has run out at `now_ms`.
    pub fn is_over(self, now_ms: i64) -> bool {
        match self {
            Pause::Until(until) => now_ms >= until,
            Pause::UntilResumed => false,
        }
    }
}

/// Encoding in the atomic: not paused.
const RUNNING: i64 = 0;
/// Encoding in the atomic: paused until resumed.
const UNTIL_RESUMED: i64 = i64::MAX;

fn encode(p: Option<Pause>) -> i64 {
    match p {
        None => RUNNING,
        Some(Pause::UntilResumed) => UNTIL_RESUMED,
        // Real times are far from both sentinels; clamp to stay off them.
        Some(Pause::Until(t)) => t.clamp(1, UNTIL_RESUMED - 1),
    }
}

fn decode(v: i64) -> Option<Pause> {
    match v {
        RUNNING => None,
        UNTIL_RESUMED => Some(Pause::UntilResumed),
        t => Some(Pause::Until(t)),
    }
}

/// The current pause, readable from any thread without locking.
#[derive(Debug, Default)]
pub struct PauseSwitch(AtomicI64);

impl PauseSwitch {
    pub fn new(initial: Option<Pause>) -> Self {
        Self(AtomicI64::new(encode(initial)))
    }

    pub fn get(&self) -> Option<Pause> {
        decode(self.0.load(Ordering::Acquire))
    }

    /// Sets the pause and returns the previous one.
    pub fn set(&self, p: Option<Pause>) -> Option<Pause> {
        decode(self.0.swap(encode(p), Ordering::AcqRel))
    }

    /// Ends the pause if it has run out at `now_ms` and was not changed
    /// meanwhile. True for exactly one caller per expired pause.
    pub fn expire(&self, now_ms: i64) -> bool {
        let cur = self.0.load(Ordering::Acquire);
        match decode(cur) {
            Some(p) if p.is_over(now_ms) => self
                .0
                .compare_exchange(cur, RUNNING, Ordering::AcqRel, Ordering::Acquire)
                .is_ok(),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minutes_and_until_resumed() {
        assert_eq!(Pause::for_minutes(1000, Some(15)), Pause::Until(901_000));
        assert_eq!(Pause::for_minutes(1000, None), Pause::UntilResumed);
        assert!(!Pause::Until(5000).is_over(4999));
        assert!(Pause::Until(5000).is_over(5000));
        assert!(!Pause::UntilResumed.is_over(i64::MAX));
    }

    #[test]
    fn switch_round_trips() {
        let s = PauseSwitch::new(None);
        assert_eq!(s.get(), None);
        assert_eq!(s.set(Some(Pause::Until(42))), None);
        assert_eq!(s.get(), Some(Pause::Until(42)));
        assert_eq!(s.set(Some(Pause::UntilResumed)), Some(Pause::Until(42)));
        assert_eq!(s.get(), Some(Pause::UntilResumed));
        assert_eq!(s.set(None), Some(Pause::UntilResumed));
        assert_eq!(s.get(), None);
    }

    #[test]
    fn expire_ends_only_a_run_out_timed_pause_once() {
        let s = PauseSwitch::new(Some(Pause::Until(5000)));
        assert!(!s.expire(4999));
        assert!(s.expire(5000));
        assert!(!s.expire(5000), "already ended");
        assert_eq!(s.get(), None);
        let s = PauseSwitch::new(Some(Pause::UntilResumed));
        assert!(!s.expire(i64::MAX));
        assert_eq!(s.get(), Some(Pause::UntilResumed));
    }
}
