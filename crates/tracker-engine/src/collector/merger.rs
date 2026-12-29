//! Heartbeat → segment merging (SPEC §3.2).
//!
//! Pure: no clock, no storage. The [`Merger`] holds the one open segment of a
//! layer and decides, per sample, whether it extends that segment or closes it
//! and starts a new one.

use tracker_base::model::{HEARTBEAT_MS, PassiveReason, SampleKey, Segment, SegmentId};
use tracker_store::Result;

/// The largest gap (`sample.ts - open.end_ms`) that still merges (SPEC §3.2).
pub const MERGE_GAP_MS: i64 = 3000;

/// What [`Merger::push`] did with a sample.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Merge {
    /// The open segment now ends later (or is unchanged).
    Extended,
    /// A new segment was opened; `closed` is the previous open segment, if any.
    Started { closed: Option<Box<Segment>> },
}

/// Merges consecutive samples with equal keys into segments.
#[derive(Debug, Default)]
pub struct Merger {
    open: Option<Segment>,
}

impl Merger {
    pub fn new() -> Self {
        Self::default()
    }

    /// The segment currently being extended.
    pub fn open(&self) -> Option<&Segment> {
        self.open.as_ref()
    }

    /// Adds passive reasons to the open segment. They are not part of its
    /// key: video and audio come and go without splitting the time.
    pub fn add_reason(&mut self, reason: PassiveReason) {
        if let Some(open) = &mut self.open {
            open.passive_reason |= reason;
        }
    }

    /// Records the row id the writer gave the open segment.
    pub fn set_open_id(&mut self, id: SegmentId) {
        if let Some(open) = &mut self.open {
            open.id = Some(id);
        }
    }

    /// Adds a sample covering `[ts_ms, ts_ms + HEARTBEAT_MS)`.
    ///
    /// It extends the open segment when the key is equal and the gap is at
    /// most [`MERGE_GAP_MS`]; otherwise the open segment is closed at its
    /// current end and a new one starts.
    ///
    /// Sampler jitter or a small backward clock correction (under the
    /// SPEC §2.3 jump threshold) can put `ts_ms` before the open segment's
    /// end, even before its start. An equal key then only extends it; a new
    /// segment starts at the open segment's end, so `main` segments never
    /// overlap and never have `end < start`. Larger clock jumps are handled
    /// before this by the collector.
    pub fn push(&mut self, ts_ms: i64, key: SampleKey) -> Result<Merge> {
        let sample_end = ts_ms.saturating_add(HEARTBEAT_MS);
        if let Some(open) = &mut self.open
            && open.key == key
            && ts_ms - open.end_ms <= MERGE_GAP_MS
        {
            open.end_ms = open.end_ms.max(sample_end);
            return Ok(Merge::Extended);
        }

        let closed = self.open.take();
        let start_ms = closed.as_ref().map_or(ts_ms, |prev| ts_ms.max(prev.end_ms));
        self.open = Some(Segment::new(start_ms, sample_end.max(start_ms), key)?);
        Ok(Merge::Started {
            closed: closed.map(Box::new),
        })
    }

    /// Closes and returns the open segment (shutdown, pause).
    pub fn close(&mut self) -> Option<Segment> {
        self.open.take()
    }

    /// Makes `seg` the open segment, so following samples can extend it
    /// (after a retroactive rewrite). Returns the segment it replaces.
    pub fn reopen(&mut self, seg: Segment) -> Option<Segment> {
        self.open.replace(seg)
    }
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{AppId, Layer, State, TitleId};

    use super::*;

    const T0: i64 = 1_765_000_000_000;

    fn key(app: i64, title: i64) -> SampleKey {
        SampleKey {
            layer: Layer::Main,
            state: State::Active,
            app_id: Some(AppId(app)),
            title_id: Some(TitleId(title)),
            url_id: None,
            site_id: None,
            alias_id: None,
            kept_id: None,
            addr_hash: None,
            private: false,
            away_reason: None,
        }
    }

    /// Feeds `(ts, key)` samples and returns all segments, closed and open.
    fn run(samples: impl IntoIterator<Item = (i64, SampleKey)>) -> Vec<Segment> {
        let mut m = Merger::new();
        let mut out = Vec::new();
        for (ts, k) in samples {
            if let Merge::Started { closed: Some(s) } = m.push(ts, k).expect("push") {
                out.push(*s);
            }
        }
        out.extend(m.close());
        out
    }

