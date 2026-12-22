//! Is this heartbeat usable, and what happened since the last one (SPEC §2.3)?
//!
//! Pure: it compares the wall clock and the monotonic clock of heartbeats and
//! system events, and says what it found. What follows from that is the
//! collector's part.

use tracker_base::model::{HEARTBEAT_MS, Heartbeat, SystemEvent, SystemEventKind};

use super::merger::MERGE_GAP_MS;

/// A hole between heartbeats longer than this with no system event becomes
/// `away/unknown` (SPEC §2.3): missed sleep, hung process.
pub const UNKNOWN_AWAY_GAP_MS: i64 = 60_000;

/// Wall and monotonic deltas differing by more than this are a clock change
/// (SPEC §2.3).
pub const CLOCK_JUMP_MS: u64 = 5000;

/// A moment on both clocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moment {
    pub ts_ms: i64,
    pub mono_ms: u64,
}

impl Moment {
    /// Monotonic time from here to `later`.
    fn mono_until(self, later: Moment) -> i64 {
        i64::try_from(later.mono_ms.saturating_sub(self.mono_ms)).unwrap_or(i64::MAX)
    }

    /// How far the wall clock moved beyond the monotonic clock from here to
    /// `later`. Positive: the wall clock moved forward.
    fn skew_until(self, later: Moment) -> i64 {
        later
            .ts_ms
            .saturating_sub(self.ts_ms)
            .saturating_sub(self.mono_until(later))
    }
}

impl From<&Heartbeat> for Moment {
    fn from(hb: &Heartbeat) -> Self {
        Self {
            ts_ms: hb.ts_ms,
            mono_ms: hb.mono_ms,
        }
    }
}

impl From<&SystemEvent> for Moment {
    fn from(ev: &SystemEvent) -> Self {
        Self {
            ts_ms: ev.ts_ms,
            mono_ms: ev.mono_ms,
        }
    }
}

/// What lies between the previous heartbeat and this one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Since {
    /// Nothing to handle: no hole, or a system event in it already set the
    /// boundaries.
    Steady,
    /// The wall clock moved by `skew_ms` relative to the monotonic clock.
    ClockJump { skew_ms: i64 },
    /// No heartbeats for longer than [`MERGE_GAP_MS`].
    Gap,
    /// No heartbeats for longer than [`UNKNOWN_AWAY_GAP_MS`], from `start_ms`.
    LongGap { start_ms: i64 },
}

/// Remembers the last heartbeat and the last system event.
#[derive(Debug, Default)]
pub struct TimeGuard {
    previous: Option<Moment>,
    /// The latest system event, pause or resume. Heartbeats sampled before it
    /// arrive late; the clock check also measures against it.
    last_event: Option<Moment>,
    /// The last suspend, for the resume log line that shows whether the
    /// monotonic clock counted the sleep.
    suspended: Option<Moment>,
}

impl TimeGuard {
    /// Sampled before the last system event, so no longer true.
    pub fn is_late(&self, hb: &Heartbeat) -> bool {
        self.last_event.is_some_and(|e| hb.mono_ms < e.mono_ms)
    }

    /// Remembers the latest event time: heartbeats sampled before it are
    /// late, and a hole containing it is not a [`Since::LongGap`].
    pub fn note_event(&mut self, at: Moment) {
        if self.last_event.is_none_or(|e| at.mono_ms >= e.mono_ms) {
            self.last_event = Some(at);
        }
    }

    /// Like [`Self::note_event`]; on resume also logs how long the sleep was
    /// on each clock: equal values confirm that the monotonic clock counts
    /// sleep (SPEC §2.3).
    pub fn note_system_event(&mut self, ev: &SystemEvent) {
        let at = Moment::from(ev);
        self.note_event(at);
        if ev.kind == SystemEventKind::Suspend {
            self.suspended = Some(at);
        }
        if ev.kind == SystemEventKind::Resume
            && let Some(suspended) = self.suspended.take()
        {
            tracing::info!(
                wall_ms = at.ts_ms.saturating_sub(suspended.ts_ms),
                mono_ms = at.mono_ms.saturating_sub(suspended.mono_ms),
                "resumed from sleep"
            );
        }
    }

