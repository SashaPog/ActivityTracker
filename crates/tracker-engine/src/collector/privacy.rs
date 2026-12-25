//! "Apply to past data" (SPEC §6.3). The collector does it: it is the one
//! that writes segments, so nothing it holds in memory may bring a converted
//! name back.

use tracker_base::model::RuleId;
use tracker_store::{Result, SegmentStore};

use super::Collector;
use super::dictionary::Dictionary;

/// Converts the stored time of the Ignore and Alias rules `rules`. Returns
/// the number of segments changed.
pub fn convert_past<S: SegmentStore>(c: &mut Collector<S>, rules: &[RuleId]) -> Result<usize> {
    // Everything with names in clear has to be written or forgotten.
    c.flush()?;
    c.journal.queue(c.side.end_at(i64::MAX));
    c.journal.queue(c.main.close());
    c.flush()?;
    c.judge.forget_pending();
    c.side.forget_before(i64::MAX);
    c.live.on_pause(); // what is in front starts anew
    let changed = c.journal.store.convert_past(rules, &c.policy.salt)?;
    // The remembered ids may be of removed rows.
    c.dictionary = Dictionary::new(c.policy.allowlist.clone());
    Ok(changed)
}
