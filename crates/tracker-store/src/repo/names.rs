//! Titles, sites and URLs: each text once.

use rusqlite::{Connection, OptionalExtension, params};
use tracker_base::model::{SiteId, TitleId, UrlId};

use crate::Result;

/// Returns the id of a window title, inserting it if new.
pub fn upsert_title(conn: &Connection, text: &str) -> Result<TitleId> {
    upsert_text(
        conn,
        "SELECT id FROM titles WHERE text = ?1",
        "INSERT INTO titles (text) VALUES (?1)",
        text,
    )
    .map(TitleId)
}

/// Returns the id of a site (`domain`: lowercase host without `www.`), inserting it if new.
pub fn upsert_site(conn: &Connection, domain: &str) -> Result<SiteId> {
    upsert_text(
        conn,
        "SELECT id FROM sites WHERE domain = ?1",
        "INSERT INTO sites (domain) VALUES (?1)",
        domain,
    )
    .map(SiteId)
}

/// Returns the id of a normalized URL (SPEC §5.1) on `site_id`, inserting it if new.
///
/// The site is derived from the URL, so an existing row keeps its `site_id`.
pub fn upsert_url(conn: &Connection, site_id: SiteId, url: &str) -> Result<UrlId> {
    let existing: Option<i64> = conn
        .prepare_cached("SELECT id FROM urls WHERE url = ?1")?
        .query_row([url], |r| r.get(0))
        .optional()?;
    if let Some(id) = existing {
        return Ok(UrlId(id));
    }
    conn.prepare_cached("INSERT INTO urls (site_id, url) VALUES (?1, ?2)")?
        .execute(params![site_id.0, url])?;
    Ok(UrlId(conn.last_insert_rowid()))
}

fn upsert_text(conn: &Connection, select: &str, insert: &str, value: &str) -> Result<i64> {
    let existing: Option<i64> = conn
        .prepare_cached(select)?
        .query_row([value], |r| r.get(0))
        .optional()?;
    if let Some(id) = existing {
        return Ok(id);
    }
    conn.prepare_cached(insert)?.execute([value])?;
    Ok(conn.last_insert_rowid())
}

#[cfg(test)]
mod tests {
    use super::super::count;
    use super::*;
    use crate::open_in_memory;

    #[test]
    fn titles_are_deduplicated() {
        let conn = open_in_memory().expect("open");
        let a = upsert_title(&conn, "README.md - Code").expect("a");
        let b = upsert_title(&conn, "README.md - Code").expect("b");
        let c = upsert_title(&conn, "readme.md - Code").expect("c");
        assert_eq!(a, b);
        assert_ne!(a, c, "titles are case-sensitive");
        assert_eq!(count(&conn, "titles"), 2);
    }

    #[test]
    fn sites_and_urls_are_deduplicated() {
        let conn = open_in_memory().expect("open");
        let yt = upsert_site(&conn, "youtube.com").expect("site");
        assert_eq!(upsert_site(&conn, "youtube.com").expect("site again"), yt);
        let u1 = upsert_url(&conn, yt, "https://youtube.com/watch?v=abc").expect("url");
        let u2 = upsert_url(&conn, yt, "https://youtube.com/watch?v=abc").expect("url again");
        let u3 = upsert_url(&conn, yt, "https://youtube.com/watch?v=def").expect("other url");
        assert_eq!(u1, u2);
        assert_ne!(u1, u3);
        assert_eq!(count(&conn, "sites"), 1);
        assert_eq!(count(&conn, "urls"), 2);
    }

    #[test]
    fn url_requires_an_existing_site() {
        let conn = open_in_memory().expect("open");
        assert!(upsert_url(&conn, SiteId(42), "https://example.com/").is_err());
    }
}
