//! Day strip (SPEC §9.2): the `main` layer of one day as bars colored by
//! state, for the Compact dashboard. Adjacent segments of the same state are
//! merged, so the UI gets a few bars per state change instead of the raw
//! segment list.

use rusqlite::{Connection, params};
use tracker_base::error::Error;
use tracker_store::Result;

use super::TimeRange;

/// Segments of the same state at most this far apart join one bar (sampler
/// jitter between consecutive segments is not a visible gap).
pub const MERGE_GAP_MS: i64 = 1_000;

/// What a strip bar shows. Time without an app, alias or private flag is
/// `Desktop` whatever its state (it is not used time, SPEC §8); away time
/// is `Away`. Time with no segment at all (the app not running) has no bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StripState {
    Active,
    Passive,
    Afk,
    Away,
    Desktop,
}

impl StripState {
    fn from_row(state: &str, desktop: bool) -> Result<Self> {
        Ok(match (state, desktop) {
            ("away", _) => StripState::Away,
            (_, true) => StripState::Desktop,
            ("active", false) => StripState::Active,
            ("passive", false) => StripState::Passive,
            ("afk", false) => StripState::Afk,
            _ => return Err(Error::Invariant("unknown segment state".into()).into()),
        })
    }
}

/// One bar `[start_ms, end_ms)`, clipped to the strip's range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StripBar {
    pub start_ms: i64,
    pub end_ms: i64,
    pub state: StripState,
}

pub(super) const STRIP_SQL: &str = "SELECT max(start_ms, ?1), min(end_ms, ?2), state, \
        (app_id IS NULL AND alias_id IS NULL AND NOT private) \
     FROM segments INDEXED BY seg_layer_end \
     WHERE layer = 'main' AND end_ms > ?1 AND start_ms < ?2 \
     ORDER BY start_ms, end_ms";

/// The bars of `range` (normally one day), in time order. Background layers
/// are not included.
pub fn day_strip(conn: &Connection, range: TimeRange) -> Result<Vec<StripBar>> {
    let mut stmt = conn.prepare_cached(STRIP_SQL)?;
    let mut rows = stmt.query(params![range.from_ms, range.to_ms])?;
    let mut bars: Vec<StripBar> = Vec::new();
    while let Some(r) = rows.next()? {
        let start_ms: i64 = r.get(0)?;
        let end_ms: i64 = r.get(1)?;
        let state: String = r.get(2)?;
        let state = StripState::from_row(&state, r.get(3)?)?;
        if end_ms <= start_ms {
            continue;
        }
        match bars.last_mut() {
            Some(last) if last.state == state && start_ms - last.end_ms <= MERGE_GAP_MS => {
                last.end_ms = last.end_ms.max(end_ms);
            }
            _ => bars.push(StripBar {
                start_ms,
                end_ms,
                state,
            }),
        }
    }
    Ok(bars)
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, NaiveDate};
    use tracker_store::open_in_memory;

    use super::*;
    use crate::day_range;
    use crate::fixture::Seg;

    const SEC: i64 = 1_000;
    const MIN: i64 = 60 * SEC;
    const HOUR: i64 = 60 * MIN;
    const APP: i64 = 1;

    fn db() -> Connection {
        let conn = open_in_memory().expect("db");
        let id = tracker_store::upsert_app(&conn, "code.exe", None, 0).expect("app");
        assert_eq!(id.0, APP);
        conn
    }

    fn bar(start_ms: i64, end_ms: i64, state: StripState) -> StripBar {
        StripBar {
            start_ms,
            end_ms,
            state,
        }
    }

    /// A fixture day (UTC+2, day starts at 04:00): work in the morning, an
    /// AFK gap, a locked lunch break, passive video in the evening, desktop
    /// time and a segment crossing the next day's start.
    #[test]
    fn fixture_day_has_afk_and_away_gaps_at_their_positions() {
        use StripState::*;
        let tz = FixedOffset::east_opt(2 * 3600).expect("offset");
        let day = NaiveDate::from_ymd_opt(2026, 12, 9).expect("date");
        let d = day_range(&tz, day, 4).expect("range");
        let at = |h: i64, m: i64| d.from_ms + h * HOUR + m * MIN; // hours after 04:00
        let conn = db();

        // Yesterday's session crosses 04:00: clipped to the day start.
        Seg::new(at(-1, 0), at(0, 30), "active")
            .app(APP)
            .insert(&conn);
        // 09:00–11:00 work in 1-minute segments with 300 ms sampler gaps.
        let mut t = at(5, 0);
        while t < at(7, 0) {
            Seg::new(t, t + MIN - 300, "active").app(APP).insert(&conn);
            t += MIN;
        }
        // 11:00–11:20 AFK, then 11:20–12:30 locked (away).
        Seg::new(at(7, 0), at(7, 20), "afk").app(APP).insert(&conn);
        Seg::new(at(7, 20), at(8, 30), "away").insert(&conn);
        // 12:30–12:35 desktop (no app), active and AFK both show as desktop.
        Seg::new(at(8, 30), at(8, 33), "active").insert(&conn);
        Seg::new(at(8, 33), at(8, 35), "afk").insert(&conn);
        // 12:35–13:00 private time is used time, not desktop.
        Seg::new(at(8, 35), at(9, 0), "active")
            .private()
            .insert(&conn);
        // 20:00–21:00 passive video; a background layer is ignored.
        Seg::new(at(16, 0), at(17, 0), "passive")
            .app(APP)
            .insert(&conn);
        Seg::new(at(16, 0), at(17, 0), "passive")
            .app(APP)
            .layer("bg_audio")
            .insert(&conn);
        // 03:30 tomorrow until 04:30: clipped to the day end.
        Seg::new(at(23, 30), at(24, 30), "active")
            .app(APP)
            .insert(&conn);

        assert_eq!(
            day_strip(&conn, d).expect("strip"),
            vec![
                bar(at(0, 0), at(0, 30), Active),
                bar(at(5, 0), at(7, 0) - 300, Active),
                bar(at(7, 0), at(7, 20), Afk),
                bar(at(7, 20), at(8, 30), Away),
                bar(at(8, 30), at(8, 35), Desktop),
                bar(at(8, 35), at(9, 0), Active),
                bar(at(16, 0), at(17, 0), Passive),
                bar(at(23, 30), at(24, 0), Active),
            ]
        );
    }

    #[test]
    fn gaps_longer_than_the_merge_gap_split_bars() {
        let conn = db();
        Seg::new(0, 10 * SEC, "active").app(APP).insert(&conn);
        Seg::new(10 * SEC + MERGE_GAP_MS, 20 * SEC, "active")
            .app(APP)
            .insert(&conn);
        Seg::new(20 * SEC + MERGE_GAP_MS + 1, 30 * SEC, "active")
            .app(APP)
            .insert(&conn);
        let r = TimeRange {
            from_ms: 0,
            to_ms: HOUR,
        };
        assert_eq!(
            day_strip(&conn, r).expect("strip"),
            vec![
                bar(0, 20 * SEC, StripState::Active),
                bar(20 * SEC + MERGE_GAP_MS + 1, 30 * SEC, StripState::Active),
            ]
        );
    }

    #[test]
    fn empty_day_has_no_bars() {
        let conn = db();
        let r = TimeRange {
            from_ms: 0,
            to_ms: HOUR,
        };
        assert!(day_strip(&conn, r).expect("strip").is_empty());
    }
}