    /// Compares `hb` with the previous heartbeat, which it replaces. The hole
    /// is `mono delta - HEARTBEAT_MS`, the same measure as the merge rule.
    pub fn check(&mut self, hb: &Heartbeat) -> Since {
        let now = Moment::from(hb);
        let Some(previous) = self.previous.replace(now) else {
            return Since::Steady;
        };
        let event = self.last_event.filter(|e| e.mono_ms > previous.mono_ms);
        let skew_ms = largest_skew(previous, event, now);
        if skew_ms.unsigned_abs() > CLOCK_JUMP_MS {
            return Since::ClockJump { skew_ms };
        }
        let hole = previous.mono_until(now).saturating_sub(HEARTBEAT_MS);
        if hole <= MERGE_GAP_MS || event.is_some() {
            Since::Steady
        } else if hole > UNKNOWN_AWAY_GAP_MS {
            Since::LongGap {
                start_ms: previous.ts_ms.saturating_add(HEARTBEAT_MS),
            }
        } else {
            Since::Gap
        }
    }
}

/// Against the previous heartbeat, and against an event since then: a jump
/// right after the event is caught even if the monotonic clock did not count
/// a sleep before it.
fn largest_skew(previous: Moment, event: Option<Moment>, now: Moment) -> i64 {
    let skew = previous.skew_until(now);
    match event.map(|e| e.skew_until(now)) {
        Some(since_event) if since_event.unsigned_abs() > skew.unsigned_abs() => since_event,
        _ => skew,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use tracker_base::model::PassiveReason;
    use tracker_base::modules::ModuleSet;

    const T0: i64 = 1_765_000_000_000;

    /// A heartbeat `wall` ms and `mono` ms after the start.
    fn hb(wall: i64, mono: u64) -> Heartbeat {
        Heartbeat {
            ts_ms: T0 + wall,
            mono_ms: mono,
            window: None,
            last_input_ms: T0,
            last_gamepad_ms: None,
            last_synthetic_ms: None,
            signals: PassiveReason::NONE,
            modules: ModuleSet::all(),
            audible_others: Arc::default(),
        }
    }

    fn at(wall: i64, mono: u64) -> Moment {
        Moment::from(&hb(wall, mono))
    }

    /// What a guard that saw a heartbeat at 0 says about `next`.
    fn after_start(event: Option<Moment>, next: &Heartbeat) -> Since {
        let mut guard = TimeGuard::default();
        assert_eq!(guard.check(&hb(0, 0)), Since::Steady, "nothing before it");
        if let Some(event) = event {
            guard.note_event(event);
        }
        guard.check(next)
    }

    #[test]
    fn a_hole_is_measured_from_the_end_of_the_last_heartbeat() {
        assert_eq!(after_start(None, &hb(1000, 1000)), Since::Steady);
        assert_eq!(after_start(None, &hb(4000, 4000)), Since::Steady);
        assert_eq!(after_start(None, &hb(4001, 4001)), Since::Gap);
        assert_eq!(after_start(None, &hb(61_000, 61_000)), Since::Gap);
        assert_eq!(
            after_start(None, &hb(61_001, 61_001)),
            Since::LongGap {
                start_ms: T0 + 1000
            }
        );
    }

    #[test]
    fn an_event_in_the_hole_explains_it() {
        let lock = Some(at(500, 500));
        assert_eq!(after_start(lock, &hb(90_000, 90_000)), Since::Steady);
        // One before the last heartbeat does not.
        let mut guard = TimeGuard::default();
        guard.note_event(at(0, 0));
        guard.check(&hb(1000, 1000));
        assert_eq!(guard.check(&hb(9000, 9000)), Since::Gap);
    }

    #[test]
    fn clocks_that_disagree_by_more_than_5_s_are_a_jump() {
        assert_eq!(after_start(None, &hb(6000, 1000)), Since::Steady);
        let forward = after_start(None, &hb(6001, 1000));
        assert_eq!(forward, Since::ClockJump { skew_ms: 5001 });
        let back = after_start(None, &hb(-9000, 1000));
        assert_eq!(back, Since::ClockJump { skew_ms: -10_000 });
    }

    #[test]
    fn a_jump_after_an_event_is_found_even_if_the_sleep_hides_it() {
        // The monotonic clock stood still for a 10 s sleep, then the wall
        // clock went back 10 s: both clocks agree again over the whole hole.
        let resume = Some(at(10_500, 500));
        let since = after_start(resume, &hb(1000, 1000));
        assert_eq!(since, Since::ClockJump { skew_ms: -10_000 });
    }

    #[test]
    fn heartbeats_sampled_before_the_last_event_are_late() {
        let mut guard = TimeGuard::default();
        assert!(!guard.is_late(&hb(0, 0)));
        guard.note_event(at(5000, 5000));
        assert!(guard.is_late(&hb(4999, 4999)));
        assert!(!guard.is_late(&hb(5000, 5000)));
        guard.note_event(at(3000, 3000)); // an older event changes nothing
        assert!(guard.is_late(&hb(4999, 4999)));
    }
}
