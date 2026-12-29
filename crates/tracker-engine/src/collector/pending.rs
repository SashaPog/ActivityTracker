//! The pending buffer (SPEC §4.3): samples recorded as `active` since the
//! last input, kept until input confirms them or the AFK threshold is crossed.
//!
//! A run-length list of `(start, end, key, signal)`. Input confirms the time
//! before it, which is dropped; the crossing tick resolves what is left into
//! `passive`/`afk` segments for the retroactive rewrite.

use tracker_base::model::{HEARTBEAT_MS, PassiveReason, SampleKey, Segment};
use tracker_store::Result;

use super::state::idle_state;
use crate::collector::merger::MERGE_GAP_MS;

/// Most runs kept (SPEC §4.3: `T_max` = 1800 s of 1 s samples). When full,
/// the oldest run is dropped and stays `active`.
pub const MAX_RUNS: usize = 1800;

/// Consecutive pending samples with one key and one signal set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PendingRun {
    pub start_ms: i64,
    pub end_ms: i64,
    /// The key as recorded (state `active`).
    pub key: SampleKey,
    /// Passive signals allowed by the app's policy during the run.
    pub signal: PassiveReason,
}

#[derive(Debug, Default)]
pub struct Pending {
    runs: Vec<PendingRun>,
    /// The next sample does not extend the last run.
    interrupted: bool,
}

impl Pending {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn runs(&self) -> &[PendingRun] {
        &self.runs
    }

    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    /// Adds a sample covering `[ts_ms, ts_ms + HEARTBEAT_MS)`, with the same
    /// merge rule as the segment merger (SPEC §3.2) so runs line up with the
    /// stored segments. Runs never overlap, even when a small backward clock
    /// correction puts `ts_ms` before the last run.
    pub fn push(&mut self, ts_ms: i64, key: SampleKey, signal: PassiveReason) {
        let sample_end = ts_ms.saturating_add(HEARTBEAT_MS);
        let interrupted = std::mem::take(&mut self.interrupted);
        let start_ms = match self.runs.last_mut() {
            Some(last)
                if !interrupted
                    && last.key == key
                    && last.signal == signal
                    && ts_ms - last.end_ms <= MERGE_GAP_MS =>
            {
                last.end_ms = last.end_ms.max(sample_end);
                return;
            }
            Some(last) => ts_ms.max(last.end_ms),
            None => ts_ms,
        };
        if self.runs.len() >= MAX_RUNS {
            self.runs.remove(0);
        }
        self.runs.push(PendingRun {
            start_ms,
            end_ms: sample_end.max(start_ms),
            key,
            signal,
        });
    }

    /// New input at `input_ms`: time before it is confirmed `active` and
    /// forgotten; a run containing `input_ms` keeps only its part after it.
    pub fn confirm(&mut self, input_ms: i64) {
        self.runs.retain_mut(|r| {
            r.start_ms = r.start_ms.max(input_ms);
            r.end_ms > r.start_ms
        });
    }

    /// Time that is not recorded follows: the runs end here.
    pub fn interrupt(&mut self) {
        self.interrupted = true;
    }

    /// Forgets all runs; they stay stored as `active` (going away while
    /// under the threshold, SPEC §4.3).
    pub fn clear(&mut self) {
        self.runs.clear();
    }

    /// The crossing tick: empties the buffer and returns its time
    /// reclassified as `passive` (signal present) or `afk`, one segment per
    /// run. Ordered by start, non-overlapping.
    pub fn resolve(&mut self) -> Result<Vec<Segment>> {
        self.runs
            .drain(..)
            .map(|run| {
                let key = SampleKey {
                    state: idle_state(run.signal),
                    ..run.key
                };
                let mut seg = Segment::new(run.start_ms, run.end_ms, key)?;
                seg.passive_reason = run.signal;
                Ok(seg)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{AppId, Layer, State, TitleId};

    use super::*;

    fn key(app: i64) -> SampleKey {
        SampleKey {
            layer: Layer::Main,
            state: State::Active,
            app_id: Some(AppId(app)),
            title_id: Some(TitleId(1)),
            url_id: None,
            site_id: None,
            alias_id: None,
            kept_id: None,
            addr_hash: None,
            private: false,
            away_reason: None,
        }
    }

    fn spans(p: &Pending) -> Vec<(i64, i64)> {
        p.runs().iter().map(|r| (r.start_ms, r.end_ms)).collect()
    }

    #[test]
    fn push_merges_equal_samples_and_splits_on_change() {
        let mut p = Pending::new();
        for ts in [0, 1000, 2000] {
            p.push(ts, key(1), PassiveReason::NONE);
        }
        p.push(3000, key(2), PassiveReason::NONE);
        p.push(4000, key(2), PassiveReason::AUDIO);
        assert_eq!(spans(&p), [(0, 3000), (3000, 4000), (4000, 5000)]);
    }

    #[test]
    fn push_splits_on_a_gap_like_the_merger() {
        let mut p = Pending::new();
        p.push(0, key(1), PassiveReason::NONE);
        p.push(4000, key(1), PassiveReason::NONE); // gap 3 s: merges
        p.push(9001, key(1), PassiveReason::NONE); // gap 4001 ms: splits
        assert_eq!(spans(&p), [(0, 5000), (9001, 10_001)]);
    }

    #[test]
    fn push_before_the_last_run_never_overlaps() {
        let mut p = Pending::new();
        p.push(0, key(1), PassiveReason::NONE);
        p.push(-1001, key(1), PassiveReason::NONE); // clock stepped back
        p.push(-1, key(2), PassiveReason::NONE);
        assert_eq!(spans(&p), [(0, 1000), (1000, 1000)]);
    }

    #[test]
    fn confirm_drops_time_before_the_input() {
        let mut p = Pending::new();
        p.push(0, key(1), PassiveReason::NONE);
        p.push(1000, key(2), PassiveReason::NONE);
        p.push(2000, key(2), PassiveReason::NONE);
        p.confirm(1500);
        assert_eq!(spans(&p), [(1500, 3000)]);
        p.confirm(3000);
        assert!(p.is_empty());
    }

    #[test]
    fn resolve_reclassifies_each_run_and_empties() {
        let mut p = Pending::new();
        p.push(0, key(1), PassiveReason::NONE);
        p.push(1000, key(1), PassiveReason::AUDIO);
        p.push(2000, key(2), PassiveReason::NONE);
        let segs = p.resolve().expect("resolve");
        assert!(p.is_empty());
        let got: Vec<_> = segs
            .iter()
            .map(|s| {
                (
                    s.start_ms,
                    s.end_ms,
                    s.key.state,
                    s.key.app_id,
                    s.passive_reason,
                )
            })
            .collect();
        assert_eq!(
            got,
            [
                (0, 1000, State::Afk, Some(AppId(1)), PassiveReason::NONE),
                (
                    1000,
                    2000,
                    State::Passive,
                    Some(AppId(1)),
                    PassiveReason::AUDIO
                ),
                (2000, 3000, State::Afk, Some(AppId(2)), PassiveReason::NONE),
            ]
        );
        assert!(segs.iter().all(|s| s.id.is_none()));
    }

    #[test]
    fn buffer_is_capped() {
        let mut p = Pending::new();
        for i in 0..(MAX_RUNS as i64 + 5) {
            p.push(i * 1000, key(i % 2), PassiveReason::NONE);
        }
        assert_eq!(p.runs().len(), MAX_RUNS);
        assert_eq!(p.runs()[0].start_ms, 5000, "oldest runs dropped");
    }
}
