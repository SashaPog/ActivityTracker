//! The dashboard's statistics commands (SPEC §9.9): resolve the range, ask
//! `tracker-stats`, map the result. They belong to the core, so no module
//! switch turns them off: the data of a module that is off is still shown.

use jiff::Timestamp;
use jiff::tz::TimeZone;
use rusqlite::Connection;
use serde::Deserialize;
use tauri::AppHandle;
use tracker_stats::{self as stats, Block, TimeRange};

mod range;
use range::format_day;
pub use range::{clip_until, resolve_range};

use super::{
    BackgroundDto, BlocksDto, CmdResult, CommandError, DayStripDto, DayTotalsDto, DaysDto,
    DetailDto, RailDto, RangeArg, StripsDto, SummaryDto, TopDto, TopKeyDto,
};

/// Most entries `stats_top` and `stats_block_detail` return in one call
/// (Detailed lists grow by 20 with "show more", task 4.9).
pub const MAX_TOP_LIMIT: u32 = 500;

/// Most days `stats_strips` returns in one call (a month).
const MAX_STRIP_DAYS: usize = 31;

/// Most days that get a total each: ten years, a guard nobody should meet.
pub const MAX_TOTAL_DAYS: usize = 3660;

/// What `stats_top` asks for: the entries of a block in a range, up to
/// `until_ms` if given.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct TopQuery {
    pub range: RangeArg,
    pub until_ms: Option<i64>,
    pub block: Block,
    pub limit: u32,
}

/// What `stats_block_detail` asks for: what one top entry holds.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DetailQuery {
    pub range: RangeArg,
    pub until_ms: Option<i64>,
    pub block: Block,
    pub key: TopKeyDto,
    pub limit: u32,
}

// ---------------------------------------------------------------------------
// Checks of the arguments
// ---------------------------------------------------------------------------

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
// Query logic (testable with any connection and zone)
// ---------------------------------------------------------------------------

pub(super) fn summary_in(
    conn: &Connection,
    tz: &TimeZone,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<SummaryDto> {
    let r = resolve_range(
        range,
        tz,
        tracker_store::settings::DAY_START_HOUR.read(conn)?,
    )?;
    Ok(SummaryDto::new(
        r,
        stats::stats_summary(conn, clip_until(r, until))?,
    ))
}

pub(super) fn background_in(
    conn: &Connection,
    tz: &TimeZone,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<BackgroundDto> {
    let r = resolve_range(
        range,
        tz,
        tracker_store::settings::DAY_START_HOUR.read(conn)?,
    )?;
    let b = stats::stats_background(conn, clip_until(r, until))?;
    Ok(BackgroundDto {
        range: r,
        watch_ms: b.watch_ms,
        audio_ms: b.audio_ms,
    })
}

pub(super) fn blocks_in(
    conn: &Connection,
    tz: &TimeZone,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<BlocksDto> {
    let r = resolve_range(
        range,
        tz,
        tracker_store::settings::DAY_START_HOUR.read(conn)?,
    )?;
    Ok(BlocksDto::new(
        r,
        stats::stats_blocks(conn, clip_until(r, until))?,
    ))
}

pub(super) fn top_in(conn: &Connection, tz: &TimeZone, q: &TopQuery) -> CmdResult<TopDto> {
    let limit = check_limit(q.limit)?;
    let r = resolve_range(
        &q.range,
        tz,
        tracker_store::settings::DAY_START_HOUR.read(conn)?,
    )?;
    let top = stats::stats_top(conn, clip_until(r, q.until_ms), q.block, limit)?;
    Ok(TopDto {
        range: r,
        entries: top.entries.into_iter().map(Into::into).collect(),
        total: top.total,
    })
}

pub(super) fn detail_in(conn: &Connection, tz: &TimeZone, q: &DetailQuery) -> CmdResult<DetailDto> {
    let limit = check_limit(q.limit)?;
    let r = resolve_range(
        &q.range,
        tz,
        tracker_store::settings::DAY_START_HOUR.read(conn)?,
    )?;
    let clipped = clip_until(r, q.until_ms);
    let list = stats::stats_block_detail(conn, clipped, q.block, &q.key.clone().into(), limit)?;
    Ok(DetailDto {
        range: r,
        entries: list.entries.into_iter().map(Into::into).collect(),
        total: list.total,
    })
}

/// The range and each of its days, a month at most.
fn days_of(
    conn: &Connection,
    tz: &TimeZone,
    range: &RangeArg,
    max: usize,
) -> CmdResult<(TimeRange, Vec<(jiff::civil::Date, TimeRange)>)> {
    let hour = tracker_store::settings::DAY_START_HOUR.read(conn)?;
    let r = resolve_range(range, tz, hour)?;
    let days = stats::days_in(tz, r, hour, max)?.ok_or_else(|| {
        CommandError::InvalidArgument(format!("range spans more than {max} days"))
    })?;
    Ok((r, days))
}

pub(super) fn strips_in(
    conn: &Connection,
    tz: &TimeZone,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<StripsDto> {
    let (r, days) = days_of(conn, tz, range, MAX_STRIP_DAYS)?;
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
                range: day_r,
                bars: stats::day_strip(conn, clipped)?
                    .into_iter()
                    .map(Into::into)
                    .collect(),
            })
        })
        .collect::<CmdResult<Vec<_>>>()?;
    Ok(StripsDto { range: r, days })
}

