//! Writes: dictionary upserts (SPEC §5).
//!
//! Each upsert returns the row id for a string, inserting it on first sight.
//! Lookups go first so the steady state (string already known) does not write.
//! Statements are prepared through the connection's statement cache.

use rusqlite::{Connection, OptionalExtension, params};

use crate::error::{Error, Result};
use crate::model::{AppId, AppKind, AwayReason, Layer, Segment, SegmentId, SiteId, TitleId, UrlId};

/// Returns the id of the app `exe_name` (stored lowercase), inserting it if new.
///
/// `exe_path` is the last seen full path: it is updated when it changes and a
/// `None` never clears a known path. `now_ms` sets `first_seen_ms` on insert only.
/// A new app gets its kind from the exe name ([`AppKind::for_exe`]); an
/// existing app keeps its kind.
pub fn upsert_app(
    conn: &Connection,
    exe_name: &str,
    exe_path: Option<&str>,
    now_ms: i64,
) -> Result<AppId> {
    let exe_name = exe_name.to_lowercase();
    let existing: Option<(i64, Option<String>)> = conn
        .prepare_cached("SELECT id, exe_path FROM apps WHERE exe_name = ?1")?
        .query_row([&exe_name], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;

    match existing {
        Some((id, known_path)) => {
            if let Some(path) = exe_path
                && known_path.as_deref() != Some(path)
            {
                conn.prepare_cached("UPDATE apps SET exe_path = ?1 WHERE id = ?2")?
                    .execute(params![path, id])?;
            }
            Ok(AppId(id))
        }
        None => {
            conn.prepare_cached(
                "INSERT INTO apps (exe_name, exe_path, kind, first_seen_ms) \
                 VALUES (?1, ?2, ?3, ?4)",
            )?
            .execute(params![
                exe_name,
                exe_path,
                AppKind::for_exe(&exe_name).as_str(),
                now_ms
            ])?;
            Ok(AppId(conn.last_insert_rowid()))
        }
    }
}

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

/// Inserts a segment and returns its row id. `seg.id` is ignored.
pub fn insert_segment(conn: &Connection, seg: &Segment) -> Result<SegmentId> {
    let k = &seg.key;
    conn.prepare_cached(
        "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, title_id, url_id, \
         site_id, alias_id, addr_hash, private, passive_reason, away_reason, category_id, \
         category_manual) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
    )?
    .execute(params![
        seg.start_ms,
        seg.end_ms,
        k.layer.as_str(),
        k.state.as_str(),
        k.app_id.map(|i| i.0),
        k.title_id.map(|i| i.0),
        k.url_id.map(|i| i.0),
        seg.site_id.map(|i| i.0),
        k.alias_id.map(|i| i.0),
        seg.addr_hash,
        k.private,
        seg.passive_reason.0,
        k.away_reason.map(AwayReason::as_str),
        seg.category_id.map(|i| i.0),
        seg.category_manual,
    ])?;
    Ok(SegmentId(conn.last_insert_rowid()))
}

/// Moves the end of a stored segment. Fails if the row does not exist.
pub fn update_segment_end(conn: &Connection, id: SegmentId, end_ms: i64) -> Result<()> {
    let n = conn
        .prepare_cached("UPDATE segments SET end_ms = ?1 WHERE id = ?2")?
        .execute(params![end_ms, id.0])?;
    if n == 1 {
        Ok(())
    } else {
        Err(Error::Invariant(format!("segment {} not found", id.0)))
    }
}

/// Writes a batch of segments in one transaction (SPEC §3.2): a segment with
/// an id has its end updated, one without is inserted. Returns each
/// segment's id in order. On error nothing is written.
pub fn write_segments(conn: &mut Connection, segs: &[Segment]) -> Result<Vec<SegmentId>> {
    let tx = conn.transaction()?;
    let mut ids = Vec::with_capacity(segs.len());
    for seg in segs {
        let id = match seg.id {
            Some(id) => {
                update_segment_end(&tx, id, seg.end_ms)?;
                id
            }
            None => insert_segment(&tx, seg)?,
        };
        ids.push(id);
    }
    tx.commit()?;
    Ok(ids)
}

/// Removes `[from_ms, to_ms)` from the stored segments of `layer`: a segment
/// overlapping the range is trimmed, split in two (the tail is a copy of the
/// row) or deleted when it lies inside it.
pub fn cut_range(conn: &Connection, layer: Layer, from_ms: i64, to_ms: i64) -> Result<()> {
    if to_ms <= from_ms {
        return Ok(());
    }
    let hits: Vec<(i64, i64, i64)> = conn
        .prepare_cached(
            "SELECT id, start_ms, end_ms FROM segments \
             WHERE layer = ?1 AND start_ms < ?3 AND end_ms > ?2",
        )?
        .query_map(params![layer.as_str(), from_ms, to_ms], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?
        .collect::<rusqlite::Result<_>>()?;

    for (id, start, end) in hits {
        if start < from_ms && end > to_ms {
            // Split: copy the row as the tail [to, end), then trim the head.
            conn.prepare_cached(
                "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, title_id, url_id, \
                 site_id, alias_id, addr_hash, private, passive_reason, away_reason, \
                 category_id, category_manual) \
                 SELECT ?1, end_ms, layer, state, app_id, title_id, url_id, site_id, alias_id, \
                 addr_hash, private, passive_reason, away_reason, category_id, category_manual \
                 FROM segments WHERE id = ?2",
            )?
            .execute(params![to_ms, id])?;
            update_segment_end(conn, SegmentId(id), from_ms)?;
        } else if start < from_ms {
            update_segment_end(conn, SegmentId(id), from_ms)?;
        } else if end > to_ms {
            conn.prepare_cached("UPDATE segments SET start_ms = ?1 WHERE id = ?2")?
                .execute(params![to_ms, id])?;
        } else {
            conn.prepare_cached("DELETE FROM segments WHERE id = ?1")?
                .execute([id])?;
        }
    }
    Ok(())
}

/// The retroactive rewrite (SPEC §4.3), in one transaction: for each of
/// `segs` (non-overlapping, one layer each), cuts its range out of the stored
/// segments of its layer and inserts it. Returns the new ids in order.
pub fn replace_segments(conn: &mut Connection, segs: &[Segment]) -> Result<Vec<SegmentId>> {
    let tx = conn.transaction()?;
    let mut ids = Vec::with_capacity(segs.len());
    for seg in segs {
        cut_range(&tx, seg.key.layer, seg.start_ms, seg.end_ms)?;
        ids.push(insert_segment(&tx, seg)?);
    }
    tx.commit()?;
    Ok(ids)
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
    use super::*;
    use crate::db::schema::open_in_memory;

    const T0: i64 = 1_765_000_000_000;

    fn count(conn: &Connection, table: &str) -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .expect("count")
    }

    #[test]
    fn upserting_the_same_exe_twice_returns_the_same_id() {
        let conn = open_in_memory().expect("open");
        let a = upsert_app(&conn, "chrome.exe", Some(r"C:\a\chrome.exe"), T0).expect("first");
        let b = upsert_app(&conn, "chrome.exe", Some(r"C:\a\chrome.exe"), T0 + 5).expect("again");
        assert_eq!(a, b);
        assert_eq!(count(&conn, "apps"), 1);
        let c = upsert_app(&conn, "code.exe", None, T0).expect("other");
        assert_ne!(a, c);
    }

    #[test]
    fn new_apps_get_their_kind_from_the_exe_name() {
        let conn = open_in_memory().expect("open");
        let kind = |id: AppId| -> String {
            conn.query_row("SELECT kind FROM apps WHERE id = ?1", [id.0], |r| r.get(0))
                .expect("kind")
        };
        let edge = upsert_app(&conn, "MSEdge.exe", None, T0).expect("edge");
        let code = upsert_app(&conn, "code.exe", None, T0).expect("code");
        assert_eq!(kind(edge), "browser");
        assert_eq!(kind(code), "app");
        // A kind set later (by the user or categories) survives re-sightings.
        conn.execute("UPDATE apps SET kind = 'game' WHERE id = ?1", [code.0])
            .expect("set kind");
        upsert_app(&conn, "code.exe", Some(r"C:\code.exe"), T0 + 1).expect("again");
        assert_eq!(kind(code), "game");
    }

    #[test]
    fn exe_name_is_case_insensitive_and_stored_lowercase() {
        let conn = open_in_memory().expect("open");
        let a = upsert_app(&conn, "Chrome.EXE", None, T0).expect("first");
        let b = upsert_app(&conn, "chrome.exe", None, T0).expect("second");
        assert_eq!(a, b);
        let name: String = conn
            .query_row("SELECT exe_name FROM apps WHERE id = ?1", [a.0], |r| {
                r.get(0)
            })
            .expect("name");
        assert_eq!(name, "chrome.exe");
    }

    #[test]
    fn app_path_tracks_last_seen_and_first_seen_is_kept() {
        let conn = open_in_memory().expect("open");
        let id = upsert_app(&conn, "game.exe", None, T0).expect("insert");
        upsert_app(&conn, "game.exe", Some(r"D:\old\game.exe"), T0 + 1).expect("set path");
        upsert_app(&conn, "game.exe", Some(r"E:\new\game.exe"), T0 + 2).expect("move");
        upsert_app(&conn, "game.exe", None, T0 + 3).expect("no path");
        let (path, first_seen): (Option<String>, i64) = conn
            .query_row(
                "SELECT exe_path, first_seen_ms FROM apps WHERE id = ?1",
                [id.0],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .expect("row");
        assert_eq!(path.as_deref(), Some(r"E:\new\game.exe"));
        assert_eq!(first_seen, T0);
    }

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
    fn segment_insert_and_end_update_round_trip() {
        use crate::model::{Layer, SampleKey, State};
        let conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, T0).expect("app");
        let key = SampleKey {
            layer: Layer::Main,
            state: State::Afk,
            app_id: Some(app),
            title_id: None,
            url_id: None,
            alias_id: None,
            private: false,
            away_reason: None,
        };
        let seg = Segment::new(T0, T0 + 1000, key).expect("segment");
        let id = insert_segment(&conn, &seg).expect("insert");
        update_segment_end(&conn, id, T0 + 5000).expect("update");
        let row: (i64, i64, String, String, Option<i64>, Option<String>) = conn
            .query_row(
                "SELECT start_ms, end_ms, layer, state, app_id, away_reason FROM segments \
                 WHERE id = ?1",
                [id.0],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                },
            )
            .expect("row");
        assert_eq!(
            row,
            (
                T0,
                T0 + 5000,
                "main".into(),
                "afk".into(),
                Some(app.0),
                None
            )
        );
        assert!(update_segment_end(&conn, SegmentId(id.0 + 1), T0).is_err());
        assert!(
            update_segment_end(&conn, id, T0 - 1).is_err(),
            "end < start"
        );
    }

    fn main_key(app: AppId, state: crate::model::State) -> crate::model::SampleKey {
        crate::model::SampleKey {
            layer: Layer::Main,
            state,
            app_id: Some(app),
            title_id: None,
            url_id: None,
            alias_id: None,
            private: false,
            away_reason: None,
        }
    }

    /// (start, end, layer, state, app) relative to T0, ordered by start.
    fn spans(conn: &Connection) -> Vec<(i64, i64, String, String, Option<i64>)> {
        let mut stmt = conn
            .prepare(
                "SELECT start_ms - ?1, end_ms - ?1, layer, state, app_id FROM segments \
                 ORDER BY layer, start_ms",
            )
            .expect("prepare");
        stmt.query_map([T0], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
        })
        .expect("query")
        .collect::<rusqlite::Result<_>>()
        .expect("rows")
    }

    #[test]
    fn cut_range_trims_splits_and_deletes() {
        use crate::model::State;
        let conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, T0).expect("app");
        let k = main_key(app, State::Active);
        for (s, e) in [(0, 100), (100, 200), (200, 300), (300, 400)] {
            insert_segment(&conn, &Segment::new(T0 + s, T0 + e, k).expect("seg")).expect("ins");
        }
        let mut bg = Segment::new(T0 + 150, T0 + 160, k).expect("bg");
        bg.key.layer = Layer::BgAudio;
        insert_segment(&conn, &bg).expect("bg");

        // [50, 120): trims the first's end and the second's start.
        cut_range(&conn, Layer::Main, T0 + 50, T0 + 120).expect("cut");
        // [210, 290): splits the third.
        cut_range(&conn, Layer::Main, T0 + 210, T0 + 290).expect("split");
        // [300, 400): deletes the fourth exactly.
        cut_range(&conn, Layer::Main, T0 + 300, T0 + 400).expect("delete");
        // Empty range: no-op.
        cut_range(&conn, Layer::Main, T0 + 10, T0 + 10).expect("empty");

        let a = Some(app.0);
        assert_eq!(
            spans(&conn),
            [
                (150, 160, "bg_audio".into(), "active".into(), a),
                (0, 50, "main".into(), "active".into(), a),
                (120, 200, "main".into(), "active".into(), a),
                (200, 210, "main".into(), "active".into(), a),
                (290, 300, "main".into(), "active".into(), a),
            ],
            "other layers are untouched; the split tail keeps the row's columns"
        );
    }

    #[test]
    fn replace_segments_cuts_then_inserts_atomically() {
        use crate::model::State;
        let mut conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, T0).expect("app");
        let other = upsert_app(&conn, "popup.exe", None, T0).expect("app");
        insert_segment(
            &conn,
            &Segment::new(T0, T0 + 60, main_key(app, State::Active)).expect("seg"),
        )
        .expect("ins");
        insert_segment(
            &conn,
            &Segment::new(T0 + 60, T0 + 100, main_key(other, State::Active)).expect("seg"),
        )
        .expect("ins");

        let runs = [
            Segment::new(T0 + 10, T0 + 60, main_key(app, State::Afk)).expect("run"),
            Segment::new(T0 + 60, T0 + 100, main_key(other, State::Afk)).expect("run"),
        ];
        let ids = replace_segments(&mut conn, &runs).expect("replace");
        assert_eq!(ids.len(), 2);
        assert_eq!(
            spans(&conn),
            [
                (0, 10, "main".into(), "active".into(), Some(app.0)),
                (10, 60, "main".into(), "afk".into(), Some(app.0)),
                (60, 100, "main".into(), "afk".into(), Some(other.0)),
            ]
        );

        // A failing insert rolls the whole rewrite back.
        let mut bad =
            Segment::new(T0 + 20, T0 + 30, main_key(AppId(999), State::Afk)).expect("bad");
        bad.key.title_id = Some(TitleId(999));
        let before = spans(&conn);
        assert!(replace_segments(&mut conn, &[runs[0].clone(), bad]).is_err());
        assert_eq!(spans(&conn), before);
    }

    #[test]
    fn write_segments_inserts_and_updates_in_one_transaction() {
        use crate::model::State;
        let mut conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, T0).expect("app");
        let k = main_key(app, State::Active);
        let mut stored = Segment::new(T0, T0 + 10, k).expect("seg");
        stored.id = Some(insert_segment(&conn, &stored).expect("ins"));

        stored.end_ms = T0 + 50;
        let fresh = Segment::new(T0 + 50, T0 + 80, k).expect("seg");
        let ids = write_segments(&mut conn, &[stored.clone(), fresh]).expect("write");
        assert_eq!(ids.len(), 2);
        assert_eq!(
            ids[0],
            stored.id.expect("id"),
            "an existing row keeps its id"
        );
        let a = Some(app.0);
        let expected = [
            (0, 50, "main".into(), "active".into(), a),
            (50, 80, "main".into(), "active".into(), a),
        ];
        assert_eq!(spans(&conn), expected);

        // A failing row rolls the whole batch back.
        stored.end_ms = T0 + 60;
        let mut missing = Segment::new(T0 + 80, T0 + 90, k).expect("seg");
        missing.id = Some(SegmentId(999));
        assert!(write_segments(&mut conn, &[stored, missing]).is_err());
        assert_eq!(spans(&conn), expected);
    }

    #[test]
    fn url_requires_an_existing_site() {
        let conn = open_in_memory().expect("open");
        assert!(upsert_url(&conn, SiteId(42), "https://example.com/").is_err());
    }
}
