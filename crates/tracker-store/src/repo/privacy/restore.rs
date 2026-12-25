//! Gives aliased time back to its site (SPEC §6.3), when its Alias rule is
//! deleted and the user asks for it. The hash of a segment says that it was
//! this rule's address; its title is gone, and so is the page of a site rule.

use rusqlite::{Connection, params};
use tracker_base::model::{AppId, SiteId, UrlId};
use tracker_base::privacy::{Level, MatchType, Rule, Subject};

use super::{privacy_rules, recompute_hidden};
use crate::Result;
use crate::repo::activities::{ActivityKey, activity_id};
use crate::repo::{upsert_site, upsert_url};
use crate::salt::{self, Salt};

/// The host and, of an address rule, the page that a rule's time goes back
/// to; `None` for a title or app rule.
fn target(rule: &Rule) -> Option<(String, Option<String>)> {
    match rule.match_type {
        MatchType::Domain => Some((rule.pattern.trim_start_matches("*.").to_owned(), None)),
        MatchType::Url => {
            // A normalized address: the host is between `://` and the path.
            let (_, rest) = rule.pattern.split_once("://")?;
            let host = rest.split(['/', '?', ':']).next()?;
            Some((host.to_owned(), Some(rule.pattern.clone())))
        }
        MatchType::Title | MatchType::App => None,
    }
}

/// Gives back what `rule`, already deleted, aliased. An address that another
/// Alias or Ignore rule still names stays. Returns the number of segments.
pub(super) fn restore_past(conn: &mut Connection, rule: &Rule, salt: &Salt) -> Result<usize> {
    let (Level::Alias, Some(alias), Some((host, url))) = (rule.level, rule.alias, target(rule))
    else {
        return Ok(0);
    };
    let subject = Subject {
        exe: String::new(),
        title: String::new(),
        host: Some(host.clone()),
        url: url.clone(),
    };
    let tx = conn.transaction()?;
    let still_named = privacy_rules(&tx)?
        .winner(&subject)
        .is_some_and(|r| r.level != Level::Hidden);
    let changed = match rule.address(&subject) {
        Some(address) if !still_named => {
            let hash = salt::hex(&salt.digest(address));
            give_back(&tx, (alias.0, &hash), &host, url.as_deref())?
        }
        _ => 0,
    };
    recompute_hidden(&tx)?;
    tx.commit()?;
    tracing::info!(segments = changed, "aliased time given back");
    Ok(changed)
}

/// The segments of one alias and hash get the site and page.
fn give_back(
    conn: &Connection,
    (alias, hash): (i64, &str),
    host: &str,
    url: Option<&str>,
) -> Result<usize> {
    let apps: Vec<i64> = conn
        .prepare(
            "SELECT DISTINCT app_id FROM segments \
             WHERE alias_id = ?1 AND addr_hash = ?2 AND app_id IS NOT NULL",
        )?
        .query_map(params![alias, hash], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    if apps.is_empty() {
        return Ok(0);
    }
    let site: SiteId = upsert_site(conn, host)?;
    let url: Option<UrlId> = url.map(|u| upsert_url(conn, site, u)).transpose()?;
    let mut changed = 0;
    for app in apps {
        let key = ActivityKey {
            app: AppId(app),
            site: Some(site),
            url,
            title: None,
        };
        let activity = activity_id(conn, key)?;
        changed += conn
            .prepare_cached(
                "UPDATE segments SET alias_id = NULL, addr_hash = NULL, private = 0, \
                     site_id = ?1, url_id = ?2, activity_id = ?3 \
                 WHERE alias_id = ?4 AND addr_hash = ?5 AND app_id = ?6",
            )?
            .execute(params![
                site.0,
                url.map(|u| u.0),
                activity,
                alias,
                hash,
                app
            ])?;
    }
    Ok(changed)
}
