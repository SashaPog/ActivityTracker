//! What a report holds.

use serde::Serialize;

/// Something over the week and over the week before.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReportRow {
    pub name: String,
    /// Of a category.
    pub color: Option<String>,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub ms: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub before_ms: i64,
    /// What a row of a block names, for its badge; none for a category.
    pub kind: Option<RowKind>,
}

/// What a row of a block is. A site's name is its domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum RowKind {
    App,
    Site,
    Private,
    NoSite,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReportTotals {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub used_ms: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub active_ms: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub passive_ms: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub afk_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReportDay {
    pub day: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub used_ms: i64,
}

/// The longest focus session of the week.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReportFocus {
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub start_ms: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub end_ms: i64,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReportCategories {
    /// The top categories, Uncategorized and Private time, the longest first.
    pub categories: Vec<ReportRow>,
    /// The five productivity levels, "Focus work" first.
    pub levels: Vec<ReportRow>,
    /// Each day's time per level.
    #[cfg_attr(feature = "ts", ts(type = "number[][]"))]
    pub level_days: Vec<Vec<i64>>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReportBlock {
    /// `browser`, `apps` or `games`.
    pub block: String,
    /// The top 10, by used time.
    pub entries: Vec<ReportRow>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReportSession {
    pub name: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub start_ms: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub end_ms: i64,
    pub time: ReportTotals,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct ReportDetail {
    pub blocks: Vec<ReportBlock>,
    pub sessions: Vec<ReportSession>,
    /// Average used ms: Monday first, then by hour of the clock.
    #[cfg_attr(feature = "ts", ts(type = "number[][]"))]
    pub heat: Vec<Vec<i64>>,
    /// Changes of app or site on each day.
    #[cfg_attr(feature = "ts", ts(type = "number[]"))]
    pub switches: Vec<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct Report {
    /// The Monday.
    pub week: String,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub start_ms: i64,
    #[cfg_attr(feature = "ts", ts(type = "number"))]
    pub end_ms: i64,
    /// There is data before this week.
    pub older: bool,
    /// A later week is finished.
    pub newer: bool,
    pub totals: ReportTotals,
    pub before: ReportTotals,
    pub days: Vec<ReportDay>,
    pub focus: Option<ReportFocus>,
    /// None with the categories module off.
    pub categories: Option<ReportCategories>,
    /// Of the detailed version only.
    pub detail: Option<ReportDetail>,
}
