//! What the collector knows before the database does: the live snapshot
//! (task 3.5.1). The collector makes it; statistics, overlay and shell read
//! it, so it belongs to none of them.

use crate::model::SampleKey;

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

/// Why nothing is being recorded although tracking is on (task F.1.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// The database can't be written, for example on a full disk. What was
    /// recorded waits in memory.
    WriteFailed,
    /// The clock is behind the time already stored: nothing is recorded until
    /// it passes `until_ms`.
    ClockBehind { until_ms: i64 },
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
    /// What plays beside the window in front now, the watched one first; the
    /// layer of a key says which it is (DS.2.2).
    pub playing: Vec<SampleKey>,
    pub current: Option<CurrentFocus>,
    /// The current focus's session chain (task 3.12.1): its runs since the
    /// last Away, for the overlay's session rule.
    pub session: Option<SessionChain>,
    /// Start of the shown pending time ("last 40 s pending · no input").
    pub pending_since_ms: Option<i64>,
    /// Set while nothing is being recorded.
    pub trouble: Option<Trouble>,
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
