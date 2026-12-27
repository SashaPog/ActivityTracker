//! The block and allow lists of passive time and of the background (SPEC
//! §3.3, §4.2). Each part has both lists and at most one of them works.

use rusqlite::{Connection, OptionalExtension, params};
use tracker_base::model::{AppId, CountList, CountPart, SiteId};

use crate::Result;

/// The `settings` key that names the list of `part` that works.
fn key(part: CountPart) -> &'static str {
    match part {
        CountPart::Passive => "counts.passive.list",
        CountPart::Background => "counts.background.list",
    }
}

/// The list of `part` that works; `None`: everything goes by the rules.
pub fn working_list(conn: &Connection, part: CountPart) -> Result<Option<CountList>> {
    let value: Option<String> = conn
        .prepare_cached("SELECT value FROM settings WHERE key = ?1")?
        .query_row([key(part)], |r| r.get(0))
        .optional()?;
    Ok(value.and_then(|v| CountList::parse(&v).ok()))
}

/// Turns `list` on, and with it the other off; `None` turns both off.
pub fn set_working_list(conn: &Connection, part: CountPart, list: Option<CountList>) -> Result<()> {
    match list {
        Some(list) => conn.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) \
             ON CONFLICT (key) DO UPDATE SET value = excluded.value",
            params![key(part), list.as_str()],
        )?,
        None => conn.execute("DELETE FROM settings WHERE key = ?1", [key(part)])?,
    };
    Ok(())
}

/// The `settings` key that says a background list hides past time too. The
/// statistics read it (`tracker_stats`, `counted`).
fn hide_key(list: CountList) -> String {
    format!("counts.background.{}.hide_past", list.as_str())
}

/// Whether the background list also hides the past time it keeps out.
pub fn hides_past(conn: &Connection, list: CountList) -> Result<bool> {
    let found = conn
        .prepare_cached("SELECT 1 FROM settings WHERE key = ?1")?
        .exists([hide_key(list)])?;
    Ok(found)
}

pub fn set_hides_past(conn: &Connection, list: CountList, on: bool) -> Result<()> {
    if on {
        conn.execute(
            "INSERT OR IGNORE INTO settings (key, value) VALUES (?1, '1')",
            [hide_key(list)],
        )?;
    } else {
        conn.execute("DELETE FROM settings WHERE key = ?1", [hide_key(list)])?;
    }
    Ok(())
}

/// What a list holds: an app, or a site of the browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Listed {
    App(AppId),
    Site(SiteId),
}

impl Listed {
    fn ids(self) -> (Option<i64>, Option<i64>) {
        match self {
            Listed::App(id) => (Some(id.0), None),
            Listed::Site(id) => (None, Some(id.0)),
        }
    }
}

/// What a list holds, in the order it was added.
pub fn listed(conn: &Connection, part: CountPart, list: CountList) -> Result<Vec<Listed>> {
    let mut stmt = conn.prepare_cached(
        "SELECT app_id, site_id FROM count_lists WHERE part = ?1 AND list = ?2 ORDER BY rowid",
    )?;
    let rows = stmt.query_map(params![part.as_str(), list.as_str()], |r| {
        let app: Option<i64> = r.get(0)?;
        match app {
            Some(id) => Ok(Listed::App(AppId(id))),
            None => Ok(Listed::Site(SiteId(r.get(1)?))),
        }
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The domain of a stored site.
pub fn site_domain(conn: &Connection, site: SiteId) -> Result<String> {
    Ok(conn
        .prepare_cached("SELECT domain FROM sites WHERE id = ?1")?
        .query_row([site.0], |r| r.get(0))?)
}

/// Puts `entry` into a list; once is enough.
pub fn add_listed(
    conn: &Connection,
    part: CountPart,
    list: CountList,
    entry: Listed,
) -> Result<()> {
    let (app, site) = entry.ids();
    conn.execute(
        "INSERT OR IGNORE INTO count_lists (part, list, app_id, site_id) VALUES (?1, ?2, ?3, ?4)",
        params![part.as_str(), list.as_str(), app, site],
    )?;
    Ok(())
}

pub fn remove_listed(
    conn: &Connection,
    part: CountPart,
    list: CountList,
    entry: Listed,
) -> Result<()> {
    let (app, site) = entry.ids();
    conn.execute(
        "DELETE FROM count_lists WHERE part = ?1 AND list = ?2 \
         AND app_id IS ?3 AND site_id IS ?4",
        params![part.as_str(), list.as_str(), app, site],
    )?;
    Ok(())
}

/// Whether the lists of `part` let the app, and the site it shows, count. A
/// list names either; with no list working everything counts. What is not
/// stored is in no list.
pub fn may_count(
    conn: &Connection,
    part: CountPart,
    app: Option<AppId>,
    site: Option<SiteId>,
) -> Result<bool> {
    let Some(list) = working_list(conn, part)? else {
        return Ok(true);
    };
    let listed: bool = conn
        .prepare_cached(
            "SELECT EXISTS (SELECT 1 FROM count_lists \
             WHERE part = ?1 AND list = ?2 AND (app_id = ?3 OR site_id = ?4))",
        )?
        .query_row(
            params![
                part.as_str(),
                list.as_str(),
                app.map(|a| a.0),
                site.map(|s| s.0)
            ],
            |r| r.get(0),
        )?;
    Ok(listed == (list == CountList::Allow))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{open_in_memory, repo};

    #[test]
    fn a_list_counts_only_while_it_works() {
        let conn = open_in_memory().expect("db");
        let app = repo::upsert_app(&conn, "player.exe", None, 0).expect("app");
        let other = repo::upsert_app(&conn, "editor.exe", None, 0).expect("app");
        let part = CountPart::Background;
        add_listed(&conn, part, CountList::Block, Listed::App(app)).expect("add");
        let may = |id| may_count(&conn, part, Some(id), None).expect("may");
        assert!(may(app), "the list is off");

        set_working_list(&conn, part, Some(CountList::Block)).expect("on");
        assert!(!may(app) && may(other));
        assert!(may_count(&conn, CountPart::Passive, Some(app), None).expect("may"));

        let site = repo::upsert_site(&conn, "example.com").expect("site");
        add_listed(&conn, part, CountList::Block, Listed::Site(site)).expect("add");
        assert_eq!(
            listed(&conn, part, CountList::Block).expect("listed"),
            [Listed::App(app), Listed::Site(site)]
        );
        assert_eq!(site_domain(&conn, site).expect("domain"), "example.com");

        add_listed(&conn, part, CountList::Allow, Listed::App(other)).expect("add");
        set_working_list(&conn, part, Some(CountList::Allow)).expect("on");
        assert!(!may(app) && may(other));

        remove_listed(&conn, part, CountList::Allow, Listed::App(other)).expect("remove");
        assert!(!may(other));
        set_working_list(&conn, part, None).expect("off");
        assert!(may(app) && may(other));
    }
}
