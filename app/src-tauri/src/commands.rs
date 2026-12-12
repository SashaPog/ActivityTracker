//! Tauri commands (SPEC §9.9): typed arguments and results for the UI, and the
//! shared `{code, message}` error. TS wrappers live in `app/src/api/`.
//!
//! The pure parts (argument resolution and result mapping) take plain values
//! so they can be tested without a running app.

use std::sync::MutexGuard;

use chrono::{Local, NaiveDate, TimeZone};
use rusqlite::Connection;
use serde::ser::SerializeStruct;
use serde::{Deserialize, Serialize, Serializer};
use tauri::State;
use tracker_core::db::settings::{AfkThresholds, MAX_AFK_S, MIN_AFK_S};
use tracker_core::model::{AliasId, AppId, AppKind, PassivePolicy};
use tracker_core::stats::range::DayKey;
use tracker_core::stats::{
    self, Block, BlockTotals, Blocks, DetailEntry, StripBar, StripState, Summary, TimeRange,
    TopEntry, TopKey,
};

use crate::Tracker;

/// Most entries `stats_top` and `stats_block_detail` return in one call
/// (Detailed lists grow by 20 with "show more", task 4.9).
pub const MAX_TOP_LIMIT: u32 = 500;

/// Most days `stats_strips` returns in one call (a month).
pub const MAX_STRIP_DAYS: usize = 31;

/// Error returned by every command, serialized as `{code, message}`.
///
/// Messages never contain titles, URLs or rule patterns (SPEC §10).
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    /// The UI passed a value the command does not accept.
    #[error("{0}")]
    InvalidArgument(String),
    /// A database call failed.
    #[error("{0}")]
    Db(String),
    /// A bug or broken invariant inside the app.
    #[error("{0}")]
    Internal(String),
}

impl CommandError {
    /// The stable `code` the UI switches on.
    pub const fn code(&self) -> &'static str {
        match self {
            CommandError::InvalidArgument(_) => "invalid_argument",
            CommandError::Db(_) => "db",
            CommandError::Internal(_) => "internal",
        }
    }
}

impl Serialize for CommandError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("CommandError", 2)?;
        s.serialize_field("code", self.code())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}

impl From<tracker_core::Error> for CommandError {
    fn from(e: tracker_core::Error) -> Self {
        match e {
            tracker_core::Error::Db(_) | tracker_core::Error::SchemaTooNew { .. } => {
                CommandError::Db(e.to_string())
            }
            tracker_core::Error::NotFound(_) | tracker_core::Error::InvalidSetting { .. } => {
                CommandError::InvalidArgument(e.to_string())
            }
            _ => CommandError::Internal(e.to_string()),
        }
    }
}

type CmdResult<T> = Result<T, CommandError>;

fn lock_reader(tracker: &Tracker) -> CmdResult<MutexGuard<'_, Connection>> {
    tracker
        .reader
        .lock()
        .map_err(|_| CommandError::Internal("reader lock poisoned".into()))
}

// ---------------------------------------------------------------------------
// Arguments
// ---------------------------------------------------------------------------

/// A stats range (SPEC §9.9): explicit `{from_ms, to_ms}`, or the day, week
/// or month containing a `DayKey` (`"YYYY-MM-DD"`), resolved in the local
/// time zone with `day_start_hour` (SPEC §5.2).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RangeArg {
    Ms { from_ms: i64, to_ms: i64 },
    Day { day: String },
    Week { day: String },
    Month { day: String },
}

/// A dashboard block (SPEC §9.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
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

/// An app kind (`apps.kind`, SPEC §4.2) as the UI sends and gets it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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
pub struct AfkThresholdsDto {
    pub default_s: u32,
    pub browser_s: u32,
    pub game_s: u32,
}

/// One seen app in Settings → Tracking (SPEC §9.7).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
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

fn parse_day(day: &str) -> CmdResult<DayKey> {
    day.parse::<NaiveDate>()
        .map_err(|_| CommandError::InvalidArgument("invalid day: expected YYYY-MM-DD".into()))
}

fn format_day(day: DayKey) -> String {
    day.format("%Y-%m-%d").to_string()
}

/// Resolves `arg` to UTC epoch ms in `tz` with `day_start_hour`.
pub fn resolve_range<Tz: TimeZone>(
    arg: &RangeArg,
    tz: &Tz,
    day_start_hour: u32,
) -> CmdResult<TimeRange> {
    let range = match arg {
        RangeArg::Ms { from_ms, to_ms } => {
            if from_ms > to_ms {
                return Err(CommandError::InvalidArgument(
                    "range ends before it starts".into(),
                ));
            }
            TimeRange {
                from_ms: *from_ms,
                to_ms: *to_ms,
            }
        }
        RangeArg::Day { day } => stats::day_range(tz, parse_day(day)?, day_start_hour)?,
        RangeArg::Week { day } => stats::week_range(tz, parse_day(day)?, day_start_hour)?,
        RangeArg::Month { day } => stats::month_range(tz, parse_day(day)?, day_start_hour)?,
    };
    Ok(range)
}

