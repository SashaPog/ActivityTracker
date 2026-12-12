//! What the commands take, and the app and AFK settings they also return. The
//! TypeScript types are generated from these (`ts_types.rs`).

use serde::{Deserialize, Serialize};
use tracker_core::model::{AppKind, PassivePolicy};
use tracker_core::stats::Block;

/// A stats range (SPEC §9.9): explicit `{from_ms, to_ms}`, or the day, week
/// or month containing a `DayKey` (`"YYYY-MM-DD"`), resolved in the local
/// time zone with `day_start_hour` (SPEC §5.2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RangeArg {
    Ms { from_ms: i64, to_ms: i64 },
    Day { day: String },
    Week { day: String },
    Month { day: String },
}

/// A dashboard block (SPEC §9.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "Block"))]
#[serde(rename_all = "snake_case")]
pub enum BlockArg {
    Browser,
    Games,
    Apps,
}

impl From<BlockArg> for Block {
    fn from(b: BlockArg) -> Self {
        match b {
            BlockArg::Browser => Block::Browser,
            BlockArg::Games => Block::Games,
            BlockArg::Apps => Block::Apps,
        }
    }
}

impl From<Block> for BlockArg {
    fn from(b: Block) -> Self {
        match b {
            Block::Browser => BlockArg::Browser,
            Block::Games => BlockArg::Games,
            Block::Apps => BlockArg::Apps,
        }
    }
}

/// An app kind (`apps.kind`, SPEC §4.2) as the UI sends and gets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AppKind"))]
#[serde(rename_all = "snake_case")]
pub enum AppKindArg {
    App,
    Browser,
    Game,
    System,
}

impl From<AppKindArg> for AppKind {
    fn from(k: AppKindArg) -> Self {
        match k {
            AppKindArg::App => AppKind::App,
            AppKindArg::Browser => AppKind::Browser,
            AppKindArg::Game => AppKind::Game,
            AppKindArg::System => AppKind::System,
        }
    }
}

impl From<AppKind> for AppKindArg {
    fn from(k: AppKind) -> Self {
        match k {
            AppKind::App => AppKindArg::App,
            AppKind::Browser => AppKindArg::Browser,
            AppKind::Game => AppKindArg::Game,
            AppKind::System => AppKindArg::System,
        }
    }
}

/// A passive policy (`apps.passive_policy`, SPEC §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PassivePolicy"))]
#[serde(rename_all = "snake_case")]
pub enum PolicyArg {
    All,
    MicOnly,
    None,
}

impl From<PolicyArg> for PassivePolicy {
    fn from(p: PolicyArg) -> Self {
        match p {
            PolicyArg::All => PassivePolicy::All,
            PolicyArg::MicOnly => PassivePolicy::MicOnly,
            PolicyArg::None => PassivePolicy::None,
        }
    }
}

impl From<PassivePolicy> for PolicyArg {
    fn from(p: PassivePolicy) -> Self {
        match p {
            PassivePolicy::All => PolicyArg::All,
            PassivePolicy::MicOnly => PolicyArg::MicOnly,
            PassivePolicy::None => PolicyArg::None,
        }
    }
}

/// The AFK thresholds per kind, in seconds (SPEC §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AfkThresholds"))]
pub struct AfkThresholdsDto {
    pub default_s: u32,
    pub browser_s: u32,
    pub game_s: u32,
}

/// One seen app in Settings → Tracking (SPEC §9.7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "AppInfo"))]
pub struct AppDto {
    pub id: i64,
    pub name: String,
    pub exe_name: String,
    pub kind: AppKindArg,
    pub kind_manual: bool,
    /// What "Automatic" gives.
    pub auto_kind: AppKindArg,
    /// Its own threshold and policy; `null` uses the defaults below.
    pub threshold_s: Option<u32>,
    pub policy: Option<PolicyArg>,
    /// What its kind gives.
    pub default_threshold_s: u32,
    pub default_policy: PolicyArg,
}
