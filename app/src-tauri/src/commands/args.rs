//! What the commands take, and the app and AFK settings they also return. The
//! TypeScript types are generated from these (`ts_types.rs`).

use serde::{Deserialize, Serialize};
use tracker_base::model::{AppKind, PassiveReason};

/// A stats range (SPEC §9.9): explicit `{from_ms, to_ms}`; the day, week or
/// month containing a `DayKey` (`"YYYY-MM-DD"`); or the user's own period from
/// its first to its last day (Custom, SPEC §9.1). Resolved in the local
/// time zone with `day_start_hour` (SPEC §5.2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RangeArg {
    Ms { from_ms: i64, to_ms: i64 },
    Day { day: String },
    Week { day: String },
    Month { day: String },
    Days { first: String, last: String },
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

/// The signals that keep an app passive (`apps.passive_signals`, SPEC §4.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(rename = "PassiveSignals"))]
pub struct SignalsArg {
    pub sound: bool,
    pub video: bool,
    pub fullscreen: bool,
    pub mic: bool,
}

impl SignalsArg {
    fn flags(self) -> [(bool, PassiveReason); 4] {
        [
            (self.sound, PassiveReason::AUDIO),
            (self.video, PassiveReason::VIDEO),
            (self.fullscreen, PassiveReason::FULLSCREEN),
            (self.mic, PassiveReason::MIC),
        ]
    }
}

impl From<SignalsArg> for PassiveReason {
    fn from(s: SignalsArg) -> Self {
        let ticked = s.flags().into_iter().filter(|(on, _)| *on);
        ticked.fold(PassiveReason::NONE, |all, (_, bit)| all | bit)
    }
}

impl From<PassiveReason> for SignalsArg {
    fn from(r: PassiveReason) -> Self {
        Self {
            sound: r.contains(PassiveReason::AUDIO),
            video: r.contains(PassiveReason::VIDEO),
            fullscreen: r.contains(PassiveReason::FULLSCREEN),
            mic: r.contains(PassiveReason::MIC),
        }
    }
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
    /// Its own threshold and signals; `null` uses the defaults below.
    pub threshold_s: Option<u32>,
    pub signals: Option<SignalsArg>,
    /// What its kind gives.
    pub default_threshold_s: u32,
    pub default_signals: SignalsArg,
}
