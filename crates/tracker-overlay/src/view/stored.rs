//! Time of what is in front (app, alias or private time), and the stored
//! totals kept between ticks.

use std::ops::Add;

use rusqlite::{Connection, params};
use tracker_base::live::LiveSnapshot;
use tracker_base::model::{AliasId, AppId, Layer, SampleKey, State};
use tracker_stats::{self as stats, Blocks, Summary, TimeRange};
use tracker_store::Result;

use super::CategoryBar;

/// Time of one identity in a range: used (incl. pending), active, AFK.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct IdTime {
    pub(super) used: i64,
    pub(super) active: i64,
    pub(super) afk: i64,
}

/// Stored time in `range` of exactly the identity of `key` (same app,
/// alias and private flag), never tying alias or private time to the app.
pub(super) fn stored_identity(
    conn: &Connection,
    range: TimeRange,
    key: &SampleKey,
) -> Result<IdTime> {
    if range.to_ms <= range.from_ms {
        return Ok(IdTime::default());
    }
    let sql = format!(
        "WITH {} \
         SELECT coalesce(sum(CASE WHEN state != 'away' THEN dur END), 0), \
                coalesce(sum(CASE WHEN state = 'active' THEN dur END), 0), \
                coalesce(sum(CASE WHEN state = 'afk' THEN dur END), 0) \
         FROM counted WHERE app_id IS ?3 AND alias_id IS ?4 AND private = ?5",
        stats::counted(Layer::Main)
    );
    Ok(conn.prepare_cached(&sql)?.query_row(
        params![
            range.from_ms,
            range.to_ms,
            key.app_id.map(|a| a.0),
            key.alias_id.map(|a| a.0),
            key.private
        ],
        |r| {
            Ok(IdTime {
                used: r.get(0)?,
                active: r.get(1)?,
                afk: r.get(2)?,
            })
        },
    )?)
}

/// Live time in `range` of the identity of `key`; pending time is used
/// time in no state.
pub(super) fn live_identity(snap: &LiveSnapshot, range: TimeRange, key: &SampleKey) -> IdTime {
    let mut t = IdTime::default();
    for p in &snap.pieces {
        if p.key.state == State::Away || !same_identity(&p.key, key) {
            continue;
        }
        let ms = clipped(p.start_ms, p.end_ms, range);
        t.used += ms;
        if p.pending {
            continue;
        }
        match p.key.state {
            State::Active => t.active += ms,
            State::Afk => t.afk += ms,
            _ => {}
        }
    }
    t
}

impl Add for IdTime {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            used: self.used + other.used,
            active: self.active + other.active,
            afk: self.afk + other.afk,
        }
    }
}

/// The last value computed and what it was computed for.
#[derive(Debug)]
pub(super) struct Memo<K, V>(Option<(K, V)>);

impl<K, V> Default for Memo<K, V> {
    fn default() -> Self {
        Memo(None)
    }
}

impl<K: PartialEq, V: Copy> Memo<K, V> {
    pub(super) fn get(&mut self, key: K, query: impl FnOnce() -> Result<V>) -> Result<V> {
        if let Some((k, v)) = &self.0
            && *k == key
        {
            return Ok(*v);
        }
        let v = query()?;
        self.0 = Some((key, v));
        Ok(v)
    }
}

/// Who the time of an identity belongs to: app, alias, private.
pub(super) type Identity = (Option<AppId>, Option<AliasId>, bool);

pub(super) fn identity(key: &SampleKey) -> Identity {
    (key.app_id, key.alias_id, key.private)
}

/// The stored totals of the last tick (task R.0.7). Stored time changes about
/// every 10 s, the overlay every second, so the queries run again only when
/// the settled point (the end of each range) moves, or when another
/// connection wrote (an app's kind set in Settings moves its time to another
/// block).
#[derive(Debug, Default)]
pub struct StoredCache {
    data_version: Option<i64>,
    pub(super) totals: Memo<TimeRange, (Summary, Blocks)>,
    pub(super) session: Memo<(TimeRange, Identity), IdTime>,
    pub(super) day: Memo<(TimeRange, Identity), IdTime>,
    pub(super) site: Memo<(TimeRange, String), i64>,
    categories: Option<(TimeRange, Vec<CategoryBar>)>,
}

impl StoredCache {
    /// The categories of `range`, asked for again only when it moves.
    pub fn categories(
        &mut self,
        range: TimeRange,
        query: impl FnOnce() -> Result<Vec<CategoryBar>>,
    ) -> Result<Vec<CategoryBar>> {
        if let Some((r, rows)) = &self.categories
            && *r == range
        {
            return Ok(rows.clone());
        }
        let rows = query()?;
        self.categories = Some((range, rows.clone()));
        Ok(rows)
    }

    /// Empties the cache if another connection changed the database.
    pub(super) fn refresh(&mut self, conn: &Connection) -> Result<()> {
        let version: i64 = conn
            .prepare_cached("PRAGMA data_version")?
            .query_row([], |r| r.get(0))?;
        if self.data_version != Some(version) {
            *self = Self {
                data_version: Some(version),
                ..Self::default()
            };
        }
        Ok(())
    }
}

fn same_identity(a: &SampleKey, b: &SampleKey) -> bool {
    identity(a) == identity(b)
}

fn clipped(start: i64, end: i64, range: TimeRange) -> i64 {
    (end.min(range.to_ms) - start.max(range.from_ms)).max(0)
}
