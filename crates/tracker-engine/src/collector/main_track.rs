//! The open `main` segment (SPEC §3.2). Main segments never overlap: none
//! starts before the end of the one before, also after the clock went back.
//!
//! No storage: whatever leaves the track and still has to be written is
//! returned, for the [`super::journal::Journal`].

use tracker_base::model::{AwayReason, PassiveReason, SampleKey, Segment, SegmentId, State};
use tracker_store::Result;

use super::merger::{Merge, Merger};

#[derive(Debug)]
pub struct MainTrack {
    merger: Merger,
    /// No segment starts before this wall time: the end of the last segment
    /// closed outside the merger (gap, clock jump). With the merger's own
    /// clamp to the open segment's end, segments never overlap.
    floor_ms: i64,
    /// `end_ms` of the open segment as last written; meaningful while the
    /// open segment has an id.
    written_end_ms: i64,
}

impl Default for MainTrack {
    fn default() -> Self {
        Self {
            merger: Merger::new(),
            floor_ms: i64::MIN,
            written_end_ms: i64::MIN,
        }
    }
}

/// A track that starts no segment before `floor_ms`.
pub fn track_after(floor_ms: i64) -> MainTrack {
    MainTrack {
        floor_ms,
        ..MainTrack::default()
    }
}

/// The stored time after `t_ms` is gone.
pub fn forget_after(track: &mut MainTrack, t_ms: i64) {
    track.floor_ms = track.floor_ms.min(t_ms);
}

impl MainTrack {
    /// The segment being extended.
    pub fn open(&self) -> Option<&Segment> {
        self.merger.open()
    }

    /// Time before this is taken.
    pub fn floor_ms(&self) -> i64 {
        self.floor_ms
    }

    /// The stored time from `from_ms` on moved `by_ms` earlier.
    pub fn move_back(&mut self, from_ms: i64, by_ms: i64) {
        if self.floor_ms >= from_ms {
            self.floor_ms -= by_ms;
        }
    }

    /// Where a sample taken at `ts_ms` starts: never before the open
    /// segment's end. That only differs from `ts_ms` for sampler jitter or a
    /// backward clock correction too small to be a clock change; the merger
    /// and the pending buffer then both see the same shifted sample, so
    /// pending runs keep matching the stored segments and the rewrite never
    /// leaves an overlap.
    pub fn sample_start(&self, ts_ms: i64) -> i64 {
        self.open().map_or(ts_ms, |o| ts_ms.max(o.end_ms))
    }

    /// Adds a sample; returns the segment it closed.
    pub fn push(&mut self, ts_ms: i64, key: SampleKey) -> Result<Option<Segment>> {
        Ok(match self.merger.push(ts_ms, key)? {
            Merge::Started { closed } => self.unless_written(closed.map(|s| *s)),
            Merge::Extended => None,
        })
    }

    /// Adds passive reasons to the open segment.
    pub fn add_reason(&mut self, reason: PassiveReason) {
        self.merger.add_reason(reason);
    }

    /// Closes the open segment at its current end. Nothing later starts
    /// before that.
    pub fn close(&mut self) -> Option<Segment> {
        let seg = self.merger.close()?;
        self.floor_ms = self.floor_ms.max(seg.end_ms);
        self.unless_written(Some(seg))
    }

    /// Moves the open segment's end to `t_ms`. An `away` segment may grow to
    /// `t_ms` (no heartbeats while asleep); any other is only cut short. It
    /// stays open, so the next sample, having another key, starts no earlier
    /// than its end.
    pub fn cut_at(&mut self, t_ms: i64) {
        let Some(mut seg) = self.merger.close() else {
            return;
        };
        let end = if seg.key.state == State::Away {
            t_ms
        } else {
            t_ms.min(seg.end_ms)
        };
        seg.end_ms = end.max(seg.start_ms);
        self.merger.reopen(seg);
    }

    /// Opens an empty `away` segment at `t_ms`, or where the time before it
    /// ends; heartbeats and the leave event extend it. Returns the segment it
    /// closed.
    pub fn start_away(&mut self, t_ms: i64, reason: AwayReason) -> Result<Option<Segment>> {
        let start = self.sample_start(t_ms).max(self.floor_ms);
        let away = Segment::new(start, start, SampleKey::away(reason))?;
        let replaced = self.merger.reopen(away);
        Ok(self.unless_written(replaced))
    }

