//! `stats_summary` (SPEC §8): `main`-layer totals per state in a range.

use rusqlite::{Connection, params};

use super::{CLIPPED_MAIN, TimeRange};
use crate::error::Result;

/// `main`-layer time per state in a range, in ms. Background layers are
/// never included (SPEC §8).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub away_ms: i64,
}

impl Summary {
    /// Used time: active + passive.
    pub fn used_ms(&self) -> i64 {
        self.active_ms + self.passive_ms
    }

    /// Tracked time: active + passive + afk.
    pub fn tracked_ms(&self) -> i64 {
        self.used_ms() + self.afk_ms
    }
}

/// Totals per state in `range`, with segments clipped to it.
pub fn stats_summary(conn: &Connection, range: TimeRange) -> Result<Summary> {
    let sql = format!(
        "WITH {CLIPPED_MAIN} \
         SELECT \
           coalesce(sum(CASE WHEN state = 'active'  THEN dur END), 0), \
           coalesce(sum(CASE WHEN state = 'passive' THEN dur END), 0), \
           coalesce(sum(CASE WHEN state = 'afk'     THEN dur END), 0), \
           coalesce(sum(CASE WHEN state = 'away'    THEN dur END), 0) \
         FROM clipped"
    );
    let summary =
        conn.prepare_cached(&sql)?
            .query_row(params![range.from_ms, range.to_ms], |r| {
                Ok(Summary {
                    active_ms: r.get(0)?,
                    passive_ms: r.get(1)?,
                    afk_ms: r.get(2)?,
                    away_ms: r.get(3)?,
                })
            })?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, NaiveDate};

    use super::*;
    use crate::db::open_in_memory;
    use crate::stats::day_range;
    use crate::stats::fixture::Seg;

    const MIN: i64 = 60_000;
    const HOUR: i64 = 60 * MIN;

    fn range(from_ms: i64, to_ms: i64) -> TimeRange {
        TimeRange { from_ms, to_ms }
    }

    #[test]
    fn empty_db_gives_zeros() {
        let conn = open_in_memory().expect("db");
        assert_eq!(
            stats_summary(&conn, range(0, HOUR)).expect("query"),
            Summary::default()
        );
    }

    #[test]
    fn totals_per_state_main_layer_only() {
        let conn = open_in_memory().expect("db");
        Seg::new(0, 10 * MIN, "active").insert(&conn);
        Seg::new(10 * MIN, 15 * MIN, "passive").insert(&conn);
        Seg::new(15 * MIN, 18 * MIN, "afk").insert(&conn);
        Seg::new(18 * MIN, 30 * MIN, "away").insert(&conn);
        Seg::new(30 * MIN, 31 * MIN, "active").insert(&conn);
        Seg::new(0, 30 * MIN, "passive")
            .layer("bg_audio")
            .insert(&conn);
        Seg::new(0, 30 * MIN, "passive")
            .layer("bg_watch")
            .insert(&conn);

        let s = stats_summary(&conn, range(0, HOUR)).expect("query");
        assert_eq!(
            s,
            Summary {
                active_ms: 11 * MIN,
                passive_ms: 5 * MIN,
                afk_ms: 3 * MIN,
                away_ms: 12 * MIN,
            }
        );
        assert_eq!(s.used_ms(), 16 * MIN);
        assert_eq!(s.tracked_ms(), 19 * MIN);
    }

    #[test]
    fn clips_segments_to_the_range() {
        let conn = open_in_memory().expect("db");
        Seg::new(0, 2 * HOUR, "active").insert(&conn); // crosses both edges
        Seg::new(3 * HOUR, 4 * HOUR, "afk").insert(&conn); // starts at `to`
        Seg::new(0, HOUR / 2, "afk").insert(&conn); // ends at `from`

        let s = stats_summary(&conn, range(HOUR / 2, 3 * HOUR)).expect("query");
        assert_eq!(
            s,
            Summary {
                active_ms: 3 * HOUR / 2,
                ..Summary::default()
            }
        );
    }

    #[test]
    fn segment_crossing_midnight_and_day_start_is_split_between_days() {
        // UTC+2, day starts at 04:00 local = 02:00 UTC.
        let tz = FixedOffset::east_opt(2 * 3600).expect("offset");
        let dec9 = NaiveDate::from_ymd_opt(2026, 12, 9).expect("date");
        let dec10 = NaiveDate::from_ymd_opt(2026, 12, 10).expect("date");
        let d9 = day_range(&tz, dec9, 4).expect("range");
        let d10 = day_range(&tz, dec10, 4).expect("range");
        let conn = open_in_memory().expect("db");

        // 23:00–01:00 local: crosses midnight but stays inside Dec 9.
        Seg::new(d9.from_ms + 19 * HOUR, d9.from_ms + 21 * HOUR, "active").insert(&conn);
        // 03:00–05:00 local on Dec 10: crosses the 04:00 day start.
        Seg::new(d10.from_ms - HOUR, d10.from_ms + HOUR, "passive").insert(&conn);

        assert_eq!(
            stats_summary(&conn, d9).expect("query"),
            Summary {
                active_ms: 2 * HOUR,
                passive_ms: HOUR,
                ..Summary::default()
            }
        );
        assert_eq!(
            stats_summary(&conn, d10).expect("query"),
            Summary {
                passive_ms: HOUR,
                ..Summary::default()
            }
        );
    }
}
