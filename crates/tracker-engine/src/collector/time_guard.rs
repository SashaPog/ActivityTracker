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

/// A jump forward is taken back if the wall clock jumps back by about as much
/// within this much monotonic time (SPEC §2.3).
pub const UNDO_WINDOW_MS: i64 = 60 * 60_000;

/// The time recorded from `from_ms` on was stamped by a wrong clock, `by_ms`
/// ahead of the right one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Undo {
    pub from_ms: i64,
    pub by_ms: i64,
}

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
    /// The last jump forward, if it can be taken back.
    ahead: Option<(Moment, Undo)>,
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

    /// Notes the jump by `skew_ms` found at `hb`; the time before it ends at
    /// `stored_end_ms`. A jump back that cancels a recent one forward says what
    /// was stamped wrongly.
    ///
    /// Not if the earlier time already reaches into the new clock (a system
    /// event came first): moving the later time back would overlap it.
    pub fn note_jump(&mut self, hb: &Heartbeat, skew_ms: i64, stored_end_ms: i64) -> Option<Undo> {
        let now = Moment::from(hb);
        let ahead = self.ahead.take();
        if skew_ms > 0 {
            let by_ms = skew_ms.min(now.ts_ms.saturating_sub(stored_end_ms));
            let from_ms = now.ts_ms;
            let clear = skew_ms - by_ms <= CLOCK_JUMP_MS.cast_signed();
            self.ahead = clear.then_some((now, Undo { from_ms, by_ms }));
            return None;
        }
        let (since, undo) = ahead?;
        let cancels = undo.by_ms.saturating_add(skew_ms).unsigned_abs() <= CLOCK_JUMP_MS;
        let recent = since.mono_until(now) <= UNDO_WINDOW_MS;
        (cancels && recent).then_some(undo)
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
        assert_eq!(forward, jump(5001));
        let back = after_start(None, &hb(-9000, 1000));
        assert_eq!(back, jump(-10_000));
    }

    #[test]
    fn a_jump_after_an_event_is_found_even_if_the_sleep_hides_it() {
        // The monotonic clock stood still for a 10 s sleep, then the wall
        // clock went back 10 s: both clocks agree again over the whole hole.
        let resume = Some(at(10_500, 500));
        let since = after_start(resume, &hb(1000, 1000));
        assert_eq!(since, jump(-10_000));
    }

    fn jump(skew_ms: i64) -> Since {
        Since::ClockJump { skew_ms }
    }

    const H: i64 = 3_600_000;

    /// What a guard says when the clock goes an hour ahead and, `after`
    /// monotonic ms later, back by `back`; before the first jump, time was
    /// stored up to `stored_end`.
    fn there_and_back(after: u64, back: i64, stored_end: i64) -> Option<Undo> {
        let mut guard = TimeGuard::default();
        let ahead = hb(H + 1000, 1000);
        assert_eq!(guard.note_jump(&ahead, H, T0 + stored_end), None);
        let wall = H + 1000 + i64::try_from(after).expect("ms") - back;
        guard.note_jump(&hb(wall, 1000 + after), -back, i64::MIN)
    }

    #[test]
    fn a_jump_back_that_cancels_a_recent_one_forward_undoes_it() {
        let undo = Some(Undo {
            from_ms: T0 + H + 1000,
            by_ms: H,
        });
        assert_eq!(there_and_back(1000, H, 1000), undo);
        // Not by about as much, or too long after.
        assert_eq!(there_and_back(1000, H / 2, 1000), None);
        assert_eq!(there_and_back(3_600_001, H, 1000), None);
        // Nor when the earlier time already reaches into the new clock.
        assert_eq!(there_and_back(1000, H, H), None);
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
