//! Changes of the past: "apply to past data" (SPEC §6.3) and "Reset PIN"
//! (§6.5). The collector does them: it is the one that writes segments, so
//! nothing it holds in memory may bring a converted name back.

use tracker_base::model::RuleId;
use tracker_store::{Result, SegmentStore};

use super::Collector;
use super::dictionary::Dictionary;

/// What to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PastChange {
    /// The stored time of these Ignore and Alias rules is converted.
    Convert(Vec<RuleId>),
    /// The PIN and every rule go; Hidden time keeps only its cover.
    Reset,
}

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
    let changed = match change {
        PastChange::Convert(rules) => c.journal.store.convert_past(rules, &c.policy.salt)?,
        PastChange::Reset => c.journal.store.reset_privacy(&c.policy.salt)?,
    };
    // The remembered ids may be of removed rows.
    c.dictionary = Dictionary::new(c.policy.allowlist.clone());
    Ok(changed)
}
