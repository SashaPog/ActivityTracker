//! `stats_summary` (SPEC §8): `main`-layer totals per state in a range.

use crate::union::Union;
use rusqlite::{Connection, params};
use tracker_base::model::Layer;
use tracker_store::Result;

use super::TimeRange;
use super::counted::{Times, counted};

/// `main`-layer time per state in a range, in ms. Background layers are
/// never included (SPEC §8). Desktop time (no app) is in no state total; it
/// is reported apart in `desktop_ms`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Summary {
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub away_ms: i64,
    /// Non-away time without an app, alias or private flag (desktop, shell,
    /// minimized windows). Not used or tracked time.
    pub desktop_ms: i64,
}

impl Summary {
    /// Used time (SPEC §8): active + passive + afk. Away and desktop time
    /// are not used time.
    pub fn used_ms(&self) -> i64 {
        self.active_ms + self.passive_ms + self.afk_ms
    }
}

/// Totals per state in `range`, with segments clipped to it.
pub fn stats_summary(conn: &Connection, range: TimeRange) -> Result<Summary> {
    let sql = format!(
        "WITH {} SELECT \
           sum(CASE WHEN c.state = 'active'  AND NOT c.nobody THEN c.dur END), \
           sum(CASE WHEN c.state = 'passive' AND NOT c.nobody THEN c.dur END), \
           sum(CASE WHEN c.state = 'afk'     AND NOT c.nobody THEN c.dur END), \
           coalesce(sum(CASE WHEN c.state = 'away' THEN c.dur END), 0), \
           coalesce(sum(CASE WHEN c.state != 'away' AND c.nobody THEN c.dur END), 0) \
         FROM counted c",
        counted(Layer::Main),
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let summary = stmt.query_row(params![range.from_ms, range.to_ms], |r| {
        let used = Times::read(r, 0)?;
        Ok(Summary {
            active_ms: used.active_ms,
            passive_ms: used.passive_ms,
            afk_ms: used.afk_ms,
            away_ms: r.get(3)?,
            desktop_ms: r.get(4)?,
        })
    })?;
    Ok(summary)
}

/// Time in the background layers in a range, in ms (SPEC §8): shown apart,
/// never part of used time. The two may cover the same time; within one,
/// what two sources share counts once.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS), ts(rename = "LiveBackground"))]
pub struct Background {
    /// `bg_watch`: a window playing beside the one in front.
    pub watch_ms: i64,
    /// `bg_audio`: sound without such a window.
    pub audio_ms: i64,
}

/// Background totals in `range`, with segments clipped to it.
pub fn stats_background(conn: &Connection, range: TimeRange) -> Result<Background> {
    let total = |layer| -> Result<i64> {
        let counted = counted(layer);
        let sql =
            format!("WITH {counted} SELECT c.from_ms, c.to_ms FROM counted c ORDER BY c.from_ms");
        let mut stmt = conn.prepare_cached(&sql)?;
        let mut rows = stmt.query(params![range.from_ms, range.to_ms])?;
        let mut union = Union::default();
        while let Some(r) = rows.next()? {
            union.add(r.get(0)?, r.get(1)?);
        }
        Ok(union.ms())
    };
    Ok(Background {
        watch_ms: total(Layer::BgWatch)?,
        audio_ms: total(Layer::BgAudio)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::*;

    fn range(from_ms: i64, to_ms: i64) -> TimeRange {
        TimeRange { from_ms, to_ms }
    }

    /// A fixture segment of [`APP`] (time without an app is desktop time).
    fn seg(start: i64, end: i64, state: &'static str) -> Seg {
        Seg::new(start, end, state).app(APP)
    }

    #[test]
    fn two_sources_at_once_are_not_counted_twice() {
        let conn = db();
        seg(0, 30 * MIN, "passive").layer("bg_audio").insert(&conn);
        seg(10 * MIN, 40 * MIN, "passive")
            .layer("bg_audio")
            .insert(&conn);
        let background = stats_background(&conn, range(0, HOUR)).expect("query");
        assert_eq!(background.audio_ms, 40 * MIN);
    }

    #[test]
    fn a_list_can_hide_past_background_time_and_deletes_nothing() {
        use tracker_base::model::{AppId, CountList, CountPart};
        use tracker_store::{Listed, add_listed, set_hides_past, set_working_list};

        let conn = db();
        seg(0, 10 * MIN, "passive").layer("bg_audio").insert(&conn);
        let part = CountPart::Background;
        let audio = || {
            let background = stats_background(&conn, range(0, HOUR)).expect("query");
            background.audio_ms
        };
        let turn = |list| set_working_list(&conn, part, list).expect("turn");
        let app = Listed::App(AppId(APP));
        add_listed(&conn, part, CountList::Block, app).expect("add");
        turn(Some(CountList::Block));
        assert_eq!(audio(), 10 * MIN, "past time stays unless asked");

        set_hides_past(&conn, CountList::Block, true).expect("hide");
        assert_eq!(audio(), 0);
        turn(None);
        assert_eq!(audio(), 10 * MIN, "a list that is off changes nothing");

        // The allow list hides what it does not name.
        set_hides_past(&conn, CountList::Allow, true).expect("hide");
        turn(Some(CountList::Allow));
        assert_eq!(audio(), 0);
        add_listed(&conn, part, CountList::Allow, app).expect("add");
        assert_eq!(audio(), 10 * MIN);

        // Used time is never touched.
        turn(Some(CountList::Block));
        seg(0, 10 * MIN, "active").insert(&conn);
        let main = stats_summary(&conn, range(0, HOUR)).expect("query");
        assert_eq!(main.used_ms(), 10 * MIN);
    }

    #[test]
    fn background_totals_are_clipped_and_leave_main_out() {
        let conn = db();
        let empty = stats_background(&conn, range(0, HOUR)).expect("query");
        assert_eq!(empty, Background::default());
        seg(0, HOUR, "passive").insert(&conn);
        seg(-5 * MIN, 10 * MIN, "passive")
            .layer("bg_watch")
            .insert(&conn);
        seg(20 * MIN, 25 * MIN, "passive")
            .layer("bg_watch")
            .insert(&conn);
        seg(50 * MIN, 70 * MIN, "passive")
            .layer("bg_audio")
            .insert(&conn);
        assert_eq!(
            stats_background(&conn, range(0, HOUR)).expect("query"),
            Background {
                watch_ms: 15 * MIN,
                audio_ms: 10 * MIN
            }
        );
    }

    #[test]
    fn desktop_time_is_reported_apart_from_the_states() {
        let conn = db();
        seg(0, 10 * MIN, "active").insert(&conn);
        Seg::new(10 * MIN, 12 * MIN, "active").insert(&conn); // desktop
        Seg::new(12 * MIN, 13 * MIN, "afk").insert(&conn); // desktop
        Seg::new(13 * MIN, 15 * MIN, "active")
            .private()
            .insert(&conn); // private time is not desktop time
        Seg::new(15 * MIN, 20 * MIN, "away").insert(&conn);

        let s = stats_summary(&conn, range(0, HOUR)).expect("query");
        assert_eq!(
            s,
            Summary {
                active_ms: 12 * MIN,
                away_ms: 5 * MIN,
                desktop_ms: 3 * MIN,
                ..Summary::default()
            }
        );
        assert_eq!(s.used_ms(), 12 * MIN);
    }

    #[test]
    fn used_time_is_the_sum_of_active_passive_and_afk() {
        let conn = db();
        // Shaped like the Dec 8 check: mostly active, some AFK, away and
        // desktop time that must stay out of used time.
        seg(0, 3 * HOUR + 6 * MIN, "active").insert(&conn);
        seg(3 * HOUR + 6 * MIN, 3 * HOUR + 17 * MIN, "afk").insert(&conn);
        seg(3 * HOUR + 17 * MIN, 3 * HOUR + 28 * MIN, "passive").insert(&conn);
        Seg::new(4 * HOUR, 5 * HOUR, "away").insert(&conn);
        Seg::new(5 * HOUR, 5 * HOUR + 7 * MIN, "active").insert(&conn); // desktop

        let s = stats_summary(&conn, range(0, 6 * HOUR)).expect("query");
        assert_eq!(s.used_ms(), s.active_ms + s.passive_ms + s.afk_ms);
        assert_eq!(s.used_ms(), 3 * HOUR + 28 * MIN);
        assert_eq!(s.away_ms, HOUR);
        assert_eq!(s.desktop_ms, 7 * MIN);
    }

    #[test]
    fn empty_db_gives_zeros() {
        let conn = db();
        assert_eq!(
            stats_summary(&conn, range(0, HOUR)).expect("query"),
            Summary::default()
        );
    }

    #[test]
    fn totals_per_state_main_layer_only() {
        let conn = db();
        seg(0, 10 * MIN, "active").insert(&conn);
        seg(10 * MIN, 15 * MIN, "passive").insert(&conn);
        seg(15 * MIN, 18 * MIN, "afk").insert(&conn);
        seg(18 * MIN, 30 * MIN, "away").insert(&conn);
        seg(30 * MIN, 31 * MIN, "active").insert(&conn);
        seg(0, 30 * MIN, "passive").layer("bg_audio").insert(&conn);
        seg(0, 30 * MIN, "passive").layer("bg_watch").insert(&conn);

        let s = stats_summary(&conn, range(0, HOUR)).expect("query");
        assert_eq!(
            s,
            Summary {
                active_ms: 11 * MIN,
                passive_ms: 5 * MIN,
                afk_ms: 3 * MIN,
                away_ms: 12 * MIN,
                desktop_ms: 0,
            }
        );
        assert_eq!(s.used_ms(), 19 * MIN);
    }

    #[test]
    fn clips_segments_to_the_range() {
        let conn = db();
        seg(0, 2 * HOUR, "active").insert(&conn); // crosses both edges
        seg(3 * HOUR, 4 * HOUR, "afk").insert(&conn); // starts at `to`
        seg(0, HOUR / 2, "afk").insert(&conn); // ends at `from`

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
        let tz = TimeZone::fixed(Offset::constant(2));
        let dec9 = date(2026, 12, 9);
        let dec10 = date(2026, 12, 10);
        let d9 = day_range(&tz, dec9, 4).expect("range");
        let d10 = day_range(&tz, dec10, 4).expect("range");
        let conn = db();

        // 23:00–01:00 local: crosses midnight but stays inside Dec 9.
        seg(d9.from_ms + 19 * HOUR, d9.from_ms + 21 * HOUR, "active").insert(&conn);
        // 03:00–05:00 local on Dec 10: crosses the 04:00 day start.
        seg(d10.from_ms - HOUR, d10.from_ms + HOUR, "passive").insert(&conn);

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
