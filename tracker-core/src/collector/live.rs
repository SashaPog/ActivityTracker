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
    pub current: Option<CurrentFocus>,
    /// Start of the shown pending time ("last 40 s pending · no input").
    pub pending_since_ms: Option<i64>,
}

/// Who is in front, ignoring the state and the title.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

        let current = open.and(self.focus).map(|f| CurrentFocus {
            key: f.key,
            since_ms: f.since_ms,
        });
        LiveSnapshot {
            settled_ms,
            now_ms,
            pieces,
            current,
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
