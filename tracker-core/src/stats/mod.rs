//! Statistics (SPEC §5.2, §8): day/week/month ranges and SQL aggregates over
//! segments. Every query clips segments to its `[from_ms, to_ms)` range and
//! returns pre-aggregated rows; the UI never sees raw segment lists here
//! (the day strip merges segments into same-state bars).

pub mod blocks;
pub mod detail;
pub mod live;
pub mod range;
pub mod strip;
pub mod summary;
pub mod today;
pub mod top;

pub use blocks::{BlockTotals, Blocks, stats_blocks};
pub use detail::{DetailEntry, DetailList, stats_block_detail};
pub use live::{
    LiveBar, LiveBlocks, LiveDay, LiveNow, LiveOverlay, LiveRow, LiveTotals, NowLabel,
    live_overlay, live_overlay_with,
};
pub use range::{TimeRange, day_of, day_range, days_in, month_range, week_range};
pub use strip::{StripBar, StripState, day_strip};
pub use summary::{Background, Summary, stats_background, stats_summary};
pub(crate) use today::site_live_ms;
pub use today::{TodayStatus, today_status};
pub use top::{Block, TopEntry, TopKey, site_used_ms, stats_top};

/// SQL for the `main`-layer segments overlapping `[?1, ?2)`, each with its
/// clipped duration `dur` (SPEC §5.2: `min(end, to) - max(start, from)`) and
/// `desktop`: true for time without an app, alias or private flag (desktop,
/// shell or a minimized window), which is never used time (SPEC §8).
/// Used as a CTE by the queries in this module.
///
/// `INDEXED BY` (task R.0.6): SQLite can't know that the rows after `?1` are
/// few and the rows before `?2` the whole history, so it may pick the index
/// on the start and read everything.
pub(crate) const CLIPPED_MAIN: &str = "clipped AS ( \
     SELECT s.*, min(s.end_ms, ?2) - max(s.start_ms, ?1) AS dur, \
            (s.app_id IS NULL AND s.alias_id IS NULL AND NOT s.private) AS desktop \
     FROM segments s INDEXED BY seg_layer_end \
     WHERE s.layer = 'main' AND s.end_ms > ?1 AND s.start_ms < ?2)";

#[cfg(test)]
mod tests {
    use super::*;

    /// Task R.0.6: range queries read only rows newer than the range's
    /// start, not the whole history.
    #[test]
    fn range_queries_use_the_end_index() {
        let conn = crate::db::open_in_memory().expect("db");
        let clipped = format!("WITH {CLIPPED_MAIN} SELECT sum(dur) FROM clipped");
        for sql in [
            clipped.as_str(),
            strip::STRIP_SQL,
            summary::BACKGROUND_SQL,
            crate::db::repo::OVERLAPPING_SQL,
        ] {
            let plan: Vec<String> = conn
                .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
                .expect("prepare")
                .query_map(
                    rusqlite::params_from_iter((0..sql_params(sql)).map(|_| 0)),
                    |r| r.get(3),
                )
                .expect("query")
                .collect::<rusqlite::Result<_>>()
                .expect("plan");
            assert!(
                plan.iter()
                    .any(|s| s.contains("seg_layer_end (layer=? AND end_ms>?")),
                "{sql}: {plan:?}"
            );
        }
    }

    fn sql_params(sql: &str) -> usize {
        (1..=3).filter(|n| sql.contains(&format!("?{n}"))).count()
    }
}

#[cfg(test)]
pub(crate) mod fixture {
    //! Helpers to insert fixture segments in tests.

    use rusqlite::{Connection, params};

    /// One fixture segment; fields default to an active, app-less `main` row.
    #[derive(Clone, Copy)]
    pub struct Seg {
        pub start: i64,
        pub end: i64,
        pub layer: &'static str,
        pub state: &'static str,
        pub app: Option<i64>,
        pub alias: Option<i64>,
        pub private: bool,
    }

    impl Seg {
        pub fn new(start: i64, end: i64, state: &'static str) -> Self {
            Self {
                start,
                end,
                layer: "main",
                state,
                app: None,
                alias: None,
                private: false,
            }
        }
        pub fn app(mut self, id: i64) -> Self {
            self.app = Some(id);
            self
        }
        pub fn alias(mut self, id: i64) -> Self {
            self.alias = Some(id);
            self
        }
        pub fn private(mut self) -> Self {
            self.private = true;
            self
        }
        pub fn layer(mut self, layer: &'static str) -> Self {
            self.layer = layer;
            self
        }
        pub fn insert(self, conn: &Connection) {
            let away_reason = (self.state == "away").then_some("lock");
            conn.execute(
                "INSERT INTO segments \
                 (start_ms, end_ms, layer, state, app_id, alias_id, private, away_reason) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    self.start,
                    self.end,
                    self.layer,
                    self.state,
                    self.app,
                    self.alias,
                    self.private,
                    away_reason
                ],
            )
            .expect("insert segment");
        }
    }
}
