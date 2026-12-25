//! What the commands return. The TypeScript types are generated from these
//! (`ts_types.rs`).

use serde::{Deserialize, Serialize};
use tracker_base::model::{AliasId, AppId};
use tracker_stats::{
    BackgroundSpan, Blocks, DetailEntry, Rail, RailItem, Stretch, StripBar, StripState, Summary,
    TimeRange, Times, TopEntry, TopKey,
};

/// `stats_summary` result: `main`-layer totals per state in ms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Summary"))]
pub struct SummaryDto {
    pub range: TimeRange,
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub away_ms: i64,
    /// Non-away time without an app (desktop, shell, minimized windows);
    /// not in the states above, nor in used time.
    pub desktop_ms: i64,
    /// Used time (SPEC §8): active + passive + AFK.
    pub used_ms: i64,
}

impl SummaryDto {
    pub(super) fn new(range: TimeRange, s: Summary) -> Self {
        Self {
            range,
            active_ms: s.active_ms,
            passive_ms: s.passive_ms,
            afk_ms: s.afk_ms,
            away_ms: s.away_ms,
            desktop_ms: s.desktop_ms,
            used_ms: s.used_ms(),
        }
    }
}

/// `stats_background` result: time in the background layers in ms (SPEC
/// §8), never part of used time.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Background"))]
pub struct BackgroundDto {
    pub range: TimeRange,
    pub watch_ms: i64,
    pub audio_ms: i64,
}

/// One block's time per state in ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Times"))]
pub struct BlockTotalsDto {
    /// Active ("played" for games).
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    /// Used time: active + passive + AFK ("open" for games).
    pub used_ms: i64,
}

impl From<Times> for BlockTotalsDto {
    fn from(t: Times) -> Self {
        Self {
            active_ms: t.active_ms,
            passive_ms: t.passive_ms,
            afk_ms: t.afk_ms,
            used_ms: t.used_ms(),
        }
    }
}

/// `stats_blocks` result: the totals of each dashboard block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Blocks"))]
pub struct BlocksDto {
    pub range: TimeRange,
    pub browser: BlockTotalsDto,
    pub games: BlockTotalsDto,
    pub apps: BlockTotalsDto,
}

impl BlocksDto {
    pub(super) fn new(range: TimeRange, b: Blocks) -> Self {
        Self {
            range,
            browser: b.browser.into(),
            games: b.games.into(),
            apps: b.apps.into(),
        }
    }
}

/// What a top entry groups, tagged by `type` (also the key the UI sends to
/// `stats_block_detail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TopKey"))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TopKeyDto {
    App {
        id: i64,
    },
    Alias {
        id: i64,
    },
    Private,
    /// A registrable domain, or `(browser)` (Browser block).
    Site {
        domain: String,
    },
    /// Browser time without extension data (Browser block).
    NoSite,
}

impl From<TopKey> for TopKeyDto {
    fn from(k: TopKey) -> Self {
        match k {
            TopKey::App(id) => TopKeyDto::App { id: id.0 },
            TopKey::Alias(id) => TopKeyDto::Alias { id: id.0 },
            TopKey::Private => TopKeyDto::Private,
            TopKey::Site(domain) => TopKeyDto::Site { domain },
            TopKey::NoSite => TopKeyDto::NoSite,
        }
    }
}

impl From<TopKeyDto> for TopKey {
    fn from(k: TopKeyDto) -> Self {
        match k {
            TopKeyDto::App { id } => TopKey::App(AppId(id)),
            TopKeyDto::Alias { id } => TopKey::Alias(AliasId(id)),
            TopKeyDto::Private => TopKey::Private,
            TopKeyDto::Site { domain } => TopKey::Site(domain),
            TopKeyDto::NoSite => TopKey::NoSite,
        }
    }
}

/// One `stats_block_detail` row: a page/video of a site, or a window title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DetailEntry"))]
pub struct DetailEntryDto {
    pub title: Option<String>,
    /// Normalized URL (site pages only).
    pub url: Option<String>,
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub used_ms: i64,
}

impl From<DetailEntry> for DetailEntryDto {
    fn from(e: DetailEntry) -> Self {
        let used_ms = e.used_ms();
        Self {
            title: e.title,
            url: e.url,
            active_ms: e.active_ms,
            passive_ms: e.passive_ms,
            afk_ms: e.afk_ms,
            used_ms,
        }
    }
}

/// `stats_block_detail` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Detail"))]
pub struct DetailDto {
    pub range: TimeRange,
    pub entries: Vec<DetailEntryDto>,
    /// Entries before the limit ("show more").
    pub total: usize,
}

