//! Live snapshot (task 3.5.1): the `main` time the database does not hold
//! in final form yet, for the UI's once-a-second update.
//!
//! The UI shows `stats(until settled_ms) + live time from settled_ms on`.
//! Everything before `settled_ms` is written and will not change, so the two
//! never overlap and a flush (which only adds time at or after it) cannot
//! count anything twice; the UI re-queries when `settled_ms` moves.
//!
//! Pending time (samples since the last input, SPEC §4.3) is stored as
//! `active` but may still be rewritten as AFK. Once it has lasted
//! [`PENDING_SHOW_MS`], it is reported as pending and `settled_ms` moves back
//! to its start, so the rewrite on the crossing tick only changes live time.
//! Shorter pending time (the second or two since the last keypress during
//! normal use) counts as the active time it almost always is.

use std::collections::HashMap;

use super::{Collector, SegmentStore};
use crate::model::{AliasId, AppId, HEARTBEAT_MS, SampleKey, State};

/// Pending time shorter than this is not shown as pending.
pub const PENDING_SHOW_MS: i64 = 10_000;

/// A stretch of live `main` time with one key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LivePiece {
    pub start_ms: i64,
    pub end_ms: i64,
    pub key: SampleKey,
    /// Tentative: may still turn into AFK (or passive).
    pub pending: bool,
}

/// What is in front now and since when (the same app, alias, private time,
/// desktop or away, whatever its state).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CurrentFocus {
    pub key: SampleKey,
    pub since_ms: i64,
}

/// The collector's live state at one moment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveSnapshot {
    /// `main` time before this is in the database in final form.
    pub settled_ms: i64,
    /// End of the recorded time (the open segment's end).
    pub now_ms: i64,
    /// The time in `[settled_ms, now_ms)`, in order, not overlapping.
    pub pieces: Vec<LivePiece>,
    /// The background layers' time in `[settled_ms, now_ms)` as `(start,
    /// end)` (task 5.6.1).
    pub bg_watch: Vec<(i64, i64)>,
    pub bg_audio: Vec<(i64, i64)>,
    pub current: Option<CurrentFocus>,
    /// The current focus's session chain (task 3.12.1): its runs since the
    /// last Away, for the overlay's session rule.
    pub session: Option<SessionChain>,
    /// Start of the shown pending time ("last 40 s pending · no input").
    pub pending_since_ms: Option<i64>,
}

/// The longest break a session can be kept over (Settings → Overlay
/// "Keep for N min", N ≤ 30; task 3.12.1).
pub const MAX_SESSION_KEEP_MS: i64 = 30 * 60_000;

/// A break in a session chain: `gap_ms` with other apps (or desktop, or no
/// samples) in front, then a run of the same app from `start_ms`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionBreak {
    pub gap_ms: i64,
    pub start_ms: i64,
}

/// The runs of one app (identity) since the last Away, linked by breaks of
/// at most [`MAX_SESSION_KEEP_MS`]. Only the breaks that can end a session
/// for some N are kept: each is longer than every later one, so the list
/// stays short.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionChain {
    /// Start of the chain's first run.
    pub start_ms: i64,
    /// Oldest first, strictly decreasing `gap_ms`.
    pub breaks: Vec<SessionBreak>,
}

impl SessionChain {
    /// Where the session starts with `keep_ms` (`None`: "Restart on switch",
    /// the current run's start `run_start_ms`). Breaks up to `keep_ms`
    /// continue the session; a longer one starts it after the break.
    pub fn session_start(&self, keep_ms: Option<i64>, run_start_ms: i64) -> i64 {
        let Some(keep) = keep_ms else {
            return run_start_ms;
        };
        self.breaks
            .iter()
            .rev()
            .find(|b| b.gap_ms > keep)
            .map_or(self.start_ms, |b| b.start_ms)
    }
}

#[derive(Debug, Clone)]
struct Tracked {
    run_start_ms: i64,
    last_end_ms: i64,
    chain: SessionChain,
}

/// The session chain per identity, updated with each sample.
#[derive(Debug, Default)]
pub(super) struct Sessions {
    chains: HashMap<Identity, Tracked>,
}

