//! The payload of the `live` event. The TypeScript types are generated from
//! these (`ts_types.rs`).

use serde::Serialize;
use tracker_core::model::{AwayReason, State};
use tracker_core::stats::{
    LiveBar, LiveBlocks, LiveDay, LiveNow, LiveOverlay, LiveRow, LiveTotals, NowLabel,
};

use crate::commands::{BlockArg, RangeDto, StripBarDto, StripStateDto};

/// Live time per state in ms; `pending_ms` is tentative used time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LiveTotals"))]
pub struct LiveTotalsDto {
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub pending_ms: i64,
    pub away_ms: i64,
    pub desktop_ms: i64,
}

impl From<LiveTotals> for LiveTotalsDto {
    fn from(t: LiveTotals) -> Self {
        Self {
            active_ms: t.active_ms,
            passive_ms: t.passive_ms,
            afk_ms: t.afk_ms,
            pending_ms: t.pending_ms,
            away_ms: t.away_ms,
            desktop_ms: t.desktop_ms,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LiveBlocks"))]
pub struct LiveBlocksDto {
    pub browser: LiveTotalsDto,
    pub games: LiveTotalsDto,
    pub apps: LiveTotalsDto,
}

impl From<LiveBlocks> for LiveBlocksDto {
    fn from(b: LiveBlocks) -> Self {
        Self {
            browser: b.browser.into(),
            games: b.games.into(),
            apps: b.apps.into(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LiveBackground"))]
pub struct LiveBackgroundDto {
    pub watch_ms: i64,
    pub audio_ms: i64,
}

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

/// Live used time of a site (`key`: registrable domain) or page (`key`:
/// normalized URL); `current` is the one in front, whose row ticks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LiveRow"))]
pub struct LiveRowDto {
    pub key: String,
    pub used_ms: i64,
    pub current: bool,
}

impl From<LiveRow> for LiveRowDto {
    fn from(r: LiveRow) -> Self {
        Self {
            key: r.key,
            used_ms: r.used_ms,
            current: r.current,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LiveDay"))]
pub struct LiveDayDto {
    pub day: String,
    pub range: RangeDto,
    pub summary: LiveTotalsDto,
    pub blocks: LiveBlocksDto,
    /// Live time in the background layers (task 5.6.1).
    pub background: LiveBackgroundDto,
    pub bars: Vec<StripBarDto>,
    /// Browser block sites with live time (task 4.10).
    pub sites: Vec<LiveRowDto>,
    /// Their pages, only while the dashboard shows Detailed.
    pub pages: Vec<LiveRowDto>,
}

impl From<LiveDay> for LiveDayDto {
    fn from(d: LiveDay) -> Self {
        Self {
            day: d.day.format("%Y-%m-%d").to_string(),
            range: d.range.into(),
            summary: d.summary.into(),
            blocks: d.blocks.into(),
            background: LiveBackgroundDto {
                watch_ms: d.background.watch_ms,
                audio_ms: d.background.audio_ms,
            },
            bars: d.bars.into_iter().map(Into::into).collect(),
            sites: d.sites.into_iter().map(Into::into).collect(),
            pages: d.pages.into_iter().map(Into::into).collect(),
        }
    }
}

/// What the time in front counts as (SPEC §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "FocusState"))]
#[serde(rename_all = "snake_case")]
pub enum StateDto {
    Active,
    Passive,
    Afk,
    Away,
}

impl From<State> for StateDto {
    fn from(v: State) -> Self {
        match v {
            State::Active => StateDto::Active,
            State::Passive => StateDto::Passive,
            State::Afk => StateDto::Afk,
            State::Away => StateDto::Away,
        }
    }
}

/// Why the owner is away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AwayReason"))]
#[serde(rename_all = "snake_case")]
pub enum AwayReasonDto {
    Lock,
    Sleep,
    Shutdown,
    Disconnect,
    Unknown,
}

impl From<AwayReason> for AwayReasonDto {
    fn from(v: AwayReason) -> Self {
        match v {
            AwayReason::Lock => AwayReasonDto::Lock,
            AwayReason::Sleep => AwayReasonDto::Sleep,
            AwayReason::Shutdown => AwayReasonDto::Shutdown,
            AwayReason::Disconnect => AwayReasonDto::Disconnect,
            AwayReason::Unknown => AwayReasonDto::Unknown,
        }
    }
}

/// What is in front, tagged by `type`; only names, never titles.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "NowLabel"))]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NowLabelDto {
    App { name: String },
    Alias { name: String },
    Private,
    Desktop,
    Away { reason: AwayReasonDto },
}

impl From<NowLabel> for NowLabelDto {
    fn from(l: NowLabel) -> Self {
        match l {
            NowLabel::App(name) => NowLabelDto::App { name },
            NowLabel::Alias(name) => NowLabelDto::Alias { name },
            NowLabel::Private => NowLabelDto::Private,
            NowLabel::Desktop => NowLabelDto::Desktop,
            NowLabel::Away(r) => NowLabelDto::Away { reason: r.into() },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "LiveNow"))]
pub struct LiveNowDto {
    pub label: NowLabelDto,
    /// The site with a browser in front (registrable domain, task 4.6.1).
    pub site: Option<String>,
    pub state: StateDto,
    pub since_ms: i64,
    /// Start of the shown pending time, if any.
    pub pending_since_ms: Option<i64>,
    /// The dashboard row in front (task 4.10.4): ids and domains only.
    pub row: Option<NowRowDto>,
    /// The page in front (URL), only while the dashboard shows Detailed.
    pub page: Option<String>,
}

/// A dashboard row: its block and its key as the UI keys top entries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "NowRow"))]
pub struct NowRowDto {
    pub block: BlockArg,
    pub key: String,
}

impl From<LiveNow> for LiveNowDto {
    fn from(n: LiveNow) -> Self {
        Self {
            label: n.label.into(),
            site: n.site,
            state: n.state.into(),
            since_ms: n.since_ms,
            pending_since_ms: n.pending_since_ms,
            row: n.row.map(|(block, key)| NowRowDto {
                block: block.into(),
                key,
            }),
            page: n.page,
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
}

impl From<LiveOverlay> for LiveDto {
    fn from(o: LiveOverlay) -> Self {
        Self {
            settled_ms: o.settled_ms,
            now_ms: o.now_ms,
            days: o.days.into_iter().map(Into::into).collect(),
            now: o.now.map(Into::into),
        }
    }
}
