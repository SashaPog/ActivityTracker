//! Query times on a copy of a real database, as recorded and grown to a
//! longer history (task R.0.6). Prints counts and times only, never names.

use std::path::Path;
use std::time::{Duration, Instant};

use chrono::{Local, Utc};
use rusqlite::{Connection, params};
use tracker_core::db::Result;
use tracker_core::db::backup::backup_to;
use tracker_core::error::Error;
use tracker_core::live::{CurrentFocus, LivePiece, LiveSnapshot};
use tracker_core::model::{AliasId, AppId, Layer, SampleKey, SiteId, State};
use tracker_core::overlay::{StoredCache, overlay_data};
use tracker_core::stats::{self, Block, TimeRange, TopKey, day_of, day_range};

const DAY_MS: i64 = 86_400_000;
/// File name of the copy [`open_copy`] makes.
pub const COPY: &str = "measure.db";
/// Each query runs this often; the median is reported.
const RUNS: usize = 15;

/// Rows of the copy per layer, and its time span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Size {
    pub rows: i64,
    pub main_rows: i64,
    pub first_ms: i64,
    pub last_ms: i64,
}

pub fn size(conn: &Connection) -> Result<Size> {
    Ok(conn.query_row(
        "SELECT count(*), coalesce(sum(layer = 'main'), 0), \
                coalesce(min(start_ms), 0), coalesce(max(end_ms), 0) FROM segments",
        [],
        |r| {
            Ok(Size {
                rows: r.get(0)?,
                main_rows: r.get(1)?,
                first_ms: r.get(2)?,
                last_ms: r.get(3)?,
            })
        },
    )?)
}

/// Rows per local day: `(day, all, main)`.
pub fn rows_per_day(conn: &Connection) -> Result<Vec<(String, i64, i64)>> {
    let mut stmt = conn.prepare(
        "SELECT date(start_ms / 1000, 'unixepoch', 'localtime') AS d, \
                count(*), sum(layer = 'main') FROM segments GROUP BY d ORDER BY d",
    )?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Copies the DB at `source` (only read) to `dir` and opens the copy,
/// migrated by this build.
pub fn open_copy(source: &Path, dir: &Path) -> Result<Connection> {
    let copy = backup_to(source, dir, COPY)?;
    tracker_core::db::open(&copy)
}

/// Repeats the recorded days into the past until the history is `days`
/// long, oldest rows first as a real database has them.
pub fn grow(conn: &mut Connection, days: i64) -> Result<()> {
    let s = size(conn)?;
    let span = ((s.last_ms - s.first_ms) / DAY_MS + 1) * DAY_MS;
    let copies = (days * DAY_MS + span - 1) / span;
    let tx = conn.transaction()?;
    tx.execute_batch(
        "CREATE TEMP TABLE seen AS SELECT * FROM segments ORDER BY id; DELETE FROM segments;",
    )?;
    for k in (0..copies).rev() {
        tx.execute(
            "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, title_id, url_id, \
             site_id, alias_id, addr_hash, private, passive_reason, away_reason) \
             SELECT start_ms - ?1, end_ms - ?1, layer, state, app_id, title_id, url_id, \
             site_id, alias_id, addr_hash, private, passive_reason, away_reason FROM seen",
            [k * span],
        )?;
    }
    tx.execute_batch("DROP TABLE seen;")?;
    tx.commit()?;
    Ok(())
}

fn median(mut f: impl FnMut() -> Result<()>) -> Result<Duration> {
    let mut times = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let t = Instant::now();
        f()?;
        times.push(t.elapsed());
    }
    times.sort();
    Ok(times[RUNS / 2])
}

/// The last stored `main` row with an app, as what is in front.
fn front(conn: &Connection) -> Result<(SampleKey, i64)> {
    Ok(conn.query_row(
        "SELECT app_id, site_id, alias_id, private, end_ms FROM segments \
         WHERE layer = 'main' AND app_id IS NOT NULL ORDER BY start_ms DESC LIMIT 1",
        [],
        |r| {
            let key = SampleKey {
                layer: Layer::Main,
                state: State::Active,
                app_id: r.get::<_, Option<i64>>(0)?.map(AppId),
                title_id: None,
                url_id: None,
                site_id: r.get::<_, Option<i64>>(1)?.map(SiteId),
                alias_id: r.get::<_, Option<i64>>(2)?.map(AliasId),
                private: r.get(3)?,
                away_reason: None,
            };
            Ok((key, r.get(4)?))
        },
    )?)
}

/// The collector's snapshot `live_ms` after the last write.
fn snapshot(key: SampleKey, settled_ms: i64, live_ms: i64) -> LiveSnapshot {
    let since_ms = settled_ms - 10 * 60_000;
    LiveSnapshot {
        settled_ms,
        now_ms: settled_ms + live_ms,
        pieces: vec![LivePiece {
            start_ms: settled_ms,
            end_ms: settled_ms + live_ms,
            key,
            pending: false,
        }],
        bg_watch: Vec::new(),
        bg_audio: Vec::new(),
        current: Some(CurrentFocus { key, since_ms }),
        session: None,
        pending_since_ms: None,
    }
}