impl Sessions {
    /// Notes the current focus run. Away ends every session.
    pub(super) fn observe(&mut self, f: &Focus) {
        if f.identity == Identity::Away {
            self.chains.clear();
            return;
        }
        match self.chains.get_mut(&f.identity) {
            Some(t) if t.run_start_ms == f.since_ms => {
                t.last_end_ms = t.last_end_ms.max(f.end_ms);
            }
            Some(t) => {
                let gap = f.since_ms - t.last_end_ms;
                if !(0..=MAX_SESSION_KEEP_MS).contains(&gap) {
                    t.chain = SessionChain {
                        start_ms: f.since_ms,
                        breaks: Vec::new(),
                    };
                } else {
                    while t.chain.breaks.last().is_some_and(|b| b.gap_ms <= gap) {
                        t.chain.breaks.pop();
                    }
                    t.chain.breaks.push(SessionBreak {
                        gap_ms: gap,
                        start_ms: f.since_ms,
                    });
                }
                t.run_start_ms = f.since_ms;
                t.last_end_ms = f.end_ms;
            }
            None => {
                self.chains.insert(
                    f.identity,
                    Tracked {
                        run_start_ms: f.since_ms,
                        last_end_ms: f.end_ms,
                        chain: SessionChain {
                            start_ms: f.since_ms,
                            breaks: Vec::new(),
                        },
                    },
                );
            }
        }
        // Chains that can no longer continue.
        if self.chains.len() > 1 {
            let now = f.end_ms;
            self.chains
                .retain(|_, t| now - t.last_end_ms <= MAX_SESSION_KEEP_MS);
        }
    }

    /// The chain of `f`'s identity.
    pub(super) fn chain(&self, f: &Focus) -> Option<SessionChain> {
        self.chains.get(&f.identity).map(|t| t.chain.clone())
    }
}

/// Who is in front, ignoring the state and the title.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Identity {
    Away,
    Focus {
        app: Option<AppId>,
        alias: Option<AliasId>,
        private: bool,
    },
}

impl Identity {
    fn of(key: &SampleKey) -> Self {
        if key.state == State::Away {
            Identity::Away
        } else {
            Identity::Focus {
                app: key.app_id,
                alias: key.alias_id,
                private: key.private,
            }
        }
    }
}

/// The current focus run, tracked as samples are merged.
#[derive(Debug, Clone, Copy)]
pub(super) struct Focus {
    identity: Identity,
    key: SampleKey,
    since_ms: i64,
    end_ms: i64,
}

impl Focus {
    pub(super) fn start(key: &SampleKey, ts_ms: i64) -> Self {
        Self {
            identity: Identity::of(key),
            key: *key,
            since_ms: ts_ms,
            end_ms: ts_ms,
        }
    }

    /// A sample at `ts_ms`: extends the run if it is the same identity and
    /// follows on (merge rule), else starts a new one.
    pub(super) fn track(focus: &mut Option<Focus>, key: &SampleKey, ts_ms: i64) {
        let end_ms = ts_ms.saturating_add(HEARTBEAT_MS);
        match focus {
            Some(f)
                if f.identity == Identity::of(key) && ts_ms - f.end_ms <= super::MERGE_GAP_MS =>
            {
                f.key = *key;
                f.end_ms = f.end_ms.max(end_ms);
            }
            _ => {
                let mut f = Focus::start(key, ts_ms);
                f.end_ms = end_ms;
                *focus = Some(f);
            }
        }
    }
}

