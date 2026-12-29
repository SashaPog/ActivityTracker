//! Live view (task 3.5.1): what is in front, and the `main` time the database
//! does not hold in final form yet, for the UI's once-a-second update.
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

use tracker_base::live::{
    CurrentFocus, LivePiece, LiveSnapshot, MAX_SESSION_KEEP_MS, SessionBreak, SessionChain, Trouble,
};
use tracker_base::model::{AliasId, AppId, HEARTBEAT_MS, Layer, SampleKey, Segment, State};

use super::journal::settled_at;
use super::merger::MERGE_GAP_MS;
use super::pending::PendingRun;
use super::side_tracks::{SideTrack, SideTracks};

/// Pending time shorter than this is not shown as pending.
pub const PENDING_SHOW_MS: i64 = 10_000;

#[derive(Debug, Clone)]
struct Tracked {
    run_start_ms: i64,
    last_end_ms: i64,
    chain: SessionChain,
}

/// The session chain per identity, updated with each sample.
#[derive(Debug, Default)]
struct Sessions {
    chains: HashMap<Identity, Tracked>,
}

impl Sessions {
    /// Notes the current focus run. Away ends every session.
    fn observe(&mut self, f: &Focus) {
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
                if (0..=MAX_SESSION_KEEP_MS).contains(&gap) {
                    t.chain.breaks.retain(|b| b.gap_ms > gap);
                    t.chain.breaks.push(SessionBreak {
                        gap_ms: gap,
                        start_ms: f.since_ms,
                    });
                } else {
                    t.chain = new_chain(f);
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
                        chain: new_chain(f),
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
    fn chain(&self, f: &Focus) -> Option<SessionChain> {
        self.chains.get(&f.identity).map(|t| t.chain.clone())
    }
}

fn new_chain(f: &Focus) -> SessionChain {
    SessionChain {
        start_ms: f.since_ms,
        breaks: Vec::new(),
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
struct Focus {
    identity: Identity,
    key: SampleKey,
    since_ms: i64,
    end_ms: i64,
}

impl Focus {
    fn start(key: &SampleKey, ts_ms: i64) -> Self {
        Self {
            identity: Identity::of(key),
            key: *key,
            since_ms: ts_ms,
            end_ms: ts_ms,
        }
    }

    /// A sample at `ts_ms`: extends the run if it is the same identity and
    /// follows on (merge rule), else starts a new one.
    fn track(focus: &mut Option<Focus>, key: &SampleKey, ts_ms: i64) {
        let end_ms = ts_ms.saturating_add(HEARTBEAT_MS);
        match focus {
            Some(f) if f.identity == Identity::of(key) && ts_ms - f.end_ms <= MERGE_GAP_MS => {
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

/// What the tracks and the journal hold at one moment.
#[derive(Debug)]
pub struct Held<'a> {
    /// Closed segments that are not written yet, of every layer.
    pub queued: &'a [Segment],
    pub open: Option<&'a Segment>,
    pub pending: &'a [PendingRun],
    pub side: &'a SideTracks,
    /// The end of the stored time; `None` before the first write.
    pub stored_until_ms: Option<i64>,
    /// No time is recorded before this.
    pub floor_ms: i64,
    /// When this run began to track.
    pub started_ms: i64,
    /// Why nothing is being recorded, if so.
    pub trouble: Option<Trouble>,
}

impl Held<'_> {
    /// `main` time not written yet (or written with a shorter end).
    fn in_memory(&self) -> impl Iterator<Item = &Segment> {
        let queued = self.queued.iter();
        queued
            .filter(|s| s.key.layer == Layer::Main)
            .chain(self.open)
    }

    fn bounds(&self) -> Bounds {
        let last_end = self.in_memory().map(|s| s.end_ms).max();
        let now_ms = last_end.unwrap_or_else(|| {
            // Paused since the start: nothing is in memory or written yet.
            let stored = self.stored_until_ms.unwrap_or(self.started_ms);
            stored.max(self.floor_ms)
        });
        let pending_ms = self.pending.first().map(|r| r.start_ms);
        // Before the first write, nothing is stored: all time in memory is live.
        let first_start = self.in_memory().map(|s| s.start_ms).min();
        let stored_ms = self.stored_until_ms.or(first_start).unwrap_or(now_ms);
        let pending_ms = pending_ms.filter(|&p| now_ms - p >= PENDING_SHOW_MS);
        Bounds {
            now_ms,
            stored_ms,
            pending_ms,
            settled_ms: settled_at(stored_ms, pending_ms),
        }
    }
}

/// The points in time that divide a snapshot.
#[derive(Debug, Clone, Copy)]
struct Bounds {
    now_ms: i64,
    stored_ms: i64,
    /// Since when time is shown as pending.
    pending_ms: Option<i64>,
    settled_ms: i64,
}

/// The unsettled `main` time, in order.
fn pieces(held: &Held<'_>, at: Bounds) -> Vec<LivePiece> {
    let mut pieces = Vec::new();
    let mut add = |start_ms: i64, end_ms: i64, key: SampleKey, pending: bool| {
        let start_ms = start_ms.max(at.settled_ms);
        if end_ms > start_ms {
            pieces.push(LivePiece {
                start_ms,
                end_ms,
                key,
                pending,
            });
        }
    };
    // Shown pending time that is already written: from the pending runs.
    if at.pending_ms.is_some() {
        for r in held.pending {
            add(r.start_ms, r.end_ms.min(at.stored_ms), r.key, true);
        }
    }
    for seg in held.in_memory() {
        let start = seg.start_ms.max(at.stored_ms);
        match at.pending_ms {
            Some(p) if seg.key.state != State::Away => {
                add(start, seg.end_ms.min(p), seg.key, false);
                add(start.max(p), seg.end_ms, seg.key, true);
            }
            _ => add(start, seg.end_ms, seg.key, false),
        }
    }
    pieces.sort_by_key(|p| p.start_ms);
    pieces
}

/// The time of a background layer from `settled_ms` on. It is never
/// rewritten, so it has no pending part, but it is cut at the same point as
/// the stored time it is added to.
fn recent(track: &SideTrack, settled_ms: i64) -> Vec<(i64, i64)> {
    let spans = track.recent().iter();
    spans
        .map(|&(start, end)| (start.max(settled_ms), end))
        .filter(|(start, end)| end > start)
        .collect()
}

/// What is in front since when, and the sessions of the apps: what only the
/// UI needs to know about the samples.
#[derive(Debug, Default)]
pub struct LiveView {
    /// The current focus (app, alias, private, desktop or away); `None` while
    /// paused.
    focus: Option<Focus>,
    sessions: Sessions,
}

impl LiveView {
    /// A `main` sample at `ts_ms`.
    pub fn on_sample(&mut self, key: &SampleKey, ts_ms: i64) {
        Focus::track(&mut self.focus, key, ts_ms);
        if let Some(f) = &self.focus {
            self.sessions.observe(f);
        }
    }

    /// The user left: `open` is the `away` segment that begins.
    pub fn on_away(&mut self, open: &Segment) {
        let focus = Focus::start(&open.key, open.start_ms);
        self.sessions.observe(&focus);
        self.focus = Some(focus);
    }

    pub fn on_pause(&mut self) {
        self.focus = None;
    }

    /// The live time not yet settled in the database. Cheap: a few pieces.
    pub fn snapshot(&self, held: &Held<'_>) -> LiveSnapshot {
        let at = held.bounds();
        let focus = held.open.and(self.focus);
        LiveSnapshot {
            trouble: held.trouble,
            settled_ms: at.settled_ms,
            now_ms: at.now_ms,
            pieces: pieces(held, at),
            bg_watch: recent(held.side.watch(), at.settled_ms),
            bg_audio: recent(held.side.audio(), at.settled_ms),
            playing: held.side.playing(at.now_ms),
            current: focus.map(|f| CurrentFocus {
                key: f.key,
                since_ms: f.since_ms,
            }),
            session: focus.and_then(|f| self.sessions.chain(&f)),
            pending_since_ms: at.pending_ms,
        }
    }
}

#[cfg(test)]
mod session_tests {
    use tracker_base::model::{AwayReason, Layer};

    use super::*;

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
            kept_id: None,
            addr_hash: None,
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
