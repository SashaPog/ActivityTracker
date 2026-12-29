//! The `segments` table: insert, extend, rewrite.

use rusqlite::{Connection, params};
use tracker_base::Error;
use tracker_base::model::{AwayReason, Layer, Segment, SegmentId};

use super::activities::{ActivityKey, activity_id};
use crate::{Result, salt};

/// Inserts a segment and returns its row id. `seg.id` is ignored.
pub fn insert_segment(conn: &Connection, seg: &Segment) -> Result<SegmentId> {
    let k = &seg.key;
    let activity = activity_of(conn, seg)?;
    conn.prepare_cached(
        "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, title_id, url_id, \
         site_id, alias_id, addr_hash, private, passive_reason, away_reason, category_id, \
         category_manual, activity_id, kept_id) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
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
        k.addr_hash.map(|h| salt::hex(&h.0)),
        k.private,
        seg.passive_reason.0,
        k.away_reason.map(AwayReason::as_str),
        seg.category_id.map(|i| i.0),
        seg.category_manual,
        activity,
        k.kept_id.map(|i| i.0),
    ])?;
    Ok(SegmentId(conn.last_insert_rowid()))
}

/// The activity of a segment that stores names: none for alias, private and
/// desktop time.
fn activity_of(conn: &Connection, seg: &Segment) -> Result<Option<i64>> {
    let k = &seg.key;
    let Some(app) = k.app_id.filter(|_| k.alias_id.is_none() && !k.private) else {
        return Ok(None);
    };
    let key = ActivityKey {
        app,
        site: seg.site_id,
        url: k.url_id,
        title: k.title_id,
    };
    activity_id(conn, key).map(Some)
}

/// Stores the grown end of a segment and the passive reasons seen by then.
fn update_grown_segment(conn: &Connection, id: SegmentId, seg: &Segment) -> Result<()> {
    let n = conn
        .prepare_cached("UPDATE segments SET end_ms = ?1, passive_reason = ?2 WHERE id = ?3")?
        .execute(params![seg.end_ms, seg.passive_reason.0, id.0])?;
    if n == 1 {
        Ok(())
    } else {
        Err(Error::Invariant(format!("segment {} not found", id.0)).into())
    }
}

/// Moves the end of a stored segment. Fails if the row does not exist.
pub fn update_segment_end(conn: &Connection, id: SegmentId, end_ms: i64) -> Result<()> {
    let n = conn
        .prepare_cached("UPDATE segments SET end_ms = ?1 WHERE id = ?2")?
        .execute(params![end_ms, id.0])?;
    if n == 1 {
        Ok(())
    } else {
        Err(Error::Invariant(format!("segment {} not found", id.0)).into())
    }
}

/// Writes a batch of segments in one transaction (SPEC §3.2): a segment with
/// an id has its end and passive reasons updated, one without is inserted. Returns each
/// segment's id in order. On error nothing is written.
pub fn write_segments(conn: &mut Connection, segs: &[Segment]) -> Result<Vec<SegmentId>> {
    let tx = conn.transaction()?;
    let mut ids = Vec::with_capacity(segs.len());
    for seg in segs {
        let id = match seg.id {
            Some(id) => {
                update_grown_segment(&tx, id, seg)?;
                id
            }
            None => insert_segment(&tx, seg)?,
        };
        ids.push(id);
    }
    tx.commit()?;
    Ok(ids)
}

/// Moves the segments that start at `from_ms` or later `by_ms` earlier.
pub fn move_segments_back(conn: &Connection, from_ms: i64, by_ms: i64) -> Result<()> {
    conn.execute(
        "UPDATE segments SET start_ms = start_ms - ?2, end_ms = end_ms - ?2 WHERE start_ms >= ?1",
        params![from_ms, by_ms],
    )?;
    Ok(())
}

/// The end of the last `main` segment, `None` without one.
pub fn stored_end_ms(conn: &Connection) -> Result<Option<i64>> {
    let end = conn.query_row(
        "SELECT max(end_ms) FROM segments INDEXED BY seg_layer_end WHERE layer = ?1",
        [Layer::Main.as_str()],
        |r| r.get(0),
    )?;
    Ok(end)
}

/// Removes the time from `t_ms` on, on every layer, in one transaction.
pub fn cut_after(conn: &mut Connection, t_ms: i64) -> Result<()> {
    let tx = conn.transaction()?;
    for layer in [Layer::Main, Layer::BgWatch, Layer::BgAudio] {
        cut_range(&tx, layer, t_ms, i64::MAX)?;
    }
    tx.commit()?;
    Ok(())
}

/// The rows of a layer (`?1`) overlapping `[?2, ?3)`.
pub const OVERLAPPING_SQL: &str = "SELECT id, start_ms, end_ms \
     FROM segments INDEXED BY seg_layer_end \
     WHERE layer = ?1 AND start_ms < ?3 AND end_ms > ?2";

/// Removes `[from_ms, to_ms)` from the stored segments of `layer`: a segment
/// overlapping the range is trimmed, split in two (the tail is a copy of the
/// row) or deleted when it lies inside it.
pub fn cut_range(conn: &Connection, layer: Layer, from_ms: i64, to_ms: i64) -> Result<()> {
    if to_ms <= from_ms {
        return Ok(());
    }
    let hits: Vec<(i64, i64, i64)> = conn
        .prepare_cached(OVERLAPPING_SQL)?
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
                 category_id, category_manual, activity_id, kept_id) \
                 SELECT ?1, end_ms, layer, state, app_id, title_id, url_id, site_id, alias_id, \
                 addr_hash, private, passive_reason, away_reason, category_id, category_manual, \
                 activity_id, kept_id FROM segments WHERE id = ?2",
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

#[cfg(test)]
mod tests {
    use tracker_base::model::{AppId, TitleId};

    use super::super::upsert_app;
    use super::*;
    use crate::open_in_memory;

    const T0: i64 = 1_765_000_000_000;

    #[test]
    fn segment_insert_and_end_update_round_trip() {
        use tracker_base::model::{Layer, SampleKey, State};
        let conn = open_in_memory().expect("open");
        let app = upsert_app(&conn, "code.exe", None, T0).expect("app");
        let key = SampleKey {
            layer: Layer::Main,
            state: State::Afk,
            app_id: Some(app),
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            kept_id: None,
            addr_hash: None,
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

    fn main_key(app: AppId, state: tracker_base::model::State) -> tracker_base::model::SampleKey {
        tracker_base::model::SampleKey {
            layer: Layer::Main,
            state,
            app_id: Some(app),
            title_id: None,
            url_id: None,
            site_id: None,
            alias_id: None,
            kept_id: None,
            addr_hash: None,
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
        use tracker_base::model::State;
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
        use tracker_base::model::State;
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
        use tracker_base::model::State;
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
}
