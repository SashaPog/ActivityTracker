//! The real names behind aliased time (SPEC §6.3). Nothing but the deletion
//! of their rule reads them, and they are never logged.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension, Row, params};
use tracker_base::model::{AppId, KeptId, RuleId};
use tracker_base::privacy::{KeptName, Level, Rule, Rules, Subject};
use tracker_base::web::url::BROWSER_SITE;

use super::convert::purge_names;
use super::privacy_rules;
use crate::Result;
use crate::repo::activities::{ActivityKey, activity_id};
use crate::repo::{set_display_name_if_missing, upsert_app, upsert_site, upsert_title, upsert_url};

/// The id of `name` under `rule`, inserted if new. `None` if the rule is gone.
pub fn kept_id(conn: &Connection, rule: RuleId, name: &KeptName) -> Result<Option<KeptId>> {
    conn.prepare_cached(
        "INSERT OR IGNORE INTO kept_names \
             (rule_id, exe_name, exe_path, description, title, site, url, private) \
         SELECT id, ?2, ?3, ?4, ?5, ?6, ?7, ?8 FROM privacy_rules WHERE id = ?1",
    )?
    .execute(params![
        rule.0,
        name.exe_name,
        name.exe_path,
        name.description,
        name.title,
        name.site,
        name.url,
        name.private
    ])?;
    let id = conn
        .prepare_cached(
            "SELECT id FROM kept_names WHERE rule_id = ?1 AND exe_name = ?2 AND title = ?3 \
             AND site = ?4 AND url = ?5 AND private = ?6 \
             AND EXISTS (SELECT 1 FROM privacy_rules WHERE id = ?1)",
        )?
        .query_row(
            params![
                rule.0,
                name.exe_name,
                name.title,
                name.site,
                name.url,
                name.private
            ],
            |r| r.get(0),
        )
        .optional()?;
    Ok(id.map(KeptId))
}

fn name_of(r: &Row<'_>) -> rusqlite::Result<KeptName> {
    Ok(KeptName {
        exe_name: r.get("exe_name")?,
        exe_path: r.get("exe_path")?,
        description: r.get("description")?,
        title: r.get("title")?,
        site: r.get("site")?,
        url: r.get("url")?,
        private: r.get("private")?,
    })
}

/// Keeps the names that `from_and_where` selects for `rule` and ties the
/// segments of the same `WHERE` to them.
fn keep(conn: &Connection, rule: RuleId, select: &str, mark: &str, of: &[i64]) -> Result<()> {
    let names: Vec<(i64, KeptName)> = conn
        .prepare_cached(select)?
        .query_map(rusqlite::params_from_iter(of), |r| {
            Ok((r.get("row")?, name_of(r)?))
        })?
        .collect::<rusqlite::Result<_>>()?;
    for (row, name) in names {
        if let Some(id) = kept_id(conn, rule, &name)? {
            conn.prepare_cached(mark)?.execute([id.0, row])?;
        }
    }
    Ok(())
}

/// Before the segments of one activity are converted: their names are kept.
pub(super) fn keep_activity(conn: &Connection, rule: RuleId, activity: i64) -> Result<()> {
    keep(
        conn,
        rule,
        "SELECT v.id AS row, a.exe_name, ifnull(a.exe_path, '') AS exe_path, \
                ifnull(a.display_name, '') AS description, ifnull(t.text, '') AS title, \
                ifnull(s.domain, '') AS site, ifnull(u.url, '') AS url, 0 AS private \
         FROM activities v \
         JOIN apps a ON a.id = v.app_id \
         LEFT JOIN titles t ON t.id = v.title_id \
         LEFT JOIN sites s ON s.id = v.site_id \
         LEFT JOIN urls u ON u.id = v.url_id \
         WHERE v.id = ?1",
        "UPDATE segments SET kept_id = ?1 WHERE activity_id = ?2",
        &[activity],
    )
}

/// The same for the incognito time of an app, which holds only the app.
pub(super) fn keep_incognito(conn: &Connection, rule: RuleId, exe: &str) -> Result<()> {
    let app: Option<i64> = conn
        .query_row("SELECT id FROM apps WHERE exe_name = ?1", [exe], |r| {
            r.get(0)
        })
        .optional()?;
    let Some(app) = app else {
        return Ok(());
    };
    keep(
        conn,
        rule,
        "SELECT id AS row, exe_name, ifnull(exe_path, '') AS exe_path, \
                ifnull(display_name, '') AS description, '' AS title, '' AS site, '' AS url, \
                1 AS private \
         FROM apps WHERE id = ?1",
        "UPDATE segments SET kept_id = ?1 WHERE private AND app_id = ?2",
        &[app],
    )
}

struct Kept {
    id: i64,
    rule: i64,
    name: KeptName,
}

