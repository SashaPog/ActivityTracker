//! Changes of the past ([`PastChange`]). The collector does them: it is the one that writes segments, so
//! nothing it holds in memory may bring a converted name back.

use tracker_store::repo::PastChange;
use tracker_store::{Result, SegmentStore};

use super::Collector;
use super::dictionary::Dictionary;

/// Returns the number of segments changed.
pub fn change_past<S: SegmentStore>(c: &mut Collector<S>, change: &PastChange) -> Result<usize> {
    // Everything with names in clear has to be written or forgotten.
    c.flush()?;
    c.journal.queue(c.side.end_at(i64::MAX));
    c.journal.queue(c.main.close());
    c.flush()?;
    c.judge.forget_pending();
    c.side.forget_before(i64::MAX);
    c.live.on_pause(); // what is in front starts anew
    let changed = c.journal.store.change_past(change, &c.policy.salt)?;
    // The remembered ids may be of removed rows.
    c.dictionary = Dictionary::new(c.policy.allowlist.clone());
    Ok(changed)
}