/// `range` cut at `until_ms` (task 3.5.1): the UI asks for stored time up to
/// the live snapshot's settled point and adds live time after it. The cut
/// range never ends before it starts.
pub fn clip_until(range: TimeRange, until_ms: Option<i64>) -> TimeRange {
    match until_ms {
        Some(u) => TimeRange {
            from_ms: range.from_ms,
            to_ms: range.to_ms.min(u).max(range.from_ms),
        },
        None => range,
    }
}

fn check_limit(limit: u32) -> CmdResult<u32> {
    if limit <= MAX_TOP_LIMIT {
        Ok(limit)
    } else {
        Err(CommandError::InvalidArgument(format!(
            "limit must be at most {MAX_TOP_LIMIT}"
        )))
    }
}

// ---------------------------------------------------------------------------
// Results
// ---------------------------------------------------------------------------

/// A resolved range, `[from_ms, to_ms)` in UTC epoch ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct RangeDto {
    pub from_ms: i64,
    pub to_ms: i64,
}

impl From<TimeRange> for RangeDto {
    fn from(r: TimeRange) -> Self {
        Self {
            from_ms: r.from_ms,
            to_ms: r.to_ms,
        }
    }
}

/// `stats_summary` result: `main`-layer totals per state in ms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SummaryDto {
    pub range: RangeDto,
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
    fn new(range: TimeRange, s: Summary) -> Self {
        Self {
            range: range.into(),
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
pub struct BackgroundDto {
    pub range: RangeDto,
    pub watch_ms: i64,
    pub audio_ms: i64,
}

/// One block's time per state in ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct BlockTotalsDto {
    /// Active ("played" for games).
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    /// Used time: active + passive + AFK ("open" for games).
    pub used_ms: i64,
}

impl From<BlockTotals> for BlockTotalsDto {
    fn from(t: BlockTotals) -> Self {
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
pub struct BlocksDto {
    pub range: RangeDto,
    pub browser: BlockTotalsDto,
    pub games: BlockTotalsDto,
    pub apps: BlockTotalsDto,
}

impl BlocksDto {
    fn new(range: TimeRange, b: Blocks) -> Self {
        Self {
            range: range.into(),
            browser: b.browser.into(),
            games: b.games.into(),
            apps: b.apps.into(),
        }
    }
}

/// What a top entry groups, tagged by `type` (also the key the UI sends to
/// `stats_block_detail`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
pub struct DetailDto {
    pub range: RangeDto,
    pub entries: Vec<DetailEntryDto>,
    /// Entries before the limit ("show more").
    pub total: usize,
}

/// One `stats_top` row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TopEntryDto {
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

/// `settings_get` result: the settings the UI needs (SPEC §9.7); more keys
/// arrive with the Settings screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SettingsDto {
    /// Hour (0–23) at which a day starts (SPEC §5.2).
    pub day_start_hour: u32,
    /// Every dashboard duration shows seconds (task 4.10.1).
    pub show_seconds: bool,
    /// Passive time ends this many hours after the last input (§4.2.1).
    pub passive_cap_h: u32,
    /// Seconds without input before time is idle, per app kind (§4.2).
    pub afk: AfkThresholdsDto,
}

/// What a strip bar shows (SPEC §9.2 day strip).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum StripStateDto {
    Active,
    Passive,
    Afk,
    Away,
    /// No app in front (desktop, shell, a minimized window); not used time.
    Desktop,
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
pub struct DayStripDto {
    pub day: String,
    pub range: RangeDto,
    pub bars: Vec<StripBarDto>,
}

/// `stats_strips` result: one strip per day overlapping the range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StripsDto {
    pub range: RangeDto,
    pub days: Vec<DayStripDto>,
}

/// `stats_top` result.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TopDto {
    pub range: RangeDto,
    pub entries: Vec<TopEntryDto>,
    /// Entries before the limit ("+ N more" = `total - entries.length`).
    pub total: usize,
}

// ---------------------------------------------------------------------------
// Query logic (testable with any connection and zone)
// ---------------------------------------------------------------------------

fn summary_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<SummaryDto> {
    let r = resolve_range(range, tz, tracker_core::db::settings::day_start_hour(conn)?)?;
    Ok(SummaryDto::new(
        r,
        stats::stats_summary(conn, clip_until(r, until))?,
    ))
}

fn background_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<BackgroundDto> {
    let r = resolve_range(range, tz, tracker_core::db::settings::day_start_hour(conn)?)?;
    let b = stats::stats_background(conn, clip_until(r, until))?;
    Ok(BackgroundDto {
        range: r.into(),
        watch_ms: b.watch_ms,
        audio_ms: b.audio_ms,
    })
}

fn blocks_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<BlocksDto> {
    let r = resolve_range(range, tz, tracker_core::db::settings::day_start_hour(conn)?)?;
    Ok(BlocksDto::new(
        r,
        stats::stats_blocks(conn, clip_until(r, until))?,
    ))
}

