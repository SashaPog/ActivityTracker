//! Statistics (SPEC §5.2, §8): day/week/month ranges and SQL aggregates over
//! segments. Every query clips segments to its `[from_ms, to_ms)` range and
//! returns pre-aggregated rows; the UI never sees raw segment lists here
//! (the day strip merges segments into same-state bars). What counts is
//! defined once, in [`counted`](mod@counted).
#![forbid(unsafe_code)]

pub mod blocks;
pub mod counted;
mod cover;
pub mod detail;
pub mod habits;
pub mod heatmap;
pub mod live;
pub mod played;
pub mod rail;
pub mod range;
pub mod seen;
pub mod strip;
pub mod summary;
pub mod timeline;
pub mod today;
pub mod top;
mod union;

pub use blocks::{Blocks, stats_blocks};
pub use counted::{Block, Times, counted, used};
pub use cover::covered;
pub use detail::{DetailEntry, DetailList, stats_block_detail};
pub use habits::{
    FOCUS_MIN_MS, GameSession, Run, focus_sessions, game_sessions, owner_name, switches,
};
pub use heatmap::{Heat, heatmap};
pub use live::{
    LiveBar, LiveBlocks, LiveChild, LiveDay, LiveNow, LiveOverlay, LiveRow, LiveSplit, LiveStretch,
    LiveTotals, NowLabel, NowPlaying, live_overlay, live_overlay_with,
};
pub use rail::{BackgroundSpan, Rail, RailItem, Stretch, day_rail};
pub use range::{TimeRange, day_of, day_range, days_in, month_range, week_range};
pub use seen::{How, Seen, seen};
pub use strip::{StripBar, StripState, day_strip};
pub use summary::{Background, Summary, stats_background, stats_summary};
pub use timeline::{Owner, Piece, timeline};
pub use today::{BlockUse, Today, TodayParts, TodayStatus, site_live_ms, today_status};
pub use top::{TopEntry, TopKey, site_used_ms, stats_top};

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) mod fixture {
    //! Helpers to insert fixture segments in tests.

    use rusqlite::{Connection, params};

    // What their tests need besides, so that each imports it in one line.
    pub use crate::day_range;
    pub use jiff::{civil::date, tz::Offset, tz::TimeZone};

    pub const MIN: i64 = 60_000;
    pub const HOUR: i64 = 60 * MIN;
    /// The app of [`db`].
    pub const APP: i64 = 1;

    /// A database with one app, [`APP`].
    pub fn db() -> Connection {
        let conn = tracker_store::open_in_memory().expect("db");
        let id = tracker_store::upsert_app(&conn, "code.exe", None, 0).expect("app");
        assert_eq!(id.0, APP);
        conn
    }

    /// One fixture segment; fields default to an active, app-less `main` row.
    #[derive(Clone, Copy)]
    pub struct Seg {
        pub start: i64,
        pub end: i64,
        pub layer: &'static str,
        pub state: &'static str,
        pub app: Option<i64>,
        pub alias: Option<i64>,
        pub site: Option<i64>,
        pub private: bool,
        pub reason: u8,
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
                site: None,
                private: false,
                reason: 0,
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
        pub fn site(mut self, conn: &Connection, domain: &str) -> Self {
            self.site = Some(
                tracker_store::repo::upsert_site(conn, domain)
                    .expect("site")
                    .0,
            );
            self
        }
        pub fn private(mut self) -> Self {
            self.private = true;
            self
        }
        pub fn reason(mut self, bits: u8) -> Self {
            self.reason = bits;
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
                 (start_ms, end_ms, layer, state, app_id, alias_id, private, away_reason, site_id, \
                  passive_reason) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![
                    self.start,
                    self.end,
                    self.layer,
                    self.state,
                    self.app,
                    self.alias,
                    self.private,
                    away_reason,
                    self.site,
                    self.reason
                ],
            )
            .expect("insert segment");
        }
    }
}