/// The rail is of one day: a range within one.
pub(super) fn rail_in(
    conn: &Connection,
    tz: &TimeZone,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<RailDto> {
    let hour = tracker_store::settings::DAY_START_HOUR.read(conn)?;
    let r = resolve_range(range, tz, hour)?;
    if stats::days_in(tz, r, hour, 1)?.is_none() {
        return Err(CommandError::InvalidArgument(
            "the rail shows one day".into(),
        ));
    }
    let rail = stats::day_rail(conn, clip_until(r, until))?;
    Ok(RailDto::new(r, rail))
}

pub(super) fn days_totals_in(
    conn: &Connection,
    tz: &TimeZone,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<DaysDto> {
    let (r, days) = days_of(conn, tz, range, MAX_TOTAL_DAYS)?;
    let days = days
        .into_iter()
        .map(|(day, day_r)| {
            let s = stats::stats_summary(conn, clip_until(day_r, until))?;
            Ok(DayTotalsDto {
                day: format_day(day),
                range: day_r,
                active_ms: s.active_ms,
                passive_ms: s.passive_ms,
                afk_ms: s.afk_ms,
                used_ms: s.used_ms(),
            })
        })
        .collect::<CmdResult<Vec<_>>>()?;
    Ok(DaysDto { range: r, days })
}

pub(super) fn current_day_in(conn: &Connection, tz: &TimeZone, now_ms: i64) -> CmdResult<String> {
    let hour = tracker_store::settings::DAY_START_HOUR.read(conn)?;
    Ok(format_day(stats::day_of(tz, now_ms, hour)?))
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// `main`-layer totals per state in `range`, up to `until_ms` if given
/// (the live snapshot's settled point; the result's `range` stays whole).
#[tauri::command]
pub async fn stats_summary(
    app: AppHandle,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<SummaryDto> {
    super::query(app, move |conn| {
        summary_in(conn, &TimeZone::system(), &range, until_ms)
    })
    .await
}

/// Background totals in `range` (SPEC §8).
#[tauri::command]
pub async fn stats_background(
    app: AppHandle,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<BackgroundDto> {
    super::query(app, move |conn| {
        background_in(conn, &TimeZone::system(), &range, until_ms)
    })
    .await
}

/// Totals per dashboard block (Browser, Games, Apps) in `range`.
#[tauri::command]
pub async fn stats_blocks(
    app: AppHandle,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<BlocksDto> {
    super::query(app, move |conn| {
        blocks_in(conn, &TimeZone::system(), &range, until_ms)
    })
    .await
}

/// The top `limit` (at most [`MAX_TOP_LIMIT`]) entries of `block` in `range`.
#[tauri::command]
pub async fn stats_top(app: AppHandle, query: TopQuery) -> CmdResult<TopDto> {
    super::query(app, move |conn| top_in(conn, &TimeZone::system(), &query)).await
}

/// What the top entry `key` of `block` holds in `range` (Detailed, task
/// 4.9): a site's pages/videos or an app's window titles, at most `limit`
/// (≤ [`MAX_TOP_LIMIT`]). Alias and private entries have none.
#[tauri::command]
pub async fn stats_block_detail(app: AppHandle, query: DetailQuery) -> CmdResult<DetailDto> {
    let handle = app.clone();
    super::query(app, move |conn| {
        if !crate::lock::detail_allowed(&handle, conn)? {
            return Err(super::CommandError::PinRequired);
        }
        detail_in(conn, &TimeZone::system(), &query)
    })
    .await
}

/// One day strip per day overlapping `range` (at most [`MAX_STRIP_DAYS`]):
/// `main`-layer time as bars colored by state.
#[tauri::command]
pub async fn stats_strips(
    app: AppHandle,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<StripsDto> {
    super::query(app, move |conn| {
        strips_in(conn, &TimeZone::system(), &range, until_ms)
    })
    .await
}

#[tauri::command]
pub async fn stats_rail(
    app: AppHandle,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<RailDto> {
    super::query(app, move |conn| {
        rail_in(conn, &TimeZone::system(), &range, until_ms)
    })
    .await
}

#[tauri::command]
pub async fn stats_days(
    app: AppHandle,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<DaysDto> {
    super::query(app, move |conn| {
        days_totals_in(conn, &TimeZone::system(), &range, until_ms)
    })
    .await
}

/// The `DayKey` (`"YYYY-MM-DD"`) the current moment belongs to, honouring
/// `day_start_hour`: the starting point for day navigation.
#[tauri::command]
pub async fn stats_current_day(app: AppHandle) -> CmdResult<String> {
    super::query(app, move |conn| {
        current_day_in(conn, &TimeZone::system(), Timestamp::now().as_millisecond())
    })
    .await
}

#[cfg(test)]
mod tests;
