//! The `activities` table (SPEC §5.3.1): each distinct app, site, page and
//! title once. What modules find out about an activity is in their own tables.

use rusqlite::{Connection, OptionalExtension, params};
use tracker_base::model::{AppId, SiteId, TitleId, UrlId};

use crate::Result;

/// What makes an activity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivityKey {
    pub app: AppId,
    pub site: Option<SiteId>,
    pub url: Option<UrlId>,
    pub title: Option<TitleId>,
}

/// The activity with the columns `?1` to `?4`, by the index `activity_key`.
pub(crate) const FIND_SQL: &str = "SELECT id FROM activities \
     WHERE ifnull(app_id,0) = ifnull(?1,0) AND ifnull(site_id,0) = ifnull(?2,0) \
       AND ifnull(url_id,0) = ifnull(?3,0) AND ifnull(title_id,0) = ifnull(?4,0)";

/// The id of `key`, inserted if new.
pub fn activity_id(conn: &Connection, key: ActivityKey) -> Result<i64> {
    let columns = params![
        key.app.0,
        key.site.map(|i| i.0),
        key.url.map(|i| i.0),
        key.title.map(|i| i.0),
    ];
    let known = conn
        .prepare_cached(FIND_SQL)?
        .query_row(columns, |r| r.get(0))
        .optional()?;
    if let Some(id) = known {
        return Ok(id);
    }
    conn.prepare_cached(
        "INSERT INTO activities (app_id, site_id, url_id, title_id) VALUES (?1, ?2, ?3, ?4)",
    )?
    .execute(columns)?;
    Ok(conn.last_insert_rowid())
}

#[cfg(test)]
mod tests {
    use super::super::{count, upsert_app};
    use super::*;
    use crate::open_in_memory;

    #[test]
    fn each_activity_is_stored_once_also_with_missing_parts() {
        let conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, 0).expect("app");
        let bare = ActivityKey {
            app,
            site: None,
            url: None,
            title: None,
        };
        let first = activity_id(&conn, bare).expect("new");
        assert_eq!(activity_id(&conn, bare).expect("again"), first);
        let title = crate::upsert_title(&conn, "main.rs").expect("title");
        let titled = ActivityKey {
            title: Some(title),
            ..bare
        };
        assert_ne!(activity_id(&conn, titled).expect("other"), first);
        assert_eq!(count(&conn, "activities"), 2);
    }
}
