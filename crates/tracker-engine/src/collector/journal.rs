//! Writing (SPEC §3.2): batches, transactions, and up to when time is stored.
//!
//! Closed segments wait here. They are written together with the open ones, in
//! one transaction, at most every [`FLUSH_INTERVAL_MS`] of heartbeat time, and
//! at once when the collector asks (a system event, a rewrite, shutdown). A
//! crash loses at most the last interval.

use tracker_base::model::{Layer, SampleKey, Segment, SegmentId};
use tracker_store::{Result, SegmentStore};

/// Batched segment writes are flushed at most this often, in monotonic
/// heartbeat time (SPEC §3.2).
pub const FLUSH_INTERVAL_MS: u64 = 10_000;

/// While writing fails, closed segments are kept only this long (SPEC §10).
pub const UNWRITTEN_LIMIT_MS: i64 = 10 * 60_000;

/// Where an open segment was stored, and up to when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Written {
    pub layer: Layer,
    /// With `start_ms`, which open segment it is.
    pub key: SampleKey,
    pub start_ms: i64,
    pub id: SegmentId,
    pub end_ms: i64,
}

#[derive(Debug)]
pub struct Journal<S> {
    pub(super) store: S,
    /// Closed segments not yet written (new, or with a changed end).
    queued: Vec<Segment>,
    /// Monotonic time of the last periodic flush.
    last_flush_mono: Option<u64>,
    /// The end of the furthest `main` segment written.
    stored_until_ms: Option<i64>,
}

impl<S: SegmentStore> Journal<S> {
    pub fn new(store: S) -> Self {
        Self {
            store,
            queued: Vec::new(),
            last_flush_mono: None,
            stored_until_ms: None,
        }
    }

    /// True once every [`FLUSH_INTERVAL_MS`] of monotonic time; the first
    /// call starts the interval.
    pub fn is_due(&mut self, mono_ms: u64) -> bool {
        let due = self
            .last_flush_mono
            .map(|last| mono_ms.saturating_sub(last) >= FLUSH_INTERVAL_MS);
        if due != Some(false) {
            self.last_flush_mono = Some(mono_ms);
        }
        due == Some(true)
    }

    /// Takes closed segments, to be written with the next batch.
    pub fn queue(&mut self, closed: impl IntoIterator<Item = Segment>) {
        self.queued.extend(closed);
    }

    /// The closed segments that still have to be written.
    pub fn queued(&self) -> &[Segment] {
        &self.queued
    }

    /// Writes what is queued and the `open` segments in one transaction, and
    /// tells where the open ones are now. Nothing to write: no transaction.
    /// On error the queue is kept and retried by the next call, without what
    /// is older than [`UNWRITTEN_LIMIT_MS`].
    pub fn write(&mut self, open: Vec<Segment>) -> Result<Vec<Written>> {
        let closed = self.queued.len();
        self.queued.extend(open);
        if self.queued.is_empty() {
            return Ok(Vec::new());
        }
        let ids = self.store.write_segments(&self.queued);
        let ids = ids.inspect_err(|_| self.keep_after_failure(closed))?;
        let batch = std::mem::take(&mut self.queued);
        self.note_stored(&batch);
        let open = batch.iter().zip(ids).skip(closed);
        Ok(open
            .map(|(seg, id)| Written {
                layer: seg.key.layer,
                key: seg.key,
                start_ms: seg.start_ms,
                id,
                end_ms: seg.end_ms,
            })
            .collect())
    }

    /// Leaves the `closed` first segments queued, less those that ended too
    /// long before the newest end of the batch.
    fn keep_after_failure(&mut self, closed: usize) {
        let newest = self.queued.iter().map(|s| s.end_ms).max().unwrap_or(0);
        self.queued.truncate(closed);
        self.queued
            .retain(|s| s.end_ms > newest - UNWRITTEN_LIMIT_MS);
        let dropped = closed - self.queued.len();
        if dropped > 0 {
            tracing::warn!(segments = dropped, "unwritten time given up");
        }
    }

    /// Replaces the stored time covered by `segs` with them, in one
    /// transaction. The rewrite cuts stored rows, so everything has to be
    /// written before. Returns the last one as stored. Nothing to replace: no
    /// transaction.
    pub fn replace(&mut self, segs: &[Segment]) -> Result<Option<Segment>> {
        if segs.is_empty() {
            return Ok(None);
        }
        let ids = self.store.replace_segments(segs)?;
        tracing::debug!(runs = segs.len(), "pending time reclassified");
        self.note_stored(segs);
        Ok(segs.last().map(|last| Segment {
            id: ids.last().copied(),
            ..last.clone()
        }))
    }

