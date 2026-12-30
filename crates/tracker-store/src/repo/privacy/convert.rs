//! "Apply to past data" (SPEC §6.3): stored time of an Ignore or Alias rule
//! is converted, never deleted, and its names are removed from the database.

use std::collections::HashSet;

use rusqlite::{Connection, params};
use tracker_base::model::RuleId;
use tracker_base::privacy::{Level, MatchType, Rule, Subject};

use super::{kept, privacy_rules, recompute_hidden, stored_activities};
use crate::Result;
use crate::salt::{self, Salt};

/// Takes the names and the app out of the segments of `WHERE ...`: an alias
/// (`?1`, with its hash `?2`; NULL: private time) takes their place. `?3`: the
/// app goes too.
const CONVERT: &str = "UPDATE segments SET alias_id = ?1, addr_hash = ?2, private = (?1 IS NULL), \
     app_id = CASE WHEN ?3 THEN NULL ELSE app_id END, \
     title_id = NULL, url_id = NULL, site_id = NULL, activity_id = NULL";

/// Converts the past of the rules `ids` that are Ignore or Alias rules.
/// Returns the number of segments changed.
pub(super) fn convert_past(conn: &mut Connection, ids: &[RuleId], salt: &Salt) -> Result<usize> {
    let ids: HashSet<RuleId> = ids.iter().copied().collect();
    purge_names(conn, |tx| {
        let rules = privacy_rules(tx)?;
        let chosen = |r: &Rule| ids.contains(&r.id) && r.level != Level::Hidden;
        let mut changed = 0;
        for (activity, subject, _) in stored_activities(tx)? {
            if let Some(rule) = rules.winner(&subject).filter(|r| chosen(r)) {
                changed += of_activities(tx, activity, &subject, rule, salt)?;
            }
        }
        let mut apps = HashSet::new();
        for rule in rules.iter().filter(|r| chosen(r)) {
            if rule.match_type == MatchType::App {
                changed += of_incognito(tx, rule, salt)?;
                apps.insert(rule.pattern.clone());
            }
        }
        kept::forget_covered(tx, &rules, &ids)?;
        Ok((changed, apps))
    })
}

/// Runs a conversion in one transaction and removes what it left unused from
/// the database, not only from the rows. `work` returns the segments it
/// changed and the apps whose rows may go.
pub(super) fn purge_names(
    conn: &mut Connection,
    work: impl FnOnce(&Connection) -> Result<(usize, HashSet<String>)>,
) -> Result<usize> {
    // The names leave the pages of the file too.
    conn.pragma_update(None, "secure_delete", true)?;
    // Without the checks: each would read all segments (not indexed by name).
    conn.pragma_update(None, "foreign_keys", false)?;
    let done = in_transaction(conn, work);
    conn.pragma_update(None, "foreign_keys", true)?;
    let changed = done?;
    // Nor do they stay in the log of the writes.
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    tracing::info!(segments = changed, "past data converted");
    Ok(changed)
}

fn in_transaction(
    conn: &mut Connection,
    work: impl FnOnce(&Connection) -> Result<(usize, HashSet<String>)>,
) -> Result<usize> {
    let tx = conn.transaction()?;
    let (changed, apps) = work(&tx)?;
    if changed > 0 {
        purge(&tx, &apps)?;
    }
    recompute_hidden(&tx)?;
    tx.commit()?;
    Ok(changed)
}

/// Whether the names under this rule are stored apart.
fn keeps(rule: &Rule) -> bool {
    rule.level == Level::Alias && rule.keep_name == Some(true)
}

/// What a rule puts in the place of what it matches: the alias, and the hash
/// of `address`.
fn replacement(rule: &Rule, address: Option<&str>, salt: &Salt) -> (Option<i64>, Option<String>) {
    // Of a Hidden rule it is the cover name.
    let alias = rule.alias.filter(|_| rule.level != Level::Ignore);
    let hash = alias.and(address).map(|a| salt::hex(&salt.digest(a)));
    (alias.map(|a| a.0), hash)
}

/// The segments of one activity take what `rule` leaves of it.
pub(super) fn of_activities(
    conn: &Connection,
    activity: i64,
    subject: &Subject,
    rule: &Rule,
    salt: &Salt,
) -> Result<usize> {
    if keeps(rule) {
        kept::keep_activity(conn, rule.id, activity)?;
    }
    let (alias, hash) = replacement(rule, rule.address(subject), salt);
    // Private time has no app; an aliased app none either (SPEC §6.3).
    let no_app = alias.is_none() || rule.match_type == MatchType::App;
    Ok(conn
        .prepare_cached(&format!("{CONVERT} WHERE activity_id = ?4"))?
        .execute(params![alias, hash, no_app, activity])?)
}

/// Incognito time holds only its app, so only an app rule reaches it.
fn of_incognito(conn: &Connection, rule: &Rule, salt: &Salt) -> Result<usize> {
    if keeps(rule) {
        kept::keep_incognito(conn, rule.id, &rule.pattern)?;
    }
    let (alias, hash) = replacement(rule, Some(&rule.pattern), salt);
    let sql =
        format!("{CONVERT} WHERE private AND app_id = (SELECT id FROM apps WHERE exe_name = ?4)");
    Ok(conn
        .prepare_cached(&sql)?
        .execute(params![alias, hash, true, rule.pattern])?)
}

/// Removes the names nothing uses any more, and the rows of `apps` (those an
/// app rule replaced), unless the user set something for them.
fn purge(conn: &Connection, apps: &HashSet<String>) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM activities WHERE id NOT IN \
             (SELECT activity_id FROM segments WHERE activity_id IS NOT NULL); \
         DELETE FROM hidden_activities WHERE activity_id NOT IN (SELECT id FROM activities); \
         DELETE FROM activity_categories WHERE activity_id NOT IN (SELECT id FROM activities); \
         DELETE FROM titles WHERE id NOT IN \
             (SELECT title_id FROM segments WHERE title_id IS NOT NULL \
              UNION SELECT title_id FROM activities WHERE title_id IS NOT NULL); \
         DELETE FROM urls WHERE id NOT IN \
             (SELECT url_id FROM segments WHERE url_id IS NOT NULL \
              UNION SELECT url_id FROM activities WHERE url_id IS NOT NULL); \
         DELETE FROM sites WHERE id NOT IN \
             (SELECT site_id FROM segments WHERE site_id IS NOT NULL \
              UNION SELECT site_id FROM activities WHERE site_id IS NOT NULL \
              UNION SELECT site_id FROM urls \
              UNION SELECT site_id FROM count_lists WHERE site_id IS NOT NULL);",
    )?;
    let mut drop_app = conn.prepare(
        "DELETE FROM apps WHERE exe_name = ?1 AND kind_manual = 0 \
           AND afk_threshold_s IS NULL AND passive_signals IS NULL \
           AND id NOT IN (SELECT app_id FROM segments WHERE app_id IS NOT NULL) \
           AND id NOT IN (SELECT app_id FROM count_lists WHERE app_id IS NOT NULL)",
    )?;
    for exe in apps {
        drop_app.execute([exe])?;
    }
    Ok(())
}