fn top_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    range: &RangeArg,
    until: Option<i64>,
    block: BlockArg,
    limit: u32,
) -> CmdResult<TopDto> {
    let limit = check_limit(limit)?;
    let r = resolve_range(range, tz, tracker_core::db::settings::day_start_hour(conn)?)?;
    let top = stats::stats_top(conn, clip_until(r, until), block.into(), limit)?;
    Ok(TopDto {
        range: r.into(),
        entries: top.entries.into_iter().map(Into::into).collect(),
        total: top.total,
    })
}

fn detail_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    range: &RangeArg,
    until: Option<i64>,
    block: BlockArg,
    key: TopKeyDto,
    limit: u32,
) -> CmdResult<DetailDto> {
    let limit = check_limit(limit)?;
    let r = resolve_range(range, tz, tracker_core::db::settings::day_start_hour(conn)?)?;
    let list =
        stats::stats_block_detail(conn, clip_until(r, until), block.into(), &key.into(), limit)?;
    Ok(DetailDto {
        range: r.into(),
        entries: list.entries.into_iter().map(Into::into).collect(),
        total: list.total,
    })
}

fn strips_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<StripsDto> {
    let hour = tracker_core::db::settings::day_start_hour(conn)?;
    let r = resolve_range(range, tz, hour)?;
    let days = stats::days_in(tz, r, hour, MAX_STRIP_DAYS)?.ok_or_else(|| {
        CommandError::InvalidArgument(format!("range spans more than {MAX_STRIP_DAYS} days"))
    })?;
    let days = days
        .into_iter()
        .map(|(day, day_r)| {
            let clipped = clip_until(
                TimeRange {
                    from_ms: day_r.from_ms.max(r.from_ms),
                    to_ms: day_r.to_ms.min(r.to_ms),
                },
                until,
            );
            Ok(DayStripDto {
                day: format_day(day),
                range: day_r.into(),
                bars: stats::day_strip(conn, clipped)?
                    .into_iter()
                    .map(Into::into)
                    .collect(),
            })
        })
        .collect::<CmdResult<Vec<_>>>()?;
    Ok(StripsDto {
        range: r.into(),
        days,
    })
}

fn set_app_kind_in(conn: &Connection, id: i64, kind: Option<AppKindArg>) -> CmdResult<()> {
    tracker_core::db::set_app_kind(conn, AppId(id), kind.map(Into::into))?;
    Ok(())
}

fn check_passive_cap(hours: u32) -> CmdResult<u32> {
    let max = tracker_core::db::settings::MAX_PASSIVE_CAP_H;
    if (1..=max).contains(&hours) {
        Ok(hours)
    } else {
        Err(CommandError::InvalidArgument(format!(
            "hours must be 1..={max}"
        )))
    }
}

fn check_afk_s(seconds: u32) -> CmdResult<u32> {
    if (MIN_AFK_S..=MAX_AFK_S).contains(&seconds) {
        Ok(seconds)
    } else {
        Err(CommandError::InvalidArgument(format!(
            "seconds must be {MIN_AFK_S}..={MAX_AFK_S}"
        )))
    }
}

fn set_afk_thresholds_in(conn: &Connection, t: AfkThresholdsDto) -> CmdResult<()> {
    let t = AfkThresholds {
        default_s: check_afk_s(t.default_s)?,
        browser_s: check_afk_s(t.browser_s)?,
        game_s: check_afk_s(t.game_s)?,
    };
    tracker_core::db::settings::set_afk_thresholds(conn, t)?;
    Ok(())
}

fn update_app_in(
    conn: &Connection,
    id: i64,
    threshold_s: Option<u32>,
    policy: Option<PolicyArg>,
) -> CmdResult<()> {
    let threshold_s = threshold_s.map(check_afk_s).transpose()?;
    tracker_core::db::set_app_idle(conn, AppId(id), threshold_s, policy.map(Into::into))?;
    Ok(())
}

/// The app list is sorted by use over this long.
const APPS_USED_OVER_MS: i64 = 30 * 24 * 3_600_000;

fn apps_in(conn: &Connection, now_ms: i64) -> CmdResult<Vec<AppDto>> {
    let afk = tracker_core::db::settings::afk_thresholds(conn)?;
    let apps = tracker_core::db::list_apps(conn, now_ms.saturating_sub(APPS_USED_OVER_MS))?;
    Ok(apps
        .into_iter()
        .map(|a| AppDto {
            id: a.id.0,
            name: a.display_name.unwrap_or_else(|| a.exe_name.clone()),
            exe_name: a.exe_name,
            kind: a.kind.into(),
            kind_manual: a.kind_manual,
            auto_kind: a.auto_kind.into(),
            threshold_s: a.threshold_s,
            policy: a.policy.map(Into::into),
            default_threshold_s: afk.for_kind(a.kind),
            default_policy: PassivePolicy::for_kind(a.kind).into(),
        })
        .collect())
}