/// The queries one refresh of the dashboard's day view makes.
fn dashboard(conn: &Connection, day: TimeRange) -> Result<()> {
    stats::stats_summary(conn, day)?;
    stats::stats_blocks(conn, day)?;
    for block in [Block::Browser, Block::Games, Block::Apps] {
        stats::stats_top(conn, day, block, 20)?;
    }
    stats::day_strip(conn, day)?;
    stats::stats_background(conn, day)?;
    Ok(())
}

/// Times every query for the newest day, one in the middle and the first.
pub fn measure(conn: &mut Connection) -> Result<Vec<(String, Duration)>> {
    let hour = tracker_core::db::settings::day_start_hour(conn)?;
    let range_of = |ms: i64| day_range(&Local, day_of(&Local, ms, hour)?, hour);
    let (key, settled) = front(conn)?;
    let today = range_of(settled)?;
    let mut out: Vec<(String, Duration)> = Vec::new();
    let c: &Connection = conn;

    let ten_seconds = median(|| {
        // The first tick after a write queries, the others reuse it.
        let mut cache = StoredCache::default();
        for s in 1..=10 {
            let snap = snapshot(key, settled, s * 1000);
            overlay_data(c, &Local, hour, &snap, None, &mut cache)?;
        }
        Ok(())
    })?;
    out.push(("overlay, 10 ticks between two writes".into(), ten_seconds));
    out.push((
        "dashboard refresh, today".into(),
        median(|| dashboard(c, today))?,
    ));
    let one = |f: &dyn Fn() -> Result<()>| median(f);
    out.push((
        "  summary".into(),
        one(&|| stats::stats_summary(c, today).map(drop))?,
    ));
    out.push((
        "  blocks".into(),
        one(&|| stats::stats_blocks(c, today).map(drop))?,
    ));
    out.push((
        "  sites".into(),
        one(&|| stats::stats_top(c, today, Block::Browser, 20).map(drop))?,
    ));
    out.push((
        "  strip".into(),
        one(&|| stats::day_strip(c, today).map(drop))?,
    ));
    out.push((
        "  background".into(),
        one(&|| stats::stats_background(c, today).map(drop))?,
    ));
    out.push((
        "detail of one row, today".into(),
        one(&|| {
            stats::stats_block_detail(c, today, Block::Browser, &TopKey::NoSite, 20).map(drop)
        })?,
    ));
    let s = size(c)?;
    let middle = range_of(s.first_ms + (s.last_ms - s.first_ms) / 2)?;
    out.push((
        "dashboard, a day in the middle".into(),
        median(|| dashboard(c, middle))?,
    ));
    let first = range_of(s.first_ms)?;
    out.push((
        "dashboard, the first day".into(),
        median(|| dashboard(c, first))?,
    ));
    let month = TimeRange {
        from_ms: today.to_ms - 30 * DAY_MS,
        to_ms: today.to_ms,
    };
    out.push((
        "blocks, last 30 days".into(),
        one(&|| stats::stats_blocks(c, month).map(drop))?,
    ));

    // Writes: rolled back, so every run sees the same data.
    let cut = median(|| {
        let tx = conn.transaction()?;
        tracker_core::db::cut_range(&tx, Layer::Main, settled - 180_000, settled)?;
        Ok(tx.rollback()?)
    })?;
    out.push(("idle rewrite (cut 3 min)".into(), cut));
    let insert = median(|| {
        let tx = conn.transaction()?;
        for i in 0..1000 {
            tx.prepare_cached(
                "INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES (?1, ?2, 'active', ?3)",
            )?
            .execute(params![settled + i * 1000, settled + i * 1000 + 900, key.app_id.map(|a| a.0)])?;
        }
        Ok(tx.rollback()?)
    })?;
    out.push(("1,000 new rows".into(), insert));
    Ok(out)
}

/// A fresh folder for the copy, removed by the caller.
pub fn temp_dir() -> Result<std::path::PathBuf> {
    let dir = std::env::temp_dir().join(format!(
        "activity-tracker-measure-{}-{}",
        std::process::id(),
        Utc::now().timestamp_millis()
    ));
    std::fs::create_dir_all(&dir).map_err(|e| Error::Invariant(format!("create temp dir: {e}")))?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_grown_copy_keeps_the_newest_day_and_measures() {
        let mut conn = tracker_core::db::open_in_memory().expect("db");
        let app = tracker_core::db::upsert_app(&conn, "a.exe", None, 0).expect("app");
        let t = 1_765_000_000_000_i64;
        for i in 0..20 {
            conn.execute(
                "INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES (?1, ?2, 'active', ?3)",
                params![t + i * 60_000, t + (i + 1) * 60_000, app.0],
            )
            .expect("row");
        }
        let before = size(&conn).expect("size");
        grow(&mut conn, 30).expect("grow");
        let after = size(&conn).expect("size");
        assert_eq!(after.rows, 30 * before.rows);
        assert_eq!(after.last_ms, before.last_ms);
        assert_eq!(after.first_ms, before.first_ms - 29 * DAY_MS);
        let times = measure(&mut conn).expect("measure");
        assert!(times.len() > 5);
        assert_eq!(size(&conn).expect("size"), after, "nothing is written");
    }
}