    /// Closes the open segment and opens an `away/unknown` one from its end
    /// (or `start_ms`) to `end_ms`, so the next sample starts right after it.
    /// Not if that lies wholly before earlier time (the clock went back): it
    /// is stored already. Returns the segment it closed.
    pub fn fill_hole(&mut self, start_ms: i64, end_ms: i64) -> Result<Option<Segment>> {
        let start_ms = self.open().map_or(start_ms, |o| o.end_ms);
        let closed = self.close();
        let start = start_ms.max(self.floor_ms);
        if start < end_ms {
            let key = SampleKey::away(AwayReason::Unknown);
            self.merger.reopen(Segment::new(start, end_ms, key)?);
            tracing::info!(
                gap_ms = end_ms - start,
                "gap without heartbeats stored as away"
            );
        }
        Ok(closed)
    }

    /// The end of the stored time was rewritten: `last`, its last segment,
    /// takes the place of the open one, which is part of what was replaced.
    pub fn replaced_by(&mut self, last: Option<Segment>) {
        if let Some(last) = last {
            self.written_end_ms = last.end_ms;
            self.merger.reopen(last);
        }
    }

    /// The open segment, if it has to be written.
    pub fn to_write(&self) -> Option<&Segment> {
        self.open().filter(|s| !self.is_written(s))
    }

    /// The open segment was stored as `id` up to `end_ms`.
    pub fn written(&mut self, id: SegmentId, end_ms: i64) {
        self.merger.set_open_id(id);
        self.written_end_ms = end_ms;
    }

    fn is_written(&self, seg: &Segment) -> bool {
        seg.id.is_some() && seg.end_ms == self.written_end_ms
    }

    fn unless_written(&self, seg: Option<Segment>) -> Option<Segment> {
        seg.filter(|s| !self.is_written(s))
    }
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{AppId, Layer};

    use super::*;

    fn key(app: i64) -> SampleKey {
        SampleKey {
            layer: Layer::Main,
            state: State::Active,
            app_id: Some(AppId(app)),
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

    fn span(seg: Option<&Segment>) -> Option<(i64, i64)> {
        seg.map(|s| (s.start_ms, s.end_ms))
    }

    /// App 1 from 0 to `seconds`.
    fn track(seconds: i64) -> MainTrack {
        let mut t = MainTrack::default();
        for s in 0..seconds {
            assert_eq!(t.push(s * 1000, key(1)).expect("push"), None);
        }
        t
    }

    #[test]
    fn only_what_is_not_written_comes_back() {
        let mut t = track(5);
        assert_eq!(span(t.to_write()), Some((0, 5000)));
        t.written(SegmentId(1), 5000);
        assert_eq!(t.to_write(), None);
        assert_eq!(t.push(5000, key(2)).expect("push"), None, "written as is");

        let mut t = track(5);
        t.written(SegmentId(1), 4000);
        let closed = t.push(5000, key(2)).expect("push");
        assert_eq!(span(closed.as_ref()), Some((0, 5000)), "it grew since");
    }

    #[test]
    fn cutting_shortens_use_and_extends_away() {
        let mut t = track(5);
        t.cut_at(9000);
        assert_eq!(span(t.open()), Some((0, 5000)));
        t.cut_at(3000);
        assert_eq!(span(t.open()), Some((0, 3000)));
        t.cut_at(-1000);
        assert_eq!(span(t.open()), Some((0, 0)), "never before its start");

        let closed = t.start_away(3000, AwayReason::Sleep).expect("away");
        assert_eq!(span(closed.as_ref()), Some((0, 0)));
        t.cut_at(60_000);
        assert_eq!(span(t.open()), Some((3000, 60_000)));
    }

    #[test]
    fn nothing_starts_before_closed_time() {
        let mut t = track(5);
        assert_eq!(t.close().map(|s| s.end_ms), Some(5000));
        assert_eq!(t.floor_ms(), 5000);
        t.start_away(2000, AwayReason::Lock).expect("away");
        assert_eq!(span(t.open()), Some((5000, 5000)));
    }

    #[test]
    fn a_hole_is_filled_from_the_end_of_the_open_segment() {
        let mut t = track(5);
        let closed = t.fill_hole(6000, 90_000).expect("hole");
        assert_eq!(span(closed.as_ref()), Some((0, 5000)));
        assert_eq!(span(t.open()), Some((5000, 90_000)));
        // One that is over before stored time ends is stored already.
        let mut t = track(5);
        t.fill_hole(0, 4000).expect("hole");
        assert_eq!(t.open(), None);
    }

    #[test]
    fn a_rewrite_replaces_the_open_segment_as_written() {
        let mut t = track(5);
        let mut last = Segment::new(1000, 5000, key(1)).expect("segment");
        last.id = Some(SegmentId(7));
        t.replaced_by(Some(last));
        assert_eq!(t.to_write(), None);
        assert_eq!(t.push(5000, key(1)).expect("push"), None);
        assert_eq!(span(t.to_write()), Some((1000, 6000)));
    }
}
