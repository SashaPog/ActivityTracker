//! The genre of a stored address (SPEC §7.6).

use rusqlite::{Connection, params};
use tracker_base::model::UrlId;

use crate::Result;

/// Stores `genre` for `url`. A new or changed one makes the categories
/// resolve the activities of that address again.
pub fn set_url_genre(conn: &Connection, url: UrlId, genre: &str) -> Result<()> {
    conn.prepare_cached("INSERT OR IGNORE INTO genres (name) VALUES (?1)")?
        .execute([genre])?;
    let changed = conn
        .prepare_cached(
            "UPDATE urls SET genre_id = g.id FROM (SELECT id FROM genres WHERE name = ?2) g \
             WHERE urls.id = ?1 AND urls.genre_id IS NOT g.id",
        )?
        .execute(params![url.0, genre])?;
    if changed > 0 {
        conn.prepare_cached(
            "DELETE FROM activity_categories WHERE activity_id IN \
                 (SELECT id FROM activities WHERE url_id = ?1)",
        )?
        .execute([url.0])?;
    }
    Ok(())
}
