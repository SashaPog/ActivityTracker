//! "Reset PIN" (SPEC §6.5): the PIN and every rule go. What a Hidden rule
//! covered loses its names for good and keeps its time, as its cover.

use std::collections::{HashMap, HashSet};

use rusqlite::Connection;
use tracker_base::model::RuleId;

use super::convert::{of_activities, purge_names};
use super::{kept, privacy_rules, stored_activities};
use crate::Result;
use crate::pin::remove_pin;
use crate::salt::Salt;

/// Returns the number of segments changed.
pub(super) fn reset_privacy(conn: &mut Connection, salt: &Salt) -> Result<usize> {
    purge_names(conn, |tx| {
        let rules = privacy_rules(tx)?;
        let marks: HashMap<i64, i64> = tx
            .prepare("SELECT activity_id, rule_id FROM hidden_activities")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let mut changed = 0;
        for (activity, subject, _) in stored_activities(tx)? {
            let mark = marks.get(&activity).map(|&id| RuleId(id));
            if let Some(rule) = mark.and_then(|id| rules.iter().find(|r| r.id == id)) {
                changed += of_activities(tx, activity, &subject, rule, salt)?;
            }
        }
        kept::forget_all(tx)?;
        tx.execute("DELETE FROM privacy_rules", [])?;
        remove_pin(tx)?;
        Ok((changed, HashSet::new()))
    })
}
