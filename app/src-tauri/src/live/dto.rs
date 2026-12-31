//! The payload of the `live` event. The TypeScript types are generated from
//! these (`ts_types.rs`).

use serde::Serialize;
use tracker_base::live::Trouble;
use tracker_base::model::{AwayReason, State};
use tracker_stats::Block;
use tracker_stats::{
    Background as LiveBackground, LiveBar, LiveBlocks, LiveChild, LiveDay, LiveNow, LiveOverlay,
    LiveRow, LiveTotals, NowLabel, NowPlaying, TimeRange,
};

use crate::commands::timeline::PieceDto;
use crate::commands::{StripBarDto, StripStateDto};

impl From<LiveBar> for StripBarDto {
    /// A strip bar; tentative time is `pending` (drawn greyed).
    fn from(b: LiveBar) -> Self {
        Self {
            start_ms: b.start_ms,
            end_ms: b.end_ms,
            state: if b.pending {
                StripStateDto::Pending
            } else {
                b.state.into()
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LiveDay"))]
pub struct LiveDayDto {
    pub day: String,
    pub range: TimeRange,
    pub summary: LiveTotals,
    pub blocks: LiveBlocks,
    /// Live time in the background layers (task 5.6.1).
    pub background: LiveBackground,
    pub bars: Vec<StripBarDto>,
    /// The same time with whose it is; no titles, addresses or categories.
    pub pieces: Vec<PieceDto>,
    /// The top entries with live time, in every block.
    pub rows: Vec<LiveRow>,
    /// Their pages and window titles, only while the dashboard shows Detailed.
    pub children: Vec<LiveChild>,
}

impl From<LiveDay> for LiveDayDto {
    fn from(d: LiveDay) -> Self {
        Self {
            day: d.day.to_string(),
            range: d.range,
            summary: d.summary,
            blocks: d.blocks,
            background: d.background,
            bars: d.bars.into_iter().map(Into::into).collect(),
            pieces: d.stretches.into_iter().map(Into::into).collect(),
            rows: d.rows,
            children: d.children,
        }
    }
}

/// What is in front, tagged by `type`; only names, never titles. A copy of
/// `NowLabel`, because its tuple variants cannot carry a `type` tag.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "NowLabel"))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NowLabelDto {
    App { name: String },
    Alias { name: String },
    Private,
    Desktop,
    Away { reason: AwayReason },
}

impl From<NowLabel> for NowLabelDto {
    fn from(l: NowLabel) -> Self {
        match l {
            NowLabel::App(name) => NowLabelDto::App { name },
            NowLabel::Alias(name) => NowLabelDto::Alias { name },
            NowLabel::Private => NowLabelDto::Private,
            NowLabel::Desktop => NowLabelDto::Desktop,
            NowLabel::Away(reason) => NowLabelDto::Away { reason },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LiveNow"))]
pub struct LiveNowDto {
    pub label: NowLabelDto,
    /// The site with a browser in front (registrable domain, task 4.6.1).
    pub site: Option<String>,
    pub state: State,
    pub since_ms: i64,
    /// Start of the shown pending time, if any.
    pub pending_since_ms: Option<i64>,
    /// The dashboard row in front (task 4.10.4): ids and domains only.
    pub row: Option<NowRowDto>,
    /// The page in front (URL), only while the dashboard shows Detailed.
    pub page: Option<String>,
    /// What plays in the background, the watched one first.
    pub playing: Vec<NowPlayingDto>,
}

/// Something that plays beside the window in front, privacy-filtered.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "NowPlaying"))]
pub struct NowPlayingDto {
    /// A video that can be seen, else sound only.
    pub watched: bool,
    pub label: NowLabelDto,
    /// A browser's tab: its registrable domain.
    pub site: Option<String>,
}

impl From<NowPlaying> for NowPlayingDto {
    fn from(p: NowPlaying) -> Self {
        Self {
            watched: p.watched,
            label: p.label.into(),
            site: p.site,
        }
    }
}

/// A dashboard row: its block and its key as the UI keys top entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "NowRow"))]
pub struct NowRowDto {
    pub block: Block,
    pub key: String,
}

impl From<LiveNow> for LiveNowDto {
    fn from(n: LiveNow) -> Self {
        Self {
            label: n.label.into(),
            site: n.site,
            state: n.state,
            since_ms: n.since_ms,
            pending_since_ms: n.pending_since_ms,
            row: n.row.map(|(block, key)| NowRowDto { block, key }),
            page: n.page,
            playing: n.playing.into_iter().map(Into::into).collect(),
        }
    }
}

/// Why nothing is being recorded, tagged by `type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Trouble"))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TroubleDto {
    WriteFailed,
    ClockBehind { until_ms: i64 },
}

impl From<Trouble> for TroubleDto {
    fn from(t: Trouble) -> Self {
        match t {
            Trouble::WriteFailed => TroubleDto::WriteFailed,
            Trouble::ClockBehind { until_ms } => TroubleDto::ClockBehind { until_ms },
        }
    }
}

/// The `live` event payload.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Live"))]
pub struct LiveDto {
    /// Stored time before this is final: query stats with `until_ms` = this.
    pub settled_ms: i64,
    pub now_ms: i64,
    /// Live time from `settled_ms` on, per day.
    pub days: Vec<LiveDayDto>,
    pub now: Option<LiveNowDto>,
    /// Set while nothing is being recorded.
    pub trouble: Option<TroubleDto>,
}

impl From<LiveOverlay> for LiveDto {
    fn from(o: LiveOverlay) -> Self {
        Self {
            settled_ms: o.settled_ms,
            now_ms: o.now_ms,
            days: o.days.into_iter().map(Into::into).collect(),
            now: o.now.map(Into::into),
            trouble: o.trouble.map(Into::into),
        }
    }
}
