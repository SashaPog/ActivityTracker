//! The per-tick activity state machine (SPEC §4.3). Away is handled before it, in the collector
//! ([`super::away`]); it is not ticked while away.
//!
//! Pure: it sees only the tick time and the latest input time, and tells the
//! collector which phase the tick is in. The collector owns the pending
//! buffer and the retroactive rewrite.

use tracker_base::model::{PassiveReason, State};

/// Where a tick falls relative to the AFK threshold `T`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// `idle < T`: the sample is recorded as `active` and is *pending*.
    Active,
    /// The first tick with `idle >= T` since the last input: pending time
    /// from the last input up to now is reclassified (retroactive rewrite).
    Crossing,
    /// After the crossing tick, until the next input.
    Idle,
}

/// The result of one tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eval {
    pub phase: Phase,
    /// The input time moved since the previous tick (or this is the first
    /// tick): pending time before it is confirmed `active`.
    pub input_advanced: bool,
}

/// Tracks the threshold crossing per input time.
#[derive(Debug, Clone, Default)]
pub struct StateMachine {
    last_input_ms: Option<i64>,
    crossed: bool,
}

impl StateMachine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Evaluates a tick at `now_ms` whose latest input is `input_ms`, with
    /// the threshold of the app in front. Only input ends idle time: a focus
    /// change to an app with a longer threshold does not.
    ///
    /// Any change of `input_ms` counts as new input, including a step back
    /// after a clock change, so the crossing is re-armed.
    pub fn tick(&mut self, now_ms: i64, input_ms: i64, threshold_ms: i64) -> Eval {
        let input_advanced = self.last_input_ms != Some(input_ms);
        if input_advanced {
            self.last_input_ms = Some(input_ms);
            self.crossed = false;
        }
        let idle_ms = now_ms.saturating_sub(input_ms);
        let phase = if self.crossed {
            Phase::Idle
        } else if idle_ms < threshold_ms {
            Phase::Active
        } else {
            self.crossed = true;
            Phase::Crossing
        };
        Eval {
            phase,
            input_advanced,
        }
    }
}

/// The state of idle time (`idle >= T`): `passive` when an allowed passive
/// signal is present, else `afk`.
pub const fn idle_state(signal: PassiveReason) -> State {
    if signal.is_empty() {
        State::Afk
    } else {
        State::Passive
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const T: i64 = 180_000;

    fn phase(sm: &mut StateMachine, now: i64, input: i64) -> Phase {
        sm.tick(now, input, T).phase
    }

    #[test]
    fn active_below_threshold_then_one_crossing_then_idle() {
        let mut sm = StateMachine::new();
        assert_eq!(phase(&mut sm, 0, 0), Phase::Active);
        assert_eq!(phase(&mut sm, T - 1, 0), Phase::Active);
        assert_eq!(phase(&mut sm, T, 0), Phase::Crossing);
        assert_eq!(phase(&mut sm, T + 1000, 0), Phase::Idle);
        assert_eq!(phase(&mut sm, T + 9000, 0), Phase::Idle);
    }

    #[test]
    fn new_input_re_arms_the_crossing() {
        let mut sm = StateMachine::new();
        sm.tick(T, 0, T);
        let e = sm.tick(T + 1000, T + 500, T);
        assert_eq!(
            e,
            Eval {
                phase: Phase::Active,
                input_advanced: true
            }
        );
        assert_eq!(phase(&mut sm, 2 * T + 500, T + 500), Phase::Crossing);
    }

    #[test]
    fn input_advanced_on_first_tick_and_on_change_only() {
        let mut sm = StateMachine::new();
        assert!(sm.tick(0, 0, T).input_advanced);
        assert!(!sm.tick(1000, 0, T).input_advanced);
        assert!(sm.tick(2000, 1500, T).input_advanced);
        assert!(sm.tick(3000, 1000, T).input_advanced, "a step back counts");
    }

    #[test]
    fn starting_while_idle_crosses_on_the_first_tick() {
        let mut sm = StateMachine::new();
        assert_eq!(phase(&mut sm, 10 * T, 0), Phase::Crossing);
    }

    #[test]
    fn a_longer_threshold_does_not_end_idle_time() {
        let mut sm = StateMachine::new();
        assert_eq!(sm.tick(60_000, 0, 60_000).phase, Phase::Crossing);
        assert_eq!(sm.tick(61_000, 0, 300_000).phase, Phase::Idle);
        assert_eq!(sm.tick(62_000, 61_500, 300_000).phase, Phase::Active);
    }

    #[test]
    fn idle_state_follows_the_signal() {
        assert_eq!(idle_state(PassiveReason::NONE), State::Afk);
        assert_eq!(idle_state(PassiveReason::AUDIO), State::Passive);
    }
}
