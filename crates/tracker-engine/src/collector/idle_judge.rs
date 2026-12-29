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
use tracker_store::{Result, SegmentStore};

use super::pending::{Pending, PendingRun};
use super::state::{Phase, StateMachine, idle_state};

/// Default passive cap (SPEC §4.2.1): idle time is `afk` once the last input
/// is longer ago than this.
pub const DEFAULT_PASSIVE_CAP_MS: i64 =
    tracker_store::settings::DEFAULT_PASSIVE_CAP_H as i64 * 3_600_000;

/// Which app's idle rules count.
#[derive(Debug, Clone, Copy)]
pub enum Front<'a> {
    Desktop,
    App(AppId),
    /// An app whose name privacy keeps out of the database.
    Unstored {
        exe_name: &'a str,
        exe_path: &'a str,
    },
}

/// The app the cached rules are of.
#[derive(Debug, PartialEq, Eq)]
enum Ruled {
    Desktop,
    App(AppId),
    Unstored(String),
}

impl Front<'_> {
    fn is(self, ruled: &Ruled) -> bool {
        match (self, ruled) {
            (Front::Desktop, Ruled::Desktop) => true,
            (Front::App(a), Ruled::App(b)) => a == *b,
            (Front::Unstored { exe_name, .. }, Ruled::Unstored(b)) => exe_name == b,
            _ => false,
        }
    }

    /// The app id for the log; a name never goes there.
    fn logged(self) -> Option<i64> {
        match self {
            Front::App(app) => Some(app.0),
            _ => None,
        }
    }
}

/// What the judge needs to know about a sample.
#[derive(Debug, Clone, Copy)]
pub struct Evidence<'a> {
    pub hb: &'a Heartbeat,
    /// The app in front.
    pub front: Front<'a>,
    /// The last input; coming back counts as one.
    pub input_ms: i64,
    /// Every passive signal there is; the app's rules say which count.
    pub signals: PassiveReason,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Verdict {
    pub state: State,
    /// The signals that count for this app.
    pub signal: PassiveReason,
    pub idle_ms: i64,
    /// The first tick over the threshold.
    pub crossing: bool,
    /// Pending time has just joined the [`IdleJudge::rewrite`].
    pub planned: bool,
}

#[derive(Debug)]
pub struct IdleJudge {
    state: StateMachine,
    pending: Pending,
    /// Time that was pending and is stored as `active`, as it should be.
    rewrite: Vec<Segment>,
    /// Rules of the app last in front.
    rules: Option<(Ruled, IdleRules)>,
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
    pub fn new(passive_cap_h: u32) -> Self {
        let mut judge = Self::default();
        judge.configure(passive_cap_h);
        judge
    }

    /// Idle time is `afk` once the last input is longer ago than
    /// `passive_cap_h`. Reads the rules again next time.
    pub fn configure(&mut self, passive_cap_h: u32) {
        self.passive_cap_ms = i64::from(passive_cap_h) * 3_600_000;
        self.rules = None;
    }

    /// The idle rules of the app in front; the global ones without one.
    fn rules(&mut self, store: &mut impl SegmentStore, front: Front<'_>) -> Result<IdleRules> {
        if let Some((ruled, rules)) = &self.rules
            && front.is(ruled)
        {
            return Ok(*rules);
        }
        let (ruled, rules) = match front {
            Front::Desktop => (Ruled::Desktop, store.idle_rules(None)?),
            Front::App(app) => (Ruled::App(app), store.idle_rules(Some(app))?),
            Front::Unstored { exe_name, exe_path } => (
                Ruled::Unstored(exe_name.to_owned()),
                store.idle_rules_of(exe_name, exe_path)?,
            ),
        };
        self.rules = Some((ruled, rules));
        Ok(rules)
    }

    /// Judges a sample by the rules of the app in front, which `store` has.
    /// Input confirms the pending time before it as `active`; crossing the
    /// threshold plans its rewrite.
    pub fn judge(&mut self, store: &mut impl SegmentStore, e: &Evidence<'_>) -> Result<Verdict> {
        let rules = self.rules(store, e.front)?;
        let verdict = self.decide(e, rules)?;
        self.log(e, &verdict);
        Ok(verdict)
    }

