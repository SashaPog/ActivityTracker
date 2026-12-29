//! The changes of stored time that privacy asks for.

use rusqlite::Connection;
use tracker_base::model::RuleId;
use tracker_base::privacy::Rule;

use super::convert::convert_past;
use super::kept::restore_kept;
use super::reset::reset_privacy;
use super::restore::restore_past;
use crate::Result;
use crate::salt::Salt;

/// What to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PastChange {
    /// "Apply to past data": the time of these Ignore and Alias rules is
    /// converted (SPEC §6.3).
    Convert(Vec<RuleId>),
    /// "Reset PIN": the PIN and every rule go; Hidden time keeps only its
    /// cover (§6.5).
    Reset,
    /// The deleted Alias rule's time goes back: to its kept names, or for a
    /// rule made before there were any, to its site.
    Restore(Box<Rule>),
}

/// Returns the number of segments changed.
pub fn change_past(conn: &mut Connection, change: &PastChange, salt: &Salt) -> Result<usize> {
    match change {
        PastChange::Convert(rules) => convert_past(conn, rules, salt),
        PastChange::Reset => reset_privacy(conn, salt),
        PastChange::Restore(rule) if rule.keep_name.is_some() => restore_kept(conn, rule.id),
        PastChange::Restore(rule) => restore_past(conn, rule, salt),
    }
}