    /// Moves the stored time from `from_ms` on `by_ms` earlier. Everything
    /// has to be written before.
    pub fn move_back(&mut self, from_ms: i64, by_ms: i64) -> Result<()> {
        self.store.move_segments_back(from_ms, by_ms)?;
        let moved = |end: i64| if end >= from_ms { end - by_ms } else { end };
        self.stored_until_ms = self.stored_until_ms.map(moved);
        Ok(())
    }

    /// Removes the stored time after `t_ms`. Everything has to be written
    /// before.
    pub fn cut_after(&mut self, t_ms: i64) -> Result<()> {
        self.store.cut_after(t_ms)?;
        self.stored_until_ms = self.stored_until_ms.map(|end| end.min(t_ms));
        Ok(())
    }

    /// The end of the stored `main` time; `None` before the first write.
    pub fn stored_until_ms(&self) -> Option<i64> {
        self.stored_until_ms
    }

    /// Before this, `main` time is stored and will not change: what is
    /// pending since `pending_ms` may still be rewritten. (A rewrite that
    /// failed is the exception: it changes earlier time once it succeeds.)
    pub fn settled_ms(&self, pending_ms: Option<i64>) -> Option<i64> {
        let stored = self.stored_until_ms?;
        Some(settled_at(stored, pending_ms))
    }

    fn note_stored(&mut self, segs: &[Segment]) {
        let main = segs.iter().filter(|s| s.key.layer == Layer::Main);
        self.stored_until_ms = main.map(|s| s.end_ms).chain(self.stored_until_ms).max();
    }
}

