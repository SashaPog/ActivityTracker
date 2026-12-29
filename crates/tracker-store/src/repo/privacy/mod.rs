//! Privacy rules and aliases (SPEC §6), and which stored activities a Hidden
//! rule covers. Patterns are never logged.

use rusqlite::{Connection, params};
use tracker_base::model::{AliasId, AppKind, RuleId};
use tracker_base::privacy::{Level, MatchType, Rule, Rules, Subject};
use tracker_base::web::url::BROWSER_SITE;

use super::activities::{ActivityKey, activity_id};
use crate::Result;

mod convert;
mod kept;
mod past;
mod reset;
mod restore;
mod screen;

pub use kept::kept_id;
pub use past::{PastChange, change_past};
pub use screen::{
    Found, RuleInput, checked_rule, covered_ms, delete_alias, rename_alias, search_history,
};

/// Every rule, in the order of precedence.
pub fn privacy_rules(conn: &Connection) -> Result<Rules> {
    type Row = (i64, String, String, String, Option<i64>, bool, Option<bool>);
    let rows: Vec<Row> = conn
        .prepare_cached(
            "SELECT id, match_type, pattern, level, alias_id, record_duration, keep_name \
             FROM privacy_rules",
        )?
        .query_map([], |r| Row::try_from(r))?
        .collect::<rusqlite::Result<_>>()?;
    let rules = rows
        .into_iter()
        .map(
            |(id, match_type, pattern, level, alias, record_duration, keep_name)| {
                Ok(Rule {
                    id: RuleId(id),
                    match_type: MatchType::parse(&match_type)?,
                    pattern,
                    level: Level::parse(&level)?,
                    alias: alias.map(AliasId),
                    record_duration,
                    keep_name,
                })
            },
        )
        .collect::<Result<Vec<_>>>()?;
    Ok(Rules::new(rules))
}

/// A rule to add; its pattern as [`tracker_base::privacy::normalize_pattern`]
/// makes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewRule {
    pub match_type: MatchType,
    pub pattern: String,
    pub level: Level,
    pub alias: Option<AliasId>,
    pub record_duration: bool,
    /// Chosen once, when an alias rule is added.
    pub keep_name: Option<bool>,
}

/// Adds a rule and applies Hidden rules to what is stored.
pub fn add_rule(conn: &mut Connection, rule: &NewRule, now_ms: i64) -> Result<RuleId> {
    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO privacy_rules \
             (match_type, pattern, level, alias_id, record_duration, created_ms, keep_name) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            rule.match_type.as_str(),
            rule.pattern,
            rule.level.as_str(),
            rule.alias.map(|a| a.0),
            rule.record_duration,
            now_ms,
            rule.keep_name
        ],
    )?;
    let id = RuleId(tx.last_insert_rowid());
    kept::forget_rule(&tx, id)?;
    recompute_hidden(&tx)?;
    tx.commit()?;
    tracing::info!(
        rule = id.0,
        level = rule.level.as_str(),
        "privacy rule added"
    );
    Ok(id)
}

/// Changes a rule. Stored time stays as it is, apart from what is Hidden.
pub fn update_rule(conn: &mut Connection, id: RuleId, rule: &NewRule) -> Result<()> {
    let tx = conn.transaction()?;
    let changed = tx.execute(
        "UPDATE privacy_rules SET match_type = ?1, pattern = ?2, level = ?3, alias_id = ?4, \
             record_duration = ?5 WHERE id = ?6",
        params![
            rule.match_type.as_str(),
            rule.pattern,
            rule.level.as_str(),
            rule.alias.map(|a| a.0),
            rule.record_duration,
            id.0
        ],
    )?;
    if changed == 0 {
        return Err(tracker_base::error::Error::NotFound("rule").into());
    }
    recompute_hidden(&tx)?;
    tx.commit()?;
    tracing::info!(rule = id.0, "privacy rule changed");
    Ok(())
}

/// Removes a rule; what only it hid is shown again.
pub fn delete_rule(conn: &mut Connection, id: RuleId) -> Result<()> {
    let tx = conn.transaction()?;
    tx.execute("DELETE FROM privacy_rules WHERE id = ?1", [id.0])?;
    recompute_hidden(&tx)?;
    tx.commit()?;
    tracing::info!(rule = id.0, "privacy rule removed");
    Ok(())
}

/// The id of the alias `name`, inserted if new.
pub fn alias_id(conn: &Connection, name: &str) -> Result<AliasId> {
    conn.execute(
        "INSERT INTO aliases (name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
        [name],
    )?;
    let id = conn.query_row("SELECT id FROM aliases WHERE name = ?1", [name], |r| {
        r.get(0)
    })?;
    Ok(AliasId(id))
}

/// Every alias, by name.
pub fn aliases(conn: &Connection) -> Result<Vec<(AliasId, String)>> {
    let rows = conn
        .prepare_cached("SELECT id, name FROM aliases ORDER BY lower(name), id")?
        .query_map([], |r| Ok((AliasId(r.get(0)?), r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// A Hidden rule covers the activity `key`, as it is recorded now. A rule
/// removed meanwhile marks nothing.
pub fn mark_hidden(conn: &Connection, key: ActivityKey, rule: RuleId) -> Result<()> {
    let activity = activity_id(conn, key)?;
    conn.prepare_cached(
        "INSERT OR REPLACE INTO hidden_activities (activity_id, rule_id) \
         SELECT ?1, id FROM privacy_rules WHERE id = ?2",
    )?
    .execute([activity, rule.0])?;
    Ok(())
}

/// The stored activities with their names, as rules match them.
pub fn stored_activities(conn: &Connection) -> Result<Vec<(i64, Subject, AppKind)>> {
    let rows = conn
        .prepare(
            "SELECT v.id, a.exe_name, t.text, s.domain, u.url, a.kind \
             FROM activities v \
             JOIN apps a ON a.id = v.app_id \
             LEFT JOIN titles t ON t.id = v.title_id \
             LEFT JOIN sites s ON s.id = v.site_id \
             LEFT JOIN urls u ON u.id = v.url_id",
        )?
        .query_map([], |r| {
            let title: Option<String> = r.get(2)?;
            let site: Option<String> = r.get(3)?;
            let kind: String = r.get(5)?;
            Ok((
                r.get(0)?,
                Subject {
                    exe: r.get(1)?,
                    title: title.unwrap_or_default(),
                    host: site.filter(|s| s != BROWSER_SITE),
                    url: r.get(4)?,
                },
                // A CHECK constraint keeps the column to the known kinds.
                AppKind::parse(&kind).unwrap_or_default(),
            ))
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// Fills `hidden_activities` anew. An activity is Hidden if any Hidden rule
/// matches it, also one that a more private rule outranks: that one does not
/// convert the past by itself, so it must not uncover it.
pub fn recompute_hidden(conn: &Connection) -> Result<()> {
    let rules = privacy_rules(conn)?;
    conn.execute("DELETE FROM hidden_activities", [])?;
    if !rules.iter().any(|r| r.level == Level::Hidden) {
        return Ok(());
    }
    let mut insert =
        conn.prepare("INSERT INTO hidden_activities (activity_id, rule_id) VALUES (?1, ?2)")?;
    for (activity, subject, _) in stored_activities(conn)? {
        let hidden = rules
            .iter()
            .find(|r| r.level == Level::Hidden && r.matches(&subject));
        if let Some(rule) = hidden {
            insert.execute([activity, rule.id.0])?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