impl<S: SegmentStore> Collector<S> {
    /// The live time not yet settled in the database. Cheap: a few pieces.
    pub fn live_snapshot(&self) -> LiveSnapshot {
        let open = self.merger.open();
        let in_memory = self.unwritten.iter().chain(open);
        let first_start = in_memory.clone().map(|s| s.start_ms).min();
        let now_ms = open
            .map(|o| o.end_ms)
            .into_iter()
            .chain(self.unwritten.iter().map(|s| s.end_ms))
            .max()
            .unwrap_or(self.stored_until_ms.max(self.floor_ms));
        let pending_start = self.pending.runs().first().map(|r| r.start_ms);
        let pending_since_ms = pending_start.filter(|&p| now_ms - p >= PENDING_SHOW_MS);
        // Before the first write, nothing is stored: all in-memory time is live.
        let stored = if self.stored_until_ms == i64::MIN {
            first_start.unwrap_or(now_ms)
        } else {
            self.stored_until_ms
        };
        let settled_ms = pending_since_ms.map_or(stored, |p| p.min(stored));

        let mut pieces = Vec::new();
        // Shown pending time that is already written: from the pending runs.
        if pending_since_ms.is_some() {
            for r in self.pending.runs() {
                push_clipped(
                    &mut pieces,
                    r.start_ms,
                    r.end_ms.min(stored),
                    settled_ms,
                    r.key,
                    true,
                );
            }
        }
        // Time not written yet (or written with a shorter end).
        for seg in in_memory {
            let start = seg.start_ms.max(stored);
            match pending_since_ms {
                Some(p) if seg.key.state != State::Away => {
                    push_clipped(
                        &mut pieces,
                        start,
                        seg.end_ms.min(p),
                        settled_ms,
                        seg.key,
                        false,
                    );
                    push_clipped(
                        &mut pieces,
                        start.max(p),
                        seg.end_ms,
                        settled_ms,
                        seg.key,
                        true,
                    );
                }
                _ => push_clipped(&mut pieces, start, seg.end_ms, settled_ms, seg.key, false),
            }
        }
        pieces.sort_by_key(|p| p.start_ms);

        let focus = open.and(self.focus);
        let current = focus.map(|f| CurrentFocus {
            key: f.key,
            since_ms: f.since_ms,
        });
        let session = focus.and_then(|f| self.sessions.chain(&f));
        // Background time is never rewritten, so it has no pending part, but
        // it is cut at the same point as the stored time it is added to.
        let recent = |layer: &super::background::BgLayer| -> Vec<(i64, i64)> {
            let spans = layer.recent().iter();
            spans
                .map(|&(start, end)| (start.max(settled_ms), end))
                .filter(|(start, end)| end > start)
                .collect()
        };
        LiveSnapshot {
            settled_ms,
            now_ms,
            pieces,
            bg_watch: recent(&self.bg_watch),
            bg_audio: recent(&self.bg_audio),
            current,
            session,
            pending_since_ms,
        }
    }
}

/// Adds `[start, end)` from `floor` on, if not empty.
fn push_clipped(
    pieces: &mut Vec<LivePiece>,
    start: i64,
    end: i64,
    floor: i64,
    key: SampleKey,
    pending: bool,
) {
    let start = start.max(floor);
    if end > start {
        pieces.push(LivePiece {
            start_ms: start,
            end_ms: end,
            key,
            pending,
        });
    }
}

#[cfg(test)]
mod session_tests {
    use super::*;
    use crate::model::{AwayReason, Layer};

    const SEC: i64 = 1000;
    const MIN: i64 = 60 * SEC;

    /// Who a test sample is: an app id, desktop or away.
    #[derive(Clone, Copy)]
    enum Who {
        App(i64),
        AppAfk(i64),
        Desktop,
        Away,
    }

    fn key(w: Who) -> SampleKey {
        let (app, state) = match w {
            Who::App(a) => (Some(AppId(a)), State::Active),
            Who::AppAfk(a) => (Some(AppId(a)), State::Afk),
            Who::Desktop => (None, State::Active),
            Who::Away => return SampleKey::away(AwayReason::Lock),
        };
        SampleKey {
            layer: Layer::Main,
            state,
            app_id: app,
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            private: false,
            away_reason: None,
        }
    }

    /// Feeds 1 s samples for each `(who, minutes)` in turn; returns the
    /// session start of what is in front at the end for `keep_ms`.
    fn session_start(timeline: &[(Who, i64)], keep_ms: Option<i64>) -> i64 {
        let mut focus = None;
        let mut sessions = Sessions::default();
        let mut t = 0;
        for &(who, minutes) in timeline {
            let end = t + minutes * MIN;
            while t < end {
                Focus::track(&mut focus, &key(who), t);
                if let Some(f) = &focus {
                    sessions.observe(f);
                }
                t += SEC;
            }
        }
        let f = focus.expect("focus");
        sessions
            .chain(&f)
            .map_or(f.since_ms, |c| c.session_start(keep_ms, f.since_ms))
    }