    fn spans(segs: &[Segment]) -> Vec<(i64, i64)> {
        segs.iter()
            .map(|s| (s.start_ms - T0, s.end_ms - T0))
            .collect()
    }

    #[test]
    fn first_sample_opens_a_one_second_segment() {
        let mut m = Merger::new();
        assert_eq!(
            m.push(T0, key(1, 1)).expect("push"),
            Merge::Started { closed: None }
        );
        let open = m.open().expect("open");
        assert_eq!((open.start_ms, open.end_ms), (T0, T0 + 1000));
    }

    #[test]
    fn equal_keys_extend() {
        let segs = run((0..5).map(|i| (T0 + i * 1000, key(1, 1))));
        assert_eq!(spans(&segs), [(0, 5000)]);
    }

    #[test]
    fn key_change_closes_and_starts_contiguous() {
        let segs = run([
            (T0, key(1, 1)),
            (T0 + 1000, key(1, 2)),
            (T0 + 2000, key(2, 2)),
        ]);
        assert_eq!(spans(&segs), [(0, 1000), (1000, 2000), (2000, 3000)]);
    }

    #[test]
    fn gap_at_the_limit_merges_and_beyond_splits() {
        // open ends at +1000; a sample at +4000 is a 3000 ms gap.
        let segs = run([(T0, key(1, 1)), (T0 + 4000, key(1, 1))]);
        assert_eq!(spans(&segs), [(0, 5000)]);
        let segs = run([(T0, key(1, 1)), (T0 + 4001, key(1, 1))]);
        assert_eq!(spans(&segs), [(0, 1000), (4001, 5001)]);
    }

    #[test]
    fn jitter_does_not_shrink_or_overlap() {
        // The next tick arrives 5 ms early: extends without shrinking...
        let segs = run([(T0, key(1, 1)), (T0 + 995, key(1, 1))]);
        assert_eq!(spans(&segs), [(0, 1995)]);
        // ...and a key change on an early tick starts at the previous end.
        let segs = run([(T0, key(1, 1)), (T0 + 995, key(1, 2))]);
        assert_eq!(spans(&segs), [(0, 1000), (1000, 1995)]);
    }

    #[test]
    fn set_open_id_tags_the_open_segment() {
        let mut m = Merger::new();
        m.set_open_id(SegmentId(9)); // no open segment: ignored
        m.push(T0, key(1, 1)).expect("push");
        m.set_open_id(SegmentId(7));
        assert_eq!(m.open().and_then(|s| s.id), Some(SegmentId(7)));
        match m.push(T0 + 1000, key(2, 1)).expect("push") {
            Merge::Started { closed: Some(s) } => assert_eq!(s.id, Some(SegmentId(7))),
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(m.open().and_then(|s| s.id), None);
    }

    #[test]
    fn reopened_segment_is_extended() {
        let mut m = Merger::new();
        let mut seg = Segment::new(T0, T0 + 5000, key(1, 1)).expect("seg");
        seg.id = Some(SegmentId(3));
        assert_eq!(m.reopen(seg), None);
        assert_eq!(m.push(T0 + 5000, key(1, 1)).expect("push"), Merge::Extended);
        let open = m.open().expect("open");
        assert_eq!((open.end_ms, open.id), (T0 + 6000, Some(SegmentId(3))));
    }

    #[test]
    fn never_produces_negative_durations() {
        // Wall clock steps back inside the open segment.
        let segs = run([
            (T0, key(1, 1)),
            (T0 + 1000, key(1, 1)),
            (T0 + 500, key(1, 2)),
        ]);
        assert!(segs.iter().all(|s| s.end_ms >= s.start_ms));
    }

    #[test]
    fn sample_before_the_open_start_never_overlaps() {
        // A 2 s backward correction puts the next sample before the open
        // segment's start: an equal key extends nothing, a new key starts at
        // the previous end.
        let segs = run([(T0, key(1, 1)), (T0 - 1001, key(1, 1))]);
        assert_eq!(spans(&segs), [(0, 1000)]);
        let segs = run([(T0, key(1, 1)), (T0 - 1001, key(1, 2))]);
        assert_eq!(spans(&segs), [(0, 1000), (1000, 1000)]);
    }
}
