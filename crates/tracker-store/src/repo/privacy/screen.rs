//! What the privacy screen asks (SPEC §9.6): a rule as typed, the search of
//! the recorded history, what a rule covers, and the aliases.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};
use tracker_base::error::Error;
use tracker_base::model::{AliasId, RuleId};
use tracker_base::privacy::{Level, MatchType, Rule, Subject, normalize_pattern};
use tracker_base::web::url::QueryAllowlist;

use super::{NewRule, alias_id, privacy_rules, stored_activities};
use crate::Result;
use crate::settings::QUERY_ALLOWLIST;

/// Longest alias name, in characters.
const MAX_ALIAS_CHARS: usize = 100;
/// Most finds of each kind the history search gives.
const FINDS: usize = 6;

/// A rule as the form has it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleInput {
    pub match_type: MatchType,
    pub pattern: String,
    pub level: Level,
    /// The alias name; needed for an alias rule, optional for a Hidden one.
    pub alias: Option<String>,
    pub record_duration: bool,
}

fn invalid(key: &'static str, reason: &'static str) -> Error {
    Error::InvalidSetting { key, reason }
}

fn allowlist(conn: &Connection) -> Result<QueryAllowlist> {
    Ok(QueryAllowlist::with_setting(QUERY_ALLOWLIST.read(conn)?))
}

fn alias_name(name: &str) -> Result<&str> {
    let name = name.trim();
    if name.is_empty() {
        return Err(invalid("alias", "the alias is empty").into());
    }
    if name.chars().count() > MAX_ALIAS_CHARS {
        return Err(invalid("alias", "the alias is too long").into());
    }
    Ok(name)
}

/// The rule to store for `input`; `of` is the rule being edited. A new alias
/// name is added to the aliases.
pub fn checked_rule(conn: &Connection, input: &RuleInput, of: Option<RuleId>) -> Result<NewRule> {
    let pattern = normalize_pattern(input.match_type, &input.pattern, &allowlist(conn)?)
        .map_err(|reason| invalid("pattern", reason))?;
    let twice = privacy_rules(conn)?
        .iter()
        .any(|r| Some(r.id) != of && r.match_type == input.match_type && r.pattern == pattern);
    if twice {
        return Err(invalid("pattern", "there is a rule for this already").into());
    }
    let alias = match (input.level, input.alias.as_deref().map(str::trim)) {
        (Level::Ignore, _) | (Level::Hidden, None | Some("")) => None,
        (Level::Alias | Level::Hidden, name) => {
            Some(alias_id(conn, alias_name(name.unwrap_or_default())?)?)
        }
    };
    Ok(NewRule {
        match_type: input.match_type,
        pattern,
        level: input.level,
        alias,
        record_duration: input.level == Level::Ignore && input.record_duration,
    })
}

/// The rules that match `typed`, taken as an app, a title and an address at
/// once, the winner first.
pub fn test_rules(conn: &Connection, typed: &str) -> Result<Vec<Rule>> {
    let allow = allowlist(conn)?;
    let typed = typed.trim();
    let page = |t: MatchType| normalize_pattern(t, typed, &allow).ok();
    let subject = Subject {
        exe: page(MatchType::App).unwrap_or_default(),
        title: typed.to_owned(),
        host: page(MatchType::Domain),
        url: page(MatchType::Url),
    };
    Ok(privacy_rules(conn)?
        .matching(&subject)
        .into_iter()
        .cloned()
        .collect())
}

/// Something recorded that a rule could be about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub match_type: MatchType,
    pub pattern: String,
}

/// Apps, sites and pages in the history that hold `text`. Hidden activities
/// count only if [`crate::cover`] reveals them.
pub fn search_history(conn: &Connection, text: &str) -> Result<Vec<Found>> {
    let text = text.trim().to_lowercase();
    if text.is_empty() {
        return Ok(Vec::new());
    }
    let mut found = Vec::new();
    for (match_type, column) in [
        (MatchType::App, "a.exe_name"),
        (MatchType::Domain, "s.domain"),
        (MatchType::Url, "u.url"),
    ] {
        let sql = format!(
            "SELECT {column} FROM activities v \
             JOIN apps a ON a.id = v.app_id \
             LEFT JOIN sites s ON s.id = v.site_id \
             LEFT JOIN urls u ON u.id = v.url_id \
             LEFT JOIN hidden_activities h ON h.activity_id = v.id AND NOT revealed() \
             WHERE h.activity_id IS NULL \
               AND instr(lower({column} || ' ' || coalesce(a.display_name, '')), ?1) > 0 \
             GROUP BY {column} ORDER BY max(v.id) DESC LIMIT {FINDS}"
        );
        let patterns: Vec<String> = conn
            .prepare(&sql)?
            .query_map([&text], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        found.extend(patterns.into_iter().map(|pattern| Found {
            match_type,
            pattern,
        }));
    }
    Ok(found)
}

/// The recorded time in front that a rule for `pattern` would cover.
pub fn covered_ms(conn: &Connection, match_type: MatchType, typed: &str) -> Result<i64> {
    let Ok(pattern) = normalize_pattern(match_type, typed, &allowlist(conn)?) else {
        return Ok(0);
    };
    let rule = Rule {
        id: RuleId(0),
        match_type,
        pattern,
        level: Level::Hidden,
        alias: None,
        record_duration: false,
    };
    // A Hidden activity is left out unless revealed.
    let times: HashMap<i64, i64> = conn
        .prepare(
            "SELECT s.activity_id, sum(s.end_ms - s.start_ms) FROM segments s \
             LEFT JOIN hidden_activities h \
                    ON h.activity_id = s.activity_id AND NOT revealed() \
             WHERE s.layer = 'main' AND s.activity_id IS NOT NULL AND h.activity_id IS NULL \
             GROUP BY s.activity_id",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(stored_activities(conn)?
        .into_iter()
        .filter(|(_, subject, _)| rule.matches(subject))
        .filter_map(|(activity, _, _)| times.get(&activity))
        .sum())
}

pub fn rename_alias(conn: &Connection, id: AliasId, name: &str) -> Result<()> {
    let name = alias_name(name)?;
    let taken: Option<i64> = conn
        .query_row(
            "SELECT id FROM aliases WHERE name = ?1 AND id <> ?2",
            params![name, id.0],
            |r| r.get(0),
        )
        .optional()?;
    if taken.is_some() {
        return Err(invalid("alias", "there is an alias with this name").into());
    }
    conn.execute(
        "UPDATE aliases SET name = ?1 WHERE id = ?2",
        params![name, id.0],
    )?;
    Ok(())
}

/// Removes an alias that no rule and no recorded time uses.
pub fn delete_alias(conn: &Connection, id: AliasId) -> Result<()> {
    let used: bool = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM privacy_rules WHERE alias_id = ?1) \
             OR EXISTS (SELECT 1 FROM segments WHERE alias_id = ?1)",
        [id.0],
        |r| r.get(0),
    )?;
    if used {
        return Err(invalid("alias", "rules or recorded time use this alias").into());
    }
    conn.execute("DELETE FROM aliases WHERE id = ?1", [id.0])?;
    Ok(())
}