fn settings_in(conn: &Connection) -> CmdResult<SettingsDto> {
    let afk = tracker_core::db::settings::afk_thresholds(conn)?;
    Ok(SettingsDto {
        day_start_hour: tracker_core::db::settings::day_start_hour(conn)?,
        show_seconds: tracker_core::db::settings::dashboard_show_seconds(conn)?,
        passive_cap_h: tracker_core::db::settings::passive_cap_h(conn)?,
        afk: AfkThresholdsDto {
            default_s: afk.default_s,
            browser_s: afk.browser_s,
            game_s: afk.game_s,
        },
    })
}

fn current_day_in<Tz: TimeZone>(conn: &Connection, tz: &Tz, now_ms: i64) -> CmdResult<String> {
    let hour = tracker_core::db::settings::day_start_hour(conn)?;
    Ok(format_day(stats::day_of(tz, now_ms, hour)?))
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// `main`-layer totals per state in `range`, up to `until_ms` if given
/// (the live snapshot's settled point; the result's `range` stays whole).
#[tauri::command]
pub fn stats_summary(
    tracker: State<'_, Tracker>,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<SummaryDto> {
    let conn = lock_reader(&tracker)?;
    summary_in(&conn, &Local, &range, until_ms)
}

/// Background totals in `range` (SPEC §8).
#[tauri::command]
pub fn stats_background(
    tracker: State<'_, Tracker>,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<BackgroundDto> {
    let conn = lock_reader(&tracker)?;
    background_in(&conn, &Local, &range, until_ms)
}

/// Totals per dashboard block (Browser, Games, Apps) in `range`.
#[tauri::command]
pub fn stats_blocks(
    tracker: State<'_, Tracker>,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<BlocksDto> {
    let conn = lock_reader(&tracker)?;
    blocks_in(&conn, &Local, &range, until_ms)
}

/// The top `limit` (at most [`MAX_TOP_LIMIT`]) entries of `block` in `range`.
#[tauri::command]
pub fn stats_top(
    tracker: State<'_, Tracker>,
    range: RangeArg,
    until_ms: Option<i64>,
    block: BlockArg,
    limit: u32,
) -> CmdResult<TopDto> {
    let conn = lock_reader(&tracker)?;
    top_in(&conn, &Local, &range, until_ms, block, limit)
}

/// What the top entry `key` of `block` holds in `range` (Detailed, task
/// 4.9): a site's pages/videos or an app's window titles, at most `limit`
/// (≤ [`MAX_TOP_LIMIT`]). Alias and private entries have none.
#[tauri::command]
pub fn stats_block_detail(
    tracker: State<'_, Tracker>,
    range: RangeArg,
    until_ms: Option<i64>,
    block: BlockArg,
    key: TopKeyDto,
    limit: u32,
) -> CmdResult<DetailDto> {
    let conn = lock_reader(&tracker)?;
    detail_in(&conn, &Local, &range, until_ms, block, key, limit)
}

/// One day strip per day overlapping `range` (at most [`MAX_STRIP_DAYS`]):
/// `main`-layer time as bars colored by state.
#[tauri::command]
pub fn stats_strips(
    tracker: State<'_, Tracker>,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<StripsDto> {
    let conn = lock_reader(&tracker)?;
    strips_in(&conn, &Local, &range, until_ms)
}

/// The `DayKey` (`"YYYY-MM-DD"`) the current moment belongs to, honouring
/// `day_start_hour`: the starting point for day navigation.
#[tauri::command]
pub fn stats_current_day(tracker: State<'_, Tracker>) -> CmdResult<String> {
    let conn = lock_reader(&tracker)?;
    current_day_in(&conn, &Local, Local::now().timestamp_millis())
}

/// The settings the UI needs, e.g. `day_start_hour` for the "day starts at"
/// hint next to the date.
#[tauri::command]
pub fn settings_get(tracker: State<'_, Tracker>) -> CmdResult<SettingsDto> {
    let conn = lock_reader(&tracker)?;
    settings_in(&conn)
}

/// Settings → General → "Show seconds" on the dashboard (task 4.10.1).
#[tauri::command]
pub fn settings_set_show_seconds(tracker: State<'_, Tracker>, on: bool) -> CmdResult<()> {
    // The reader is read-only; a short-lived writer is fine for a rare edit.
    let conn = tracker_core::db::open(&tracker.db_path)?;
    tracker_core::db::settings::set_dashboard_show_seconds(&conn, on)?;
    Ok(())
}

/// Settings → Tracking → "Passive limit" (SPEC §4.2.1), applied at once.
#[tauri::command]
pub fn settings_set_passive_cap(tracker: State<'_, Tracker>, hours: u32) -> CmdResult<()> {
    let hours = check_passive_cap(hours)?;
    let conn = tracker_core::db::open(&tracker.db_path)?;
    tracker_core::db::settings::set_passive_cap_h(&conn, hours)?;
    let rt = tracker
        .runtime
        .lock()
        .map_err(|_| CommandError::Internal("tracker lock poisoned".into()))?;
    if let Some(rt) = rt.as_ref() {
        rt.set_passive_cap_hours(hours);
    }
    Ok(())
}

/// Settings → Tracking → AFK thresholds (SPEC §4.2). The collector reads
/// them again at its next flush, within 10 s.
#[tauri::command]
pub fn settings_set_afk(tracker: State<'_, Tracker>, afk: AfkThresholdsDto) -> CmdResult<()> {
    let conn = tracker_core::db::open(&tracker.db_path)?;
    set_afk_thresholds_in(&conn, afk)
}

/// Every seen app with its kind, threshold and policy, most used first.
#[tauri::command]
pub fn apps_list(tracker: State<'_, Tracker>) -> CmdResult<Vec<AppDto>> {
    let conn = lock_reader(&tracker)?;
    apps_in(&conn, Local::now().timestamp_millis())
}

/// Sets an app's own AFK threshold and passive policy; `null` uses its
/// kind's. In effect within 10 s, like [`settings_set_afk`].
#[tauri::command]
pub fn app_update(
    tracker: State<'_, Tracker>,
    id: i64,
    threshold_s: Option<u32>,
    policy: Option<PolicyArg>,
) -> CmdResult<()> {
    let conn = tracker_core::db::open(&tracker.db_path)?;
    update_app_in(&conn, id, threshold_s, policy)
}

/// Sets an app's kind by hand, or with `kind: null` hands it back to
/// automatic detection (SPEC §4.2).
#[tauri::command]
pub fn app_set_kind(
    tracker: State<'_, Tracker>,
    id: i64,
    kind: Option<AppKindArg>,
) -> CmdResult<()> {
    // The reader is read-only; a short-lived writer is fine for a rare edit
    // (WAL lets it run next to the collector's connection).
    let conn = tracker_core::db::open(&tracker.db_path)?;
    set_app_kind_in(&conn, id, kind)
}

/// The Data page of Settings (SPEC §9.7): where the database is, how big
/// it is (with its WAL file) and the app version.
#[derive(Debug, Clone, Serialize)]
pub struct DataInfoDto {
    pub db_path: String,
    pub db_bytes: u64,
    pub version: String,
}

/// The database file plus its `-wal` file, in bytes (missing files count 0).
fn db_bytes(path: &std::path::Path) -> u64 {
    let mut wal = path.as_os_str().to_owned();
    wal.push("-wal");
    [path.to_path_buf(), std::path::PathBuf::from(wal)]
        .iter()
        .filter_map(|p| std::fs::metadata(p).ok())
        .map(|m| m.len())
        .sum()
}

#[tauri::command]
pub fn data_info(app: tauri::AppHandle, tracker: State<'_, Tracker>) -> DataInfoDto {
    DataInfoDto {
        db_path: tracker.db_path.display().to_string(),
        db_bytes: db_bytes(&tracker.db_path),
        version: app.package_info().version.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;
    use serde_json::json;

    use super::*;

    const MIN: i64 = 60_000;
    const HOUR: i64 = 60 * MIN;

    fn utc2() -> FixedOffset {
        FixedOffset::east_opt(2 * 3600).expect("offset")
    }

    fn day(d: &str) -> RangeArg {
        RangeArg::Day { day: d.into() }
    }

    /// 2026-12-09 04:00 at UTC+2 (the default day start), in UTC ms.
    fn dec9_start() -> i64 {
        stats::day_range(
            &utc2(),
            NaiveDate::from_ymd_opt(2026, 12, 9).expect("date"),
            4,
        )
        .expect("range")
        .from_ms
    }

    #[test]
    fn range_args_deserialize_from_tagged_json() {
        let ms: RangeArg =
            serde_json::from_value(json!({"kind": "ms", "from_ms": 1, "to_ms": 2})).expect("ms");
        assert_eq!(
            ms,
            RangeArg::Ms {
                from_ms: 1,
                to_ms: 2
            }
        );
        let d: RangeArg =
            serde_json::from_value(json!({"kind": "week", "day": "2026-12-09"})).expect("week");
        assert_eq!(
            d,
            RangeArg::Week {
                day: "2026-12-09".into()
            }
        );
        assert!(serde_json::from_value::<RangeArg>(json!({"kind": "year", "day": "x"})).is_err());
        let b: BlockArg = serde_json::from_value(json!("apps")).expect("block");
        assert_eq!(b, BlockArg::Apps);
    }

    #[test]
    fn day_ranges_use_the_zone_and_day_start_hour() {
        let r = resolve_range(&day("2026-12-09"), &utc2(), 4).expect("day");
        assert_eq!(r.from_ms, dec9_start());
        assert_eq!(r.len_ms(), 24 * HOUR);
        let w = resolve_range(
            &RangeArg::Week {
                day: "2026-12-09".into(),
            },
            &utc2(),
            4,
        )
        .expect("week");
        assert_eq!(w.len_ms(), 7 * 24 * HOUR);
        let m = resolve_range(
            &RangeArg::Month {
                day: "2026-12-09".into(),
            },
            &utc2(),
            4,
        )
        .expect("month");
        assert_eq!(m.len_ms(), 31 * 24 * HOUR);
    }

    #[test]
    fn bad_arguments_are_invalid_argument_errors() {
        for bad in ["2026-13-01", "yesterday", ""] {
            let e = resolve_range(&day(bad), &utc2(), 4).expect_err("bad day");
            assert_eq!(e.code(), "invalid_argument");
        }
        let e = resolve_range(
            &RangeArg::Ms {
                from_ms: 10,
                to_ms: 5,
            },
            &utc2(),
            4,
        )
        .expect_err("inverted");
        assert_eq!(e.code(), "invalid_argument");
        assert_eq!(
            check_limit(MAX_TOP_LIMIT + 1).expect_err("limit").code(),
            "invalid_argument"
        );
        assert_eq!(check_limit(MAX_TOP_LIMIT).expect("max"), MAX_TOP_LIMIT);
    }

    #[test]
    fn errors_serialize_as_code_and_message() {
        let e = CommandError::InvalidArgument("limit must be at most 100".into());
        assert_eq!(
            serde_json::to_value(&e).expect("json"),
            json!({"code": "invalid_argument", "message": "limit must be at most 100"})
        );
        let db: CommandError = tracker_core::Error::Db(rusqlite::Error::InvalidQuery).into();
        assert_eq!(db.code(), "db");
        let internal: CommandError = tracker_core::Error::Invariant("x".into()).into();
        assert_eq!(internal.code(), "internal");
    }

    #[test]
    fn summary_and_top_return_typed_rows_for_the_day() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let start = dec9_start();
        let code = tracker_core::db::upsert_app(&conn, "code.exe", None, 0).expect("app");
        let chrome = tracker_core::db::upsert_app(&conn, "chrome.exe", None, 0).expect("app");
        conn.execute_batch(&format!(
            "INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES \
             ({a}, {b}, 'active', {code}), \
             ({b}, {c}, 'afk', {code}), \
             ({c}, {d}, 'active', {chrome}), \
             ({d}, {e}, 'active', NULL);",
            a = start - HOUR, // 1 h before the day: clipped away
            b = start + HOUR,
            c = start + HOUR + 10 * MIN,
            d = start + 2 * HOUR,
            e = start + 2 * HOUR + MIN,
            code = code.0,
            chrome = chrome.0,
        ))
        .expect("segments");

        let summary = summary_in(&conn, &utc2(), &day("2026-12-09"), None).expect("summary");
        assert_eq!(
            summary,
            SummaryDto {
                range: RangeDto {
                    from_ms: start,
                    to_ms: start + 24 * HOUR
                },
                active_ms: HOUR + 50 * MIN,
                passive_ms: 0,
                afk_ms: 10 * MIN,
                away_ms: 0,
                desktop_ms: MIN,
                used_ms: 2 * HOUR,
            }
        );
        assert_eq!(
            summary.used_ms,
            summary.active_ms + summary.passive_ms + summary.afk_ms
        );

        let blocks = blocks_in(&conn, &utc2(), &day("2026-12-09"), None).expect("blocks");
        assert_eq!(
            serde_json::to_value(blocks).expect("json"),
            json!({
                "range": {"from_ms": start, "to_ms": start + 24 * HOUR},
                "browser": {"active_ms": 50 * MIN, "passive_ms": 0, "afk_ms": 0, "used_ms": 50 * MIN},
                "games": {"active_ms": 0, "passive_ms": 0, "afk_ms": 0, "used_ms": 0},
                "apps": {"active_ms": HOUR, "passive_ms": 0, "afk_ms": 10 * MIN, "used_ms": HOUR + 10 * MIN}
            })
        );

        // chrome.exe is a browser, so the Apps block leaves it out; desktop
        // time is in no block.
        let top =
            top_in(&conn, &utc2(), &day("2026-12-09"), None, BlockArg::Apps, 10).expect("top");
        assert_eq!(
            serde_json::to_value(&top.entries).expect("json"),
            json!([
                {
                    "key": {"type": "app", "id": code.0},
                    "name": "code.exe",
                    "exe_name": "code.exe",
                    "active_ms": HOUR,
                    "passive_ms": 0,
                    "afk_ms": 10 * MIN,
                    "used_ms": HOUR + 10 * MIN
                }
            ])
        );
    }

    #[test]
    fn app_kind_can_be_set_by_hand_and_reset() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let aion = tracker_core::db::upsert_app(&conn, "aion2.exe", None, 0).expect("app");
        let kind: Option<AppKindArg> = serde_json::from_value(json!("browser")).expect("kind");
        set_app_kind_in(&conn, aion.0, kind).expect("set");
        let row = || -> (String, bool) {
            conn.query_row(
                "SELECT kind, kind_manual FROM apps WHERE id = ?1",
                [aion.0],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .expect("row")
        };
        assert_eq!(row(), ("browser".into(), true));
        let none: Option<AppKindArg> = serde_json::from_value(json!(null)).expect("null");
        set_app_kind_in(&conn, aion.0, none).expect("reset");
        assert_eq!(row(), ("game".into(), false));
        assert_eq!(
            set_app_kind_in(&conn, 999, None)
                .expect_err("missing")
                .code(),
            "invalid_argument"
        );
    }

    #[test]
    fn apps_are_listed_with_their_own_and_inherited_rules() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let aion = tracker_core::db::upsert_app(&conn, "aion2.exe", None, 0).expect("app");
        let afk = AfkThresholdsDto {
            default_s: 180,
            browser_s: 300,
            game_s: 90,
        };
        set_afk_thresholds_in(&conn, afk).expect("thresholds");
        let policy: PolicyArg = serde_json::from_value(json!("none")).expect("policy");
        update_app_in(&conn, aion.0, Some(30), Some(policy)).expect("update");
        assert_eq!(
            serde_json::to_value(apps_in(&conn, 0).expect("apps")).expect("json"),
            json!([{
                "id": aion.0, "name": "aion2.exe", "exe_name": "aion2.exe",
                "kind": "game", "kind_manual": false, "auto_kind": "game",
                "threshold_s": 30, "policy": "none",
                "default_threshold_s": 90, "default_policy": "mic_only"
            }])
        );
        update_app_in(&conn, aion.0, None, None).expect("inherit");
        let app = apps_in(&conn, 0).expect("apps").remove(0);
        assert_eq!((app.threshold_s, app.policy), (None, None));
        for bad in [0, 29, 1801] {
            let e = update_app_in(&conn, aion.0, Some(bad), None).expect_err("range");
            assert_eq!(e.code(), "invalid_argument");
            let bad = AfkThresholdsDto { game_s: bad, ..afk };
            assert!(set_afk_thresholds_in(&conn, bad).is_err());
        }
    }

    #[test]
    fn background_totals_are_reported_for_a_range() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        conn.execute(
            "INSERT INTO segments (start_ms, end_ms, layer, state) VALUES \
             (0, 5000, 'bg_watch', 'passive'), (1000, 3000, 'bg_audio', 'passive')",
            [],
        )
        .expect("insert");
        let range: RangeArg =
            serde_json::from_value(json!({"kind": "ms", "from_ms": 0, "to_ms": 4000}))
                .expect("range");
        assert_eq!(
            serde_json::to_value(background_in(&conn, &Local, &range, None).expect("stats"))
                .expect("json"),
            json!({
                "range": {"from_ms": 0, "to_ms": 4000},
                "watch_ms": 4000,
                "audio_ms": 2000
            })
        );
    }

    #[test]
    fn the_passive_cap_is_1_to_24_hours() {
        assert_eq!(check_passive_cap(1).expect("min"), 1);
        assert_eq!(check_passive_cap(24).expect("max"), 24);
        for bad in [0, 25] {
            assert_eq!(
                check_passive_cap(bad).expect_err("range").code(),
                "invalid_argument"
            );
        }
    }

    #[test]
    fn settings_report_day_start_hour() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        assert_eq!(
            serde_json::to_value(settings_in(&conn).expect("settings")).expect("json"),
            json!({"day_start_hour": 4, "show_seconds": true, "passive_cap_h": 3,
                "afk": {"default_s": 180, "browser_s": 300, "game_s": 60}})
        );
        conn.execute(
            "INSERT INTO settings (key, value) VALUES ('day_start_hour', '6')",
            [],
        )
        .expect("set");
        assert_eq!(settings_in(&conn).expect("settings").day_start_hour, 6);
    }

    #[test]
    fn current_day_honours_day_start_hour() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let start = dec9_start();
        assert_eq!(
            current_day_in(&conn, &utc2(), start).expect("day"),
            "2026-12-09"
        );
        assert_eq!(
            current_day_in(&conn, &utc2(), start - 1).expect("day"),
            "2026-12-08"
        );
    }

    #[test]
    fn strips_give_one_day_or_seven_with_typed_bars() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let start = dec9_start();
        let code = tracker_core::db::upsert_app(&conn, "code.exe", None, 0).expect("app");
        conn.execute_batch(&format!(
            "INSERT INTO segments (start_ms, end_ms, state, app_id, away_reason) VALUES \
             ({a}, {b}, 'active', {code}, NULL), \
             ({b}, {c}, 'afk', {code}, NULL), \
             ({c}, {d}, 'away', NULL, 'lock'), \
             ({d}, {e}, 'active', NULL, NULL);",
            a = start + HOUR,
            b = start + 2 * HOUR,
            c = start + 2 * HOUR + 10 * MIN,
            d = start + 3 * HOUR,
            e = start + 3 * HOUR + MIN,
            code = code.0,
        ))
        .expect("segments");

        let strips = strips_in(&conn, &utc2(), &day("2026-12-09"), None).expect("strips");
        assert_eq!(
            serde_json::to_value(&strips).expect("json"),
            json!({
                "range": {"from_ms": start, "to_ms": start + 24 * HOUR},
                "days": [{
                    "day": "2026-12-09",
                    "range": {"from_ms": start, "to_ms": start + 24 * HOUR},
                    "bars": [
                        {"start_ms": start + HOUR, "end_ms": start + 2 * HOUR, "state": "active"},
                        {"start_ms": start + 2 * HOUR, "end_ms": start + 2 * HOUR + 10 * MIN, "state": "afk"},
                        {"start_ms": start + 2 * HOUR + 10 * MIN, "end_ms": start + 3 * HOUR, "state": "away"},
                        {"start_ms": start + 3 * HOUR, "end_ms": start + 3 * HOUR + MIN, "state": "desktop"}
                    ]
                }]
            })
        );

        let week = strips_in(
            &conn,
            &utc2(),
            &RangeArg::Week {
                day: "2026-12-09".into(),
            },
            None,
        )
        .expect("week");
        let days: Vec<&str> = week.days.iter().map(|d| d.day.as_str()).collect();
        assert_eq!(
            days,
            [
                "2026-12-07",
                "2026-12-08",
                "2026-12-09",
                "2026-12-10",
                "2026-12-11",
                "2026-12-12",
                "2026-12-13"
            ]
        );
        assert_eq!(week.days[2].bars.len(), 4);
        assert!(
            week.days
                .iter()
                .filter(|d| d.day != "2026-12-09")
                .all(|d| d.bars.is_empty())
        );

        // An ms range clips the bars but keeps the full day range.
        let part = strips_in(
            &conn,
            &utc2(),
            &RangeArg::Ms {
                from_ms: start + 90 * MIN,
                to_ms: start + 2 * HOUR + 5 * MIN,
            },
            None,
        )
        .expect("ms");
        assert_eq!(part.days.len(), 1);
        assert_eq!(part.days[0].range.from_ms, start);
        assert_eq!(
            part.days[0]
                .bars
                .iter()
                .map(|b| (b.start_ms, b.end_ms))
                .collect::<Vec<_>>(),
            [
                (start + 90 * MIN, start + 2 * HOUR),
                (start + 2 * HOUR, start + 2 * HOUR + 5 * MIN)
            ]
        );

        let too_long = strips_in(
            &conn,
            &utc2(),
            &RangeArg::Ms {
                from_ms: start,
                to_ms: start + 40 * 24 * HOUR,
            },
            None,
        )
        .expect_err("too long");
        assert_eq!(too_long.code(), "invalid_argument");
    }

    #[test]
    fn until_ms_cuts_the_queried_time_but_not_the_range() {
        let conn = tracker_core::db::open_in_memory().expect("db");
        let start = dec9_start();
        let code = tracker_core::db::upsert_app(&conn, "code.exe", None, 0).expect("app");
        conn.execute(
            "INSERT INTO segments (start_ms, end_ms, state, app_id) VALUES (?1, ?2, 'active', ?3)",
            rusqlite::params![start, start + HOUR, code.0],
        )
        .expect("segment");
        let until = Some(start + 20 * MIN);
        let s = summary_in(&conn, &utc2(), &day("2026-12-09"), until).expect("summary");
        assert_eq!(s.active_ms, 20 * MIN);
        assert_eq!(s.range.to_ms, start + 24 * HOUR, "the range stays whole");
        let b = blocks_in(&conn, &utc2(), &day("2026-12-09"), until).expect("blocks");
        assert_eq!(b.apps.used_ms, 20 * MIN);
        let top =
            top_in(&conn, &utc2(), &day("2026-12-09"), until, BlockArg::Apps, 5).expect("top");
        assert_eq!(top.entries[0].used_ms, 20 * MIN);
        let detail = detail_in(
            &conn,
            &utc2(),
            &day("2026-12-09"),
            until,
            BlockArg::Apps,
            serde_json::from_value(json!({"type": "app", "id": code.0})).expect("key"),
            20,
        )
        .expect("detail");
        assert_eq!((detail.total, detail.entries[0].used_ms), (1, 20 * MIN));
        assert_eq!(detail.entries[0].title, None);
        let strips = strips_in(&conn, &utc2(), &day("2026-12-09"), until).expect("strips");
        assert_eq!(strips.days[0].bars[0].end_ms, start + 20 * MIN);
        assert_eq!(strips.days[0].range.to_ms, start + 24 * HOUR);
        // Before the range or after it: nothing, or everything.
        let none = summary_in(&conn, &utc2(), &day("2026-12-09"), Some(start - HOUR)).expect("s");
        assert_eq!(none.active_ms, 0);
        let all =
            summary_in(&conn, &utc2(), &day("2026-12-09"), Some(start + 48 * HOUR)).expect("s");
        assert_eq!(all.active_ms, HOUR);
    }
}