fn all_kept(conn: &Connection) -> Result<Vec<Kept>> {
    let rows = conn
        .prepare("SELECT * FROM kept_names")?
        .query_map([], |r| {
            Ok(Kept {
                id: r.get("id")?,
                rule: r.get("rule_id")?,
                name: name_of(r)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// The rule that now says what becomes of `name`, if one aliases or ignores it.
fn still_named<'a>(rules: &'a Rules, name: &KeptName) -> Option<&'a Rule> {
    let subject = Subject {
        exe: name.exe_name.clone(),
        title: name.title.clone(),
        host: Some(name.site.clone()).filter(|s| !s.is_empty() && s != BROWSER_SITE),
        url: Some(name.url.clone()).filter(|u| !u.is_empty()),
    };
    rules.winner(&subject).filter(|r| r.level != Level::Hidden)
}

/// The names go for good; their time stays as it is.
fn forget(conn: &Connection, id: i64) -> Result<()> {
    conn.prepare_cached("UPDATE segments SET kept_id = NULL WHERE kept_id = ?1")?
        .execute([id])?;
    conn.prepare_cached("DELETE FROM kept_names WHERE id = ?1")?
        .execute([id])?;
    Ok(())
}

/// Everything kept goes, for good ("Reset PIN").
pub(super) fn forget_all(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "UPDATE segments SET kept_id = NULL WHERE kept_id IS NOT NULL; \
         DELETE FROM kept_names;",
    )?;
    Ok(())
}

/// What an earlier rule of this id left behind goes: ids are used again.
pub(super) fn forget_rule(conn: &Connection, rule: RuleId) -> Result<()> {
    for kept in all_kept(conn)?.iter().filter(|k| k.rule == rule.0) {
        forget(conn, kept.id)?;
    }
    Ok(())
}

/// "Apply to past data" of a rule that keeps nothing reaches kept names too.
pub(super) fn forget_covered(
    conn: &Connection,
    rules: &Rules,
    chosen: &HashSet<RuleId>,
) -> Result<()> {
    for kept in all_kept(conn)? {
        let drops = still_named(rules, &kept.name)
            .is_some_and(|r| chosen.contains(&r.id) && r.keep_name != Some(true));
        if drops {
            forget(conn, kept.id)?;
        }
    }
    Ok(())
}

/// The kept segments get their names back.
fn give_back(conn: &Connection, id: i64, name: &KeptName) -> Result<usize> {
    let app: AppId = upsert_app(
        conn,
        &name.exe_name,
        Some(name.exe_path.as_str()).filter(|p| !p.is_empty()),
        0,
    )?;
    if !name.description.is_empty() {
        set_display_name_if_missing(conn, app, &name.description)?;
    }
    let site = match name.site.as_str() {
        "" => None,
        site => Some(upsert_site(conn, site)?),
    };
    let url = match (site, name.url.as_str()) {
        (Some(site), url) if !url.is_empty() => Some(upsert_url(conn, site, url)?),
        _ => None,
    };
    let title = match name.title.as_str() {
        "" => None,
        title => Some(upsert_title(conn, title)?),
    };
    let key = ActivityKey {
        app,
        site,
        url,
        title,
    };
    // Private time is no activity (SPEC §5.3.1).
    let activity = if name.private {
        None
    } else {
        Some(activity_id(conn, key)?)
    };
    let changed = conn
        .prepare_cached(
            "UPDATE segments SET alias_id = NULL, addr_hash = NULL, private = ?1, app_id = ?2, \
                 site_id = ?3, url_id = ?4, title_id = ?5, activity_id = ?6, kept_id = NULL \
             WHERE kept_id = ?7",
        )?
        .execute(params![
            name.private,
            app.0,
            site.map(|i| i.0),
            url.map(|i| i.0),
            title.map(|i| i.0),
            activity,
            id
        ])?;
    conn.prepare_cached("DELETE FROM kept_names WHERE id = ?1")?
        .execute([id])?;
    Ok(changed)
}

/// Kept names that another keeping Alias rule covers wait for that rule now.
fn hand_over(conn: &Connection, kept: &Kept, to: RuleId) -> Result<()> {
    if let Some(new) = kept_id(conn, to, &kept.name)? {
        conn.prepare_cached("UPDATE segments SET kept_id = ?1 WHERE kept_id = ?2")?
            .execute([new.0, kept.id])?;
    }
    forget(conn, kept.id)
}

/// The names kept for `rule`, already deleted, come back. What another rule
/// now aliases or ignores stays under the alias. Returns the segments changed.
pub(super) fn restore_kept(conn: &mut Connection, rule: RuleId) -> Result<usize> {
    purge_names(conn, |tx| {
        let rules = privacy_rules(tx)?;
        let mut changed = 0;
        for kept in all_kept(tx)?.iter().filter(|k| k.rule == rule.0) {
            match still_named(&rules, &kept.name) {
                None => changed += give_back(tx, kept.id, &kept.name)?,
                Some(r) if r.keep_name == Some(true) => hand_over(tx, kept, r.id)?,
                Some(_) => forget(tx, kept.id)?,
            }
        }
        Ok((changed, HashSet::new()))
    })
}