    fn decide(&mut self, e: &Evidence<'_>, rules: IdleRules) -> Result<Verdict> {
        let now_ms = e.hb.ts_ms;
        let idle_ms = now_ms.saturating_sub(e.input_ms);
        let eval = self.state.tick(now_ms, e.input_ms, rules.threshold_ms);
        if eval.input_advanced {
            self.pending.confirm(e.input_ms);
        }
        let signal = if idle_ms > self.passive_cap_ms {
            PassiveReason::NONE
        } else {
            rules.policy.filter(e.signals)
        };
        let crossing = eval.phase == Phase::Crossing;
        Ok(Verdict {
            state: match eval.phase {
                Phase::Active => State::Active,
                Phase::Crossing | Phase::Idle => idle_state(signal),
            },
            signal,
            idle_ms,
            crossing,
            planned: crossing && self.plan_rewrite()?,
        })
    }

    /// An `active` sample is pending until the next input.
    pub fn add_pending(&mut self, ts_ms: i64, key: SampleKey, signal: PassiveReason) {
        self.pending.push(ts_ms, key, signal);
    }

    /// A sample that is not recorded: pending time does not run over it.
    pub fn leave_out(&mut self) {
        self.pending.interrupt();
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

    /// The pending time joins the rewrite. False if there is none.
    fn plan_rewrite(&mut self) -> Result<bool> {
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
    fn log(&mut self, e: &Evidence<'_>, v: &Verdict) {
        let (hb, app) = (e.hb, e.front.logged());
        if v.crossing
            && v.state == State::Afk
            && let Some(synthetic_age_ms) = hb.recent_synthetic_age()
        {
            tracing::info!(
                app,
                idle_ms = v.idle_ms,
                synthetic_age_ms,
                "turned AFK with recent synthetic input"
            );
        }
        let idle = (v.state != State::Active).then_some(v.state);
        if idle != std::mem::replace(&mut self.logged, idle) && idle.is_some() {
            tracing::info!(
                app,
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
    use std::sync::Arc;

    use tracker_base::model::{AppKind, Layer, PassivePolicy};

    use super::*;
    use tracker_base::modules::ModuleSet;

    const KEY: SampleKey = SampleKey {
        layer: Layer::Main,
        state: State::Active,
        app_id: Some(AppId(1)),
        title_id: None,
        url_id: None,
        site_id: None,
        alias_id: None,
        kept_id: None,
        addr_hash: None,
        private: false,
        away_reason: None,
    };

    const RULES: IdleRules = IdleRules {
        threshold_ms: 10_000,
        policy: PassivePolicy::new(AppKind::App, None),
    };

    /// A sample at `now_s` with the last input at `input_s` and sound.
    fn decide(judge: &mut IdleJudge, now_s: i64, input_s: i64) -> Verdict {
        let hb = Heartbeat {
            ts_ms: now_s * 1000,
            mono_ms: 0,
            window: None,
            last_input_ms: 0,
            last_gamepad_ms: None,
            last_synthetic_ms: None,
            signals: PassiveReason::AUDIO,
            modules: ModuleSet::all(),
            audible_others: Arc::default(),
        };
        let evidence = Evidence {
            hb: &hb,
            front: Front::Desktop,
            input_ms: input_s * 1000,
            signals: PassiveReason::AUDIO,
        };
        judge.decide(&evidence, RULES).expect("verdict")
    }

    #[test]
    fn the_rewrite_stays_until_it_is_stored() {
        let mut judge = IdleJudge::default();
        for s in 0..10 {
            let v = decide(&mut judge, s, 0);
            assert_eq!((v.state, v.crossing), (State::Active, false));
            judge.add_pending(s * 1000, KEY, v.signal);
        }
        let v = decide(&mut judge, 10, 0);
        assert_eq!((v.state, v.planned), (State::Passive, true));
        assert!(judge.pending().is_empty());

        // Neither input, going away nor another crossing changes it.
        decide(&mut judge, 11, 11);
        judge.forget_pending();
        let v = decide(&mut judge, 21, 11);
        assert_eq!((v.crossing, v.planned), (true, false), "nothing new");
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
        judge.configure(1);
        assert_eq!(decide(&mut judge, 3600, 0).state, State::Passive);
        let v = decide(&mut judge, 3601, 0);
        assert_eq!((v.state, v.signal), (State::Afk, PassiveReason::NONE));
    }
}
