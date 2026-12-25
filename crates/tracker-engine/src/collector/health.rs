//! Is anything being recorded (task F.1.5)? Two things can stop it without a
//! word: writes that fail, and a clock behind the time already stored. The
//! second one the user can end with [`record_again`].

use tracker_base::live::Trouble;
use tracker_store::{Result, SegmentStore};

use super::main_track::forget_after;
use super::{CLOCK_JUMP_MS, Collector};

/// What the collector noticed last.
#[derive(Debug, Default)]
pub struct Health {
    write_failed: bool,
    /// A heartbeat could not be stored since the last write.
    lost_since_write: bool,
    behind_until_ms: Option<i64>,
}

impl Health {
    /// Every heartbeat tells how it went. A full disk refuses new names
    /// while rows that only grow may still be written.
    pub fn note_heartbeat<T>(&mut self, processed: &Result<T>) {
        if processed.is_err() {
            self.write_failed = true;
            self.lost_since_write = true;
        }
    }

    /// Every write tells how it went. One that worked ends the trouble only
    /// if nothing failed since the write before it.
    pub fn note_write<T>(&mut self, written: &Result<T>) {
        self.write_failed = written.is_err() || self.lost_since_write;
        self.lost_since_write = false;
    }

    /// Whether the heartbeat at `ts_ms` is dropped because stored time ends
    /// at `floor_ms`, after it. A few seconds (the clock was corrected) are
    /// not worth a word.
    pub fn drops(&mut self, ts_ms: i64, floor_ms: i64) -> bool {
        if ts_ms >= floor_ms {
            self.behind_until_ms = None;
            return false;
        }
        if floor_ms.saturating_sub(ts_ms) > CLOCK_JUMP_MS.cast_signed() {
            self.behind_until_ms = Some(floor_ms);
        }
        true
    }

    pub fn forget_clock(&mut self) {
        self.behind_until_ms = None;
    }

    /// What stops the recording; the clock first, as waiting won't help with
    /// a full disk either.
    pub fn trouble(&self) -> Option<Trouble> {
        self.behind_until_ms
            .map(|until_ms| Trouble::ClockBehind { until_ms })
            .or(self.write_failed.then_some(Trouble::WriteFailed))
    }
}

/// The user's way out of a clock behind stored time: the rows that lie after
/// `now_ms` are removed and recording starts again at once. Without that
/// trouble it does nothing. The caller backs the database up first.
pub fn record_again<S: SegmentStore>(c: &mut Collector<S>, now_ms: i64) -> Result<()> {
    if !matches!(c.health.trouble(), Some(Trouble::ClockBehind { .. })) {
        return Ok(());
    }
    c.flush()?;
    c.journal.cut_after(now_ms)?;
    forget_after(&mut c.main, now_ms);
    c.side.forget_before(i64::MAX);
    c.judge.forget_pending();
    c.live.on_pause(); // what is in front starts anew
    c.health.forget_clock();
    tracing::info!("rows ahead of the clock removed, recording again");
    Ok(())
}