/// One `stats_top` row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "TopEntry"))]
pub struct TopEntryDto {
    /// The row's id (`app:3`, `site:youtube.com`), the same as in the live
    /// rows. Made only in Rust.
    pub id: String,
    pub key: TopKeyDto,
    pub name: Option<String>,
    pub exe_name: Option<String>,
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    /// Used time: active + passive + AFK.
    pub used_ms: i64,
}

impl From<TopEntry> for TopEntryDto {
    fn from(e: TopEntry) -> Self {
        let used_ms = e.used_ms();
        Self {
            id: e.key.id(),
            key: e.key.into(),
            name: e.name,
            exe_name: e.exe_name,
            active_ms: e.active_ms,
            passive_ms: e.passive_ms,
            afk_ms: e.afk_ms,
            used_ms,
        }
    }
}

/// What a strip bar shows (SPEC §9.2 day strip).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "StripState"))]
#[serde(rename_all = "snake_case")]
pub enum StripStateDto {
    Active,
    Passive,
    Afk,
    Away,
    /// No app in front (desktop, shell, a minimized window); not used time.
    Desktop,
    /// Live only: tentative time that may still turn into AFK.
    Pending,
}

impl From<StripState> for StripStateDto {
    fn from(s: StripState) -> Self {
        match s {
            StripState::Active => StripStateDto::Active,
            StripState::Passive => StripStateDto::Passive,
            StripState::Afk => StripStateDto::Afk,
            StripState::Away => StripStateDto::Away,
            StripState::Desktop => StripStateDto::Desktop,
        }
    }
}

/// One strip bar `[start_ms, end_ms)` in UTC epoch ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "StripBar"))]
pub struct StripBarDto {
    pub start_ms: i64,
    pub end_ms: i64,
    pub state: StripStateDto,
}

impl From<StripBar> for StripBarDto {
    fn from(b: StripBar) -> Self {
        Self {
            start_ms: b.start_ms,
            end_ms: b.end_ms,
            state: b.state.into(),
        }
    }
}

/// One day's strip: the full day range and its bars, clipped to the
/// requested range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DayStrip"))]
pub struct DayStripDto {
    pub day: String,
    pub range: TimeRange,
    pub bars: Vec<StripBarDto>,
}

/// `stats_strips` result: one strip per day overlapping the range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Strips"))]
pub struct StripsDto {
    pub range: TimeRange,
    pub days: Vec<DayStripDto>,
}

/// `stats_top` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Top"))]
pub struct TopDto {
    pub range: TimeRange,
    pub entries: Vec<TopEntryDto>,
    /// Entries before the limit ("+ N more" = `total - entries.length`).
    pub total: usize,
}

/// What one stretch of the rail held of one owner.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "RailItem"))]
pub struct RailItemDto {
    /// As `TopEntry.id`.
    pub id: String,
    pub key: TopKeyDto,
    /// `None` for private time and no site.
    pub name: Option<String>,
    pub used_ms: i64,
}

impl From<RailItem> for RailItemDto {
    fn from(i: RailItem) -> Self {
        Self {
            id: i.key.id(),
            key: i.key.into(),
            name: i.name,
            used_ms: i.used_ms,
        }
    }
}

/// A stretch of the day: what it held, most used first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Stretch"))]
pub struct StretchDto {
    pub start_ms: i64,
    pub end_ms: i64,
    pub items: Vec<RailItemDto>,
}

impl From<Stretch> for StretchDto {
    fn from(s: Stretch) -> Self {
        Self {
            start_ms: s.start_ms,
            end_ms: s.end_ms,
            items: s.items.into_iter().map(Into::into).collect(),
        }
    }
}

/// Time something played beside the window in front.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "BackgroundSpan"))]
pub struct BackgroundSpanDto {
    pub start_ms: i64,
    pub end_ms: i64,
    /// A video that can be seen, else sound only.
    pub watched: bool,
}

impl From<BackgroundSpan> for BackgroundSpanDto {
    fn from(s: BackgroundSpan) -> Self {
        Self {
            start_ms: s.start_ms,
            end_ms: s.end_ms,
            watched: s.watched,
        }
    }
}

/// `stats_rail` result: the day rail of the Ledger layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Rail"))]
pub struct RailDto {
    pub range: TimeRange,
    pub stretches: Vec<StretchDto>,
    pub background: Vec<BackgroundSpanDto>,
}

impl RailDto {
    pub(super) fn new(range: TimeRange, r: Rail) -> Self {
        Self {
            range,
            stretches: r.stretches.into_iter().map(Into::into).collect(),
            background: r.background.into_iter().map(Into::into).collect(),
        }
    }
}

/// One day of a longer range: its used time per state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "DayTotals"))]
pub struct DayTotalsDto {
    pub day: String,
    pub range: TimeRange,
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub used_ms: i64,
}

/// `stats_days` result: one row per day of the range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Days"))]
pub struct DaysDto {
    pub range: TimeRange,
    pub days: Vec<DayTotalsDto>,
}
