//! Active, passive or AFK (SPEC §4.3), and what that makes of earlier time.
//!
//! A sample under the threshold is `active` and *pending*. On the tick that
//! crosses the threshold, the pending time since the last input turns out to
//! be `passive` or `afk`: it becomes the [`IdleJudge::rewrite`], a plan that
//! stays until the collector says it is stored.
//!
//! No storage of its own; the rules of the app in front are read through the
//! store and cached.

use tracker_base::model::{AppId, Heartbeat, IdleRules, PassiveReason, SampleKey, Segment, State};
use tracker_signals::input::recent_synthetic_age;
use tracker_store::{Result, SegmentStore};

use super::pending::{Pending, PendingRun};
use super::state::{Phase, StateMachine, idle_state};

/// Default passive cap (SPEC §4.2.1): idle time is `afk` once the last input
/// is longer ago than this.
pub const DEFAULT_PASSIVE_CAP_MS: i64 =
    tracker_store::settings::DEFAULT_PASSIVE_CAP_H as i64 * 3_600_000;

/// What the judge needs to know about a sample.
#[derive(Debug, Clone, Copy)]
pub struct Evidence {
    pub now_ms: i64,
    pub input_ms: i64,
    pub rules: IdleRules,
    /// Every passive signal there is; the rules say which count.
    pub signals: PassiveReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    pub state: State,
    /// The signals that count for this app.
    pub signal: PassiveReason,
    pub idle_ms: i64,
    /// The threshold was crossed now: the pending time has to be rewritten.
    pub crossing: bool,
}

#[derive(Debug)]
pub struct IdleJudge {
    state: StateMachine,
    pending: Pending,
    /// Time that was pending and is stored as `active`, as it should be.
    rewrite: Vec<Segment>,
    /// Rules of the app last in front.
    rules: Option<(Option<AppId>, IdleRules)>,
    passive_cap_ms: i64,
    /// State of the current idle time, for the log; `None` while active.
    logged: Option<State>,
}

impl Default for IdleJudge {
    fn default() -> Self {
        Self {
            state: StateMachine::new(),
            pending: Pending::new(),
            rewrite: Vec::new(),
            rules: None,
            passive_cap_ms: DEFAULT_PASSIVE_CAP_MS,
            logged: None,
        }
    }
}

impl IdleJudge {
    /// Idle time is `afk` once the last input is longer ago than this.
    pub fn set_passive_cap_hours(&mut self, hours: u32) {
        self.passive_cap_ms = i64::from(hours) * 3_600_000;
    }

    /// The idle rules of the app in front; the global ones without one.
    pub fn rules(
        &mut self,
        store: &mut impl SegmentStore,
        app: Option<AppId>,
    ) -> Result<IdleRules> {
        match self.rules {
            Some((known, rules)) if known == app => Ok(rules),
            _ => {
                let rules = store.idle_rules(app)?;
                self.rules = Some((app, rules));
                Ok(rules)
            }
        }
    }

    /// Reads the rules again next time, so that changed settings take effect.
    pub fn forget_rules(&mut self) {
        self.rules = None;
    }

    /// Judges a sample. Input confirms the pending time before it as `active`.
    pub fn judge(&mut self, e: &Evidence) -> Verdict {
        let idle_ms = e.now_ms.saturating_sub(e.input_ms);
        let eval = self.state.tick(e.now_ms, e.input_ms, e.rules.threshold_ms);
        if eval.input_advanced {
            self.pending.confirm(e.input_ms);
        }
        let signal = if idle_ms > self.passive_cap_ms {
            PassiveReason::NONE
        } else {
            e.rules.policy.filter(e.signals)
        };
        Verdict {
            state: match eval.phase {
                Phase::Active => State::Active,
                Phase::Crossing | Phase::Idle => idle_state(signal),
            },
            signal,
            idle_ms,
            crossing: eval.phase == Phase::Crossing,
        }
    }

    /// An `active` sample is pending until the next input.
    pub fn add_pending(&mut self, ts_ms: i64, key: SampleKey, signal: PassiveReason) {
        self.pending.push(ts_ms, key, signal);
    }

