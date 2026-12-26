//! Is the user there, and is tracking on (SPEC §4.3, §6.6)?
//!
//! Pure. Coming back, from away or from a pause, counts as input at that
//! moment: the person was not idle while nobody could tell.

use tracker_base::model::{AwayReason, Heartbeat, SystemEventKind};

use super::away::AwayFlags;

/// The away state before and after a system event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AwayChange {
    pub before: Option<AwayReason>,
    pub after: Option<AwayReason>,
}

#[derive(Debug)]
pub struct Presence {
    away: AwayFlags,
    /// Heartbeats are dropped, and system events only update the away flags.
    paused: bool,
    /// Coming back counts as input at this time.
    input_floor_ms: i64,
    /// Input that a program made counts as the user's (SPEC §2.2.1).
    pub trust_synthetic: bool,
}

impl Default for Presence {
    fn default() -> Self {
        Self {
            away: AwayFlags::new(),
            paused: false,
            input_floor_ms: i64::MIN,
            trust_synthetic: false,
        }
    }
}

impl Presence {
    pub fn new(trust_synthetic: bool) -> Self {
        Self {
            trust_synthetic,
            ..Self::default()
        }
    }

    /// `hb` with synthetic input counted as input, if it is trusted.
    pub fn as_trusted(&self, hb: &Heartbeat) -> Option<Heartbeat> {
        self.trust_synthetic.then(|| hb.with_synthetic_as_input())
    }

    /// Why the user is away; `None` while present.
    pub fn away_reason(&self) -> Option<AwayReason> {
        self.away.reason()
    }

    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Applies a system event at `ts_ms`. Returns the change if there is one
    /// to record: while paused nothing is stored, but the flags still follow,
    /// so resuming knows whether the user is away.
    pub fn on_event(&mut self, kind: SystemEventKind, ts_ms: i64) -> Option<AwayChange> {
        let before = self.away.reason();
        self.away.apply(kind);
        let after = self.away.reason();
        if before == after || self.paused {
            return None;
        }
        if after.is_none() {
            self.came_back(ts_ms);
        }
        Some(AwayChange { before, after })
    }

    /// False if tracking was paused already.
    pub fn pause(&mut self) -> bool {
        !std::mem::replace(&mut self.paused, true)
    }

    /// False if tracking was not paused. A user who is away (locked while
    /// paused) does not come back by this.
    pub fn resume(&mut self, ts_ms: i64) -> bool {
        let was_paused = std::mem::replace(&mut self.paused, false);
        if was_paused && self.away.reason().is_none() {
            self.came_back(ts_ms);
        }
        was_paused
    }

    /// The last input of `hb`, or coming back if that was later.
    pub fn input_ms(&self, hb: &Heartbeat) -> i64 {
        hb.input_ms().max(self.input_floor_ms)
    }

    /// The wall clock changed to `now_ms`: a time on the old clock may lie in
    /// the future now.
    pub fn on_clock_jump(&mut self, now_ms: i64) {
        self.input_floor_ms = self.input_floor_ms.min(now_ms);
    }

    fn came_back(&mut self, ts_ms: i64) {
        self.input_floor_ms = self.input_floor_ms.max(ts_ms);
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use tracker_base::model::PassiveReason;
    use tracker_base::modules::ModuleSet;

    fn input_ms(p: &Presence, last_input_ms: i64) -> i64 {
        p.input_ms(&Heartbeat {
            ts_ms: 0,
            mono_ms: 0,
            window: None,
            last_input_ms,
            last_gamepad_ms: None,
            last_synthetic_ms: None,
            signals: PassiveReason::NONE,
            modules: ModuleSet::all(),
            audible_others: Arc::default(),
        })
    }

    #[test]
    fn reports_changes_only_and_coming_back_is_input() {
        let mut p = Presence::default();
        let locked = p.on_event(SystemEventKind::Lock, 1000);
        assert_eq!(
            locked,
            Some(AwayChange {
                before: None,
                after: Some(AwayReason::Lock)
            })
        );
        assert_eq!(p.on_event(SystemEventKind::Lock, 2000), None, "no change");
        assert_eq!(input_ms(&p, 500), 500, "leaving is not input");
        assert!(p.on_event(SystemEventKind::Unlock, 9000).is_some());
        assert_eq!(p.away_reason(), None);
        assert_eq!(input_ms(&p, 500), 9000);
        assert_eq!(input_ms(&p, 9500), 9500, "later input wins");
    }

    #[test]
    fn while_paused_only_the_flags_follow() {
        let mut p = Presence::default();
        assert!(p.pause());
        assert!(!p.pause(), "already paused");
        assert_eq!(p.on_event(SystemEventKind::Lock, 1000), None);
        assert!(p.resume(2000));
        assert_eq!(p.away_reason(), Some(AwayReason::Lock));
        assert_eq!(input_ms(&p, 500), 500, "still away: no input");
        assert!(!p.resume(3000), "not paused");
    }

    #[test]
    fn resuming_is_input() {
        let mut p = Presence::default();
        p.pause();
        p.resume(2000);
        assert_eq!(input_ms(&p, 500), 2000);
    }

    #[test]
    fn a_clock_set_back_leaves_no_input_in_the_future() {
        let mut p = Presence::default();
        p.on_event(SystemEventKind::Lock, 1000);
        p.on_event(SystemEventKind::Unlock, 9000);
        p.on_clock_jump(4000);
        assert_eq!(input_ms(&p, 500), 4000);
    }
}