    const KEEP5: Option<i64> = Some(5 * MIN);

    #[test]
    fn restart_on_switch_restarts_on_any_other_app() {
        let t = [(Who::App(1), 10), (Who::App(2), 1), (Who::App(1), 3)];
        assert_eq!(session_start(&t, None), 11 * MIN);
    }

    #[test]
    fn keep_continues_a_b_a_within_n() {
        let t = [(Who::App(1), 10), (Who::App(2), 3), (Who::App(1), 3)];
        assert_eq!(session_start(&t, KEEP5), 0);
        // Several short switches in a row still continue.
        let t = [
            (Who::App(1), 10),
            (Who::App(2), 4),
            (Who::App(1), 2),
            (Who::App(3), 2),
            (Who::App(1), 1),
        ];
        assert_eq!(session_start(&t, KEEP5), 0);
    }

    #[test]
    fn keep_boundary_is_inclusive() {
        // The gap runs from the last sample's end (1 s after it) to the
        // next sample: B for exactly N minutes is a gap of N.
        let t = [(Who::App(1), 10), (Who::App(2), 5), (Who::App(1), 1)];
        assert_eq!(session_start(&t, KEEP5), 0);
        let t = [
            (Who::App(1), 10),
            (Who::App(2), 5),
            (Who::Desktop, 0),
            (Who::App(1), 1),
        ];
        assert_eq!(session_start(&t, KEEP5), 0);
        // One second longer restarts.
        let mut focus = None;
        let mut sessions = Sessions::default();
        let mut t = 0;
        let mut feed = |who: Who, ms: i64, t: &mut i64| {
            let end = *t + ms;
            while *t < end {
                Focus::track(&mut focus, &key(who), *t);
                if let Some(f) = &focus {
                    sessions.observe(f);
                }
                *t += SEC;
            }
        };
        feed(Who::App(1), 10 * MIN, &mut t);
        feed(Who::App(2), 5 * MIN + SEC, &mut t);
        feed(Who::App(1), MIN, &mut t);
        let f = focus.expect("focus");
        let start = sessions
            .chain(&f)
            .expect("chain")
            .session_start(KEEP5, f.since_ms);
        assert_eq!(start, 15 * MIN + SEC);
    }

    #[test]
    fn keep_restarts_after_a_longer_break_and_n_is_per_call() {
        let t = [(Who::App(1), 10), (Who::App(2), 8), (Who::App(1), 2)];
        assert_eq!(session_start(&t, KEEP5), 18 * MIN);
        assert_eq!(session_start(&t, Some(10 * MIN)), 0);
    }

    #[test]
    fn desktop_counts_as_another_app() {
        let t = [(Who::App(1), 10), (Who::Desktop, 8), (Who::App(1), 2)];
        assert_eq!(session_start(&t, KEEP5), 18 * MIN);
        let t = [(Who::App(1), 10), (Who::Desktop, 2), (Who::App(1), 2)];
        assert_eq!(session_start(&t, KEEP5), 0);
    }

    #[test]
    fn away_always_restarts_and_afk_never_does() {
        let t = [(Who::App(1), 10), (Who::Away, 1), (Who::App(1), 2)];
        assert_eq!(session_start(&t, KEEP5), 11 * MIN);
        let t = [(Who::App(1), 10), (Who::AppAfk(1), 20), (Who::App(1), 2)];
        assert_eq!(session_start(&t, KEEP5), 0);
        assert_eq!(session_start(&t, None), 0);
    }

    #[test]
    fn longer_old_breaks_still_end_the_session() {
        // A 8-min break, then a 2-min one: N = 5 starts after the 8-min one.
        let t = [
            (Who::App(1), 10),
            (Who::App(2), 8),
            (Who::App(1), 3),
            (Who::App(2), 2),
            (Who::App(1), 1),
        ];
        assert_eq!(session_start(&t, KEEP5), 18 * MIN);
        assert_eq!(session_start(&t, Some(MIN)), 23 * MIN);
        assert_eq!(session_start(&t, Some(30 * MIN)), 0);
    }
}