/// The end of the settled time, if time is stored until `stored_ms` and may
/// still be rewritten from `pending_ms` on.
pub fn settled_at(stored_ms: i64, pending_ms: Option<i64>) -> i64 {
    pending_ms.map_or(stored_ms, |p| p.min(stored_ms))
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{
        AppId, CountPart, IdleRules, SampleKey, SiteId, State, TitleId, UrlId,
    };

    use super::*;
    use tracker_base::model::KeptId;
    use tracker_base::model::RuleId;
    use tracker_base::privacy::KeptName;
    use tracker_store::repo::ActivityKey;
    use tracker_store::repo::PastChange;
    use tracker_store::salt::Salt;

    /// Keeps segments in memory, unless it is told to fail.
    #[derive(Default)]
    struct FakeStore {
        rows: Vec<(i64, i64)>,
        fail: bool,
    }

    impl SegmentStore for FakeStore {
        fn app_id(&mut self, _: &str, _: &str, _: Option<&str>, _: i64) -> Result<AppId> {
            unreachable!("the journal looks up no names")
        }

        fn may_count(&mut self, _: CountPart, _: Option<AppId>, _: Option<SiteId>) -> Result<bool> {
            Ok(true)
        }

        fn is_game(&mut self, _: AppId) -> Result<bool> {
            unreachable!("the journal asks nothing about apps")
        }

        fn idle_rules(&mut self, _: Option<AppId>) -> Result<IdleRules> {
            unreachable!("the journal reads no rules")
        }

        fn idle_rules_of(&mut self, _: &str, _: &str) -> Result<IdleRules> {
            unreachable!("the journal reads no rules")
        }

        fn mark_hidden(&mut self, _: ActivityKey, _: RuleId) -> Result<()> {
            unreachable!("the journal marks nothing")
        }

        fn kept_id(&mut self, _: RuleId, _: &KeptName) -> Result<Option<KeptId>> {
            unreachable!("the journal keeps no names")
        }

        fn change_past(&mut self, _: &PastChange, _: &Salt) -> Result<usize> {
            Ok(0)
        }

        fn title_id(&mut self, _: &str) -> Result<TitleId> {
            unreachable!("the journal looks up no names")
        }

        fn url_ids(&mut self, _: &str, _: Option<&str>) -> Result<(SiteId, Option<UrlId>)> {
            unreachable!("the journal looks up no names")
        }

        fn url_genre(&mut self, _: UrlId, _: &str) -> Result<()> {
            unreachable!("the journal looks up no names")
        }

        fn write_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
            if self.fail {
                return Err(tracker_base::Error::Invariant("disk full".into()).into());
            }
            let ids = segs.iter().map(|seg| {
                let row = (seg.start_ms, seg.end_ms);
                let Some(SegmentId(id)) = seg.id else {
                    self.rows.push(row);
                    return SegmentId(self.rows.len() as i64 - 1);
                };
                self.rows[id as usize] = row;
                SegmentId(id)
            });
            Ok(ids.collect())
        }

        fn replace_segments(&mut self, segs: &[Segment]) -> Result<Vec<SegmentId>> {
            self.rows.clear();
            self.write_segments(segs)
        }

        fn move_segments_back(&mut self, _: i64, _: i64) -> Result<()> {
            unreachable!("tested over a database")
        }

        fn stored_end_ms(&mut self) -> Result<Option<i64>> {
            unreachable!("tested over a database")
        }

        fn cut_after(&mut self, _: i64) -> Result<()> {
            unreachable!("tested over a database")
        }
    }

    fn seg(layer: Layer, start_ms: i64, end_ms: i64) -> Segment {
        let key = SampleKey {
            layer,
            state: State::Active,
            app_id: None,
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            kept_id: None,
            addr_hash: None,
            private: false,
            away_reason: None,
        };
        Segment::new(start_ms, end_ms, key).expect("segment")
    }

    #[test]
    fn a_failed_write_loses_nothing_and_writes_nothing_twice() {
        let mut j = Journal::new(FakeStore::default());
        let mut open = seg(Layer::Main, 10, 20);
        j.queue([seg(Layer::Main, 0, 10)]);
        j.store.fail = true;
        assert!(j.write(vec![open.clone()]).is_err());
        assert_eq!(j.queued().len(), 1, "the open segment is not queued");
        assert_eq!(j.stored_until_ms(), None);

        j.store.fail = false;
        open.end_ms = 30;
        let written = j.write(vec![open.clone()]).expect("write");
        assert_eq!(j.store.rows, [(0, 10), (10, 30)]);
        assert_eq!(
            written,
            [Written {
                layer: Layer::Main,
                key: open.key,
                start_ms: open.start_ms,
                id: SegmentId(1),
                end_ms: 30
            }]
        );

        // Grown and closed, it updates its row.
        open.id = Some(SegmentId(1));
        open.end_ms = 40;
        j.queue([open]);
        j.write(Vec::new()).expect("write");
        j.write(Vec::new()).expect("nothing to write");
        assert_eq!(j.store.rows, [(0, 10), (10, 40)]);
    }

    #[test]
    fn a_store_that_fails_for_long_keeps_the_last_ten_minutes() {
        let mut j = Journal::new(FakeStore::default());
        j.store.fail = true;
        let minute = 60_000;
        for i in 0..30 {
            j.queue([seg(Layer::Main, i * minute, (i + 1) * minute)]);
            assert!(j.write(Vec::new()).is_err());
        }
        assert_eq!(j.queued().len(), 10);
        j.store.fail = false;
        j.write(Vec::new()).expect("write");
        assert_eq!(j.store.rows[0], (20 * minute, 21 * minute));
    }

    #[test]
    fn only_main_time_moves_what_is_stored() {
        let mut j = Journal::new(FakeStore::default());
        j.write(vec![seg(Layer::BgAudio, 0, 90)]).expect("write");
        assert_eq!(j.settled_ms(Some(5)), None, "nothing stored yet");
        j.write(vec![seg(Layer::Main, 0, 50)]).expect("write");
        assert_eq!(j.settled_ms(None), Some(50));
        assert_eq!(j.settled_ms(Some(20)), Some(20), "pending since 20");
        assert_eq!(j.settled_ms(Some(60)), Some(50));
        j.write(vec![seg(Layer::Main, 0, 40)]).expect("write");
        assert_eq!(j.stored_until_ms(), Some(50), "never back");
    }

    #[test]
    fn a_rewrite_returns_the_last_segment_with_its_id() {
        let mut j = Journal::new(FakeStore::default());
        let segs = vec![seg(Layer::Main, 0, 10), seg(Layer::Main, 10, 30)];
        let last = j.replace(&segs).expect("replace").expect("a last one");
        assert_eq!((last.id, last.end_ms), (Some(SegmentId(1)), 30));
        assert_eq!(j.stored_until_ms(), Some(30));
    }

    #[test]
    fn a_flush_is_due_every_10_s_from_the_first_heartbeat() {
        let mut j = Journal::new(FakeStore::default());
        let due: Vec<u64> = (5..40).filter(|s| j.is_due(s * 1000)).collect();
        assert_eq!(due, [15, 25, 35]);
    }
}
