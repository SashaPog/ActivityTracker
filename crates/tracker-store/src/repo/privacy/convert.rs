//! "Apply to past data" (SPEC §6.3): stored time of an Ignore or Alias rule
//! is converted, never deleted, and its names are removed from the database.

use std::collections::HashSet;

use rusqlite::{Connection, params};
use tracker_base::model::RuleId;
use tracker_base::privacy::{Level, MatchType, Rule, Rules};

use super::{privacy_rules, recompute_hidden, stored_activities};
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
pub fn convert_past(conn: &mut Connection, ids: &[RuleId], salt: &Salt) -> Result<usize> {
    let ids: HashSet<RuleId> = ids.iter().copied().collect();
    let rules = privacy_rules(conn)?;
    // The names leave the pages too, not only the rows.
    conn.pragma_update(None, "secure_delete", true)?;
    // Without the checks: each would read all segments (not indexed by name).
    conn.pragma_update(None, "foreign_keys", false)?;
    let converted = converted(conn, &rules, &ids, salt);
    conn.pragma_update(None, "foreign_keys", true)?;
    let changed = converted?;
    // Nor do they stay in the log of the writes.
    conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))?;
    tracing::info!(segments = changed, "past data converted");
    Ok(changed)
}

fn converted(
    conn: &mut Connection,
    rules: &Rules,
    ids: &HashSet<RuleId>,
    salt: &Salt,
) -> Result<usize> {
    let tx = conn.transaction()?;
    let mut changed = of_activities(&tx, rules, ids, salt)?;
    changed += of_incognito(&tx, rules, ids, salt)?;
    if changed > 0 {
        purge(&tx, rules, ids)?;
        recompute_hidden(&tx)?;
    }
    tx.commit()?;
    Ok(changed)
}

/// What a rule puts in the place of what it matches: the alias, and the hash
/// of `address`.
fn replacement(rule: &Rule, address: Option<&str>, salt: &Salt) -> (Option<i64>, Option<String>) {
    let alias = rule.alias.filter(|_| rule.level == Level::Alias);
    let hash = alias.and(address).map(|a| salt::hex(&salt.digest(a)));
    (alias.map(|a| a.0), hash)
}

fn of_activities(
    conn: &Connection,
    rules: &Rules,
    ids: &HashSet<RuleId>,
    salt: &Salt,
) -> Result<usize> {
    let mut update = conn.prepare(&format!("{CONVERT} WHERE activity_id = ?4"))?;
    let mut changed = 0;
    for (activity, subject) in stored_activities(conn)? {
        let Some(rule) = rules
            .winner(&subject)
            .filter(|r| ids.contains(&r.id) && r.level != Level::Hidden)
        else {
            continue;
        };
        let (alias, hash) = replacement(rule, subject.address(rule.match_type), salt);
        // An ignored time has no app; an aliased app none either (SPEC §6.3).
        let no_app = alias.is_none() || rule.match_type == MatchType::App;
        changed += update.execute(params![alias, hash, no_app, activity])?;
    }
    Ok(changed)
}

/// Incognito time holds only its app, so only an app rule reaches it.
fn of_incognito(
    conn: &Connection,
    rules: &Rules,
    ids: &HashSet<RuleId>,
    salt: &Salt,
) -> Result<usize> {
    let mut update = conn.prepare(&format!(
        "{CONVERT} WHERE private AND app_id = (SELECT id FROM apps WHERE exe_name = ?4)"
    ))?;
    let mut changed = 0;
    for rule in rules.iter().filter(|r| {
        ids.contains(&r.id) && r.match_type == MatchType::App && r.level != Level::Hidden
    }) {
        let (alias, hash) = replacement(rule, Some(&rule.pattern), salt);
        changed += update.execute(params![alias, hash, true, rule.pattern])?;
    }
    Ok(changed)
}

/// Removes the names nothing uses any more, and the rows of apps that an app
/// rule replaced, unless the user set something for them.
fn purge(conn: &Connection, rules: &Rules, ids: &HashSet<RuleId>) -> Result<()> {
    conn.execute_batch(
        "DELETE FROM activities WHERE id NOT IN \
             (SELECT activity_id FROM segments WHERE activity_id IS NOT NULL); \
         DELETE FROM hidden_activities WHERE activity_id NOT IN (SELECT id FROM activities); \
         DELETE FROM titles WHERE id NOT IN \
             (SELECT title_id FROM segments WHERE title_id IS NOT NULL \
              UNION SELECT title_id FROM activities WHERE title_id IS NOT NULL); \
         DELETE FROM urls WHERE id NOT IN \
             (SELECT url_id FROM segments WHERE url_id IS NOT NULL \
              UNION SELECT url_id FROM activities WHERE url_id IS NOT NULL); \
         DELETE FROM sites WHERE id NOT IN \
             (SELECT site_id FROM segments WHERE site_id IS NOT NULL \
              UNION SELECT site_id FROM activities WHERE site_id IS NOT NULL \
              UNION SELECT site_id FROM urls);",
    )?;
    let mut drop_app = conn.prepare(
        "DELETE FROM apps WHERE exe_name = ?1 AND kind_manual = 0 \
           AND afk_threshold_s IS NULL AND passive_policy IS NULL \
           AND id NOT IN (SELECT app_id FROM segments WHERE app_id IS NOT NULL)",
    )?;
    for rule in rules.iter().filter(|r| {
        ids.contains(&r.id) && r.match_type == MatchType::App && r.level != Level::Hidden
    }) {
        drop_app.execute([&rule.pattern])?;
    }
    Ok(())
}