    /// Forgets the pending time; it stays `active` (going away while under
    /// the threshold, SPEC §4.3).
    pub fn forget_pending(&mut self) {
        self.pending.clear();
    }

    pub fn pending(&self) -> &[PendingRun] {
        self.pending.runs()
    }

    pub fn pending_since_ms(&self) -> Option<i64> {
        self.pending().first().map(|r| r.start_ms)
    }

    /// On the crossing tick: the pending time joins the rewrite. False if
    /// there is none.
    pub fn plan_rewrite(&mut self) -> Result<bool> {
        let segs = self.pending.resolve()?;
        let planned = !segs.is_empty();
        self.rewrite.extend(segs);
        Ok(planned)
    }

    /// Segments that have to replace the stored time they cover. They stay
    /// here until [`Self::rewritten`], whatever happens in between.
    pub fn rewrite(&self) -> &[Segment] {
        &self.rewrite
    }

    /// The rewrite is stored.
    pub fn rewritten(&mut self) {
        self.rewrite.clear();
    }

    /// Logs when idle time starts and when it changes between `passive` and
    /// `afk`, with the passive reason bits.
    pub fn log(&mut self, hb: &Heartbeat, v: &Verdict) {
        let exe = || hb.window.as_ref().map_or("<none>", |w| w.exe_name.as_str());
        if v.crossing
            && v.state == State::Afk
            && let Some(synthetic_age_ms) = recent_synthetic_age(hb.ts_ms, hb.last_synthetic_ms)
        {
            tracing::info!(
                exe = exe(),
                idle_ms = v.idle_ms,
                synthetic_age_ms,
                "turned AFK with recent synthetic input"
            );
        }
        let idle = (v.state != State::Active).then_some(v.state);
        if idle != std::mem::replace(&mut self.logged, idle) && idle.is_some() {
            tracing::info!(
                exe = exe(),
                state = v.state.as_str(),
                reasons = v.signal.0,
                idle_ms = v.idle_ms,
                "idle"
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{Layer, PassivePolicy};

    use super::*;

    const KEY: SampleKey = SampleKey {
        layer: Layer::Main,
        state: State::Active,
        app_id: Some(AppId(1)),
        title_id: None,
        url_id: None,
        site_id: None,
        alias_id: None,
        private: false,
        away_reason: None,
    };

    /// A sample at `now_s` with the last input at `input_s` and sound.
    fn evidence(now_s: i64, input_s: i64) -> Evidence {
        Evidence {
            now_ms: now_s * 1000,
            input_ms: input_s * 1000,
            rules: IdleRules {
                threshold_ms: 10_000,
                policy: PassivePolicy::All,
            },
            signals: PassiveReason::AUDIO,
        }
    }

    #[test]
    fn the_rewrite_stays_until_it_is_stored() {
        let mut judge = IdleJudge::default();
        for s in 0..10 {
            let v = judge.judge(&evidence(s, 0));
            assert_eq!((v.state, v.crossing), (State::Active, false));
            judge.add_pending(s * 1000, KEY, v.signal);
        }
        let v = judge.judge(&evidence(10, 0));
        assert_eq!((v.state, v.crossing), (State::Passive, true));
        assert!(judge.plan_rewrite().expect("plan"));
        assert!(judge.pending().is_empty());

        // Neither input nor going away changes what that time was.
        judge.judge(&evidence(11, 11));
        judge.forget_pending();
        assert!(!judge.plan_rewrite().expect("plan"), "nothing new");
        let [seg] = judge.rewrite() else {
            panic!("one segment: {:?}", judge.rewrite());
        };
        assert_eq!((seg.start_ms, seg.end_ms), (0, 10_000));
        assert_eq!(seg.key.state, State::Passive);
        judge.rewritten();
        assert!(judge.rewrite().is_empty());
    }

    #[test]
    fn beyond_the_passive_cap_no_signal_counts() {
        let mut judge = IdleJudge::default();
        judge.set_passive_cap_hours(1);
        assert_eq!(judge.judge(&evidence(3600, 0)).state, State::Passive);
        let v = judge.judge(&evidence(3601, 0));
        assert_eq!((v.state, v.signal), (State::Afk, PassiveReason::NONE));
    }
}
