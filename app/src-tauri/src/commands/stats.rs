//! The dashboard's statistics commands (SPEC §9.9): resolve the range, ask
//! `tracker-stats`, map the result. They belong to the core, so no module
//! switch turns them off: the data of a module that is off is still shown.

use chrono::{Local, NaiveDate, TimeZone};
use rusqlite::Connection;
use serde::Deserialize;
use tauri::AppHandle;
use tracker_stats::range::DayKey;
use tracker_stats::{self as stats, TimeRange};

use super::{
    BackgroundDto, BlockArg, BlocksDto, CmdResult, CommandError, DayStripDto, DetailDto, RangeArg,
    StripsDto, SummaryDto, TopDto, TopKeyDto,
};

/// Most entries `stats_top` and `stats_block_detail` return in one call
/// (Detailed lists grow by 20 with "show more", task 4.9).
pub const MAX_TOP_LIMIT: u32 = 500;

/// Most days `stats_strips` returns in one call (a month).
pub const MAX_STRIP_DAYS: usize = 31;

/// What `stats_top` asks for: the entries of a block in a range, up to
/// `until_ms` if given.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct TopQuery {
    pub range: RangeArg,
    pub until_ms: Option<i64>,
    pub block: BlockArg,
    pub limit: u32,
}

/// What `stats_block_detail` asks for: what one top entry holds.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(test, derive(ts_rs::TS))]
pub struct DetailQuery {
    pub range: RangeArg,
    pub until_ms: Option<i64>,
    pub block: BlockArg,
    pub key: TopKeyDto,
    pub limit: u32,
}

// ---------------------------------------------------------------------------
// Checks of the arguments
// ---------------------------------------------------------------------------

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
// Query logic (testable with any connection and zone)
// ---------------------------------------------------------------------------

pub(super) fn summary_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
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

pub(super) fn background_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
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
        range: r.into(),
        watch_ms: b.watch_ms,
        audio_ms: b.audio_ms,
    })
}

pub(super) fn blocks_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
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

pub(super) fn top_in<Tz: TimeZone>(conn: &Connection, tz: &Tz, q: &TopQuery) -> CmdResult<TopDto> {
    let limit = check_limit(q.limit)?;
    let r = resolve_range(
        &q.range,
        tz,
        tracker_store::settings::DAY_START_HOUR.read(conn)?,
    )?;
    let top = stats::stats_top(conn, clip_until(r, q.until_ms), q.block.into(), limit)?;
    Ok(TopDto {
        range: r.into(),
        entries: top.entries.into_iter().map(Into::into).collect(),
        total: top.total,
    })
}

pub(super) fn detail_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    q: &DetailQuery,
) -> CmdResult<DetailDto> {
    let limit = check_limit(q.limit)?;
    let r = resolve_range(
        &q.range,
        tz,
        tracker_store::settings::DAY_START_HOUR.read(conn)?,
    )?;
    let clipped = clip_until(r, q.until_ms);
    let list =
        stats::stats_block_detail(conn, clipped, q.block.into(), &q.key.clone().into(), limit)?;
    Ok(DetailDto {
        range: r.into(),
        entries: list.entries.into_iter().map(Into::into).collect(),
        total: list.total,
    })
}

pub(super) fn strips_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    range: &RangeArg,
    until: Option<i64>,
) -> CmdResult<StripsDto> {
    let hour = tracker_store::settings::DAY_START_HOUR.read(conn)?;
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

pub(super) fn current_day_in<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    now_ms: i64,
) -> CmdResult<String> {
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
    super::query(app, move |conn| summary_in(conn, &Local, &range, until_ms)).await
}

/// Background totals in `range` (SPEC §8).
#[tauri::command]
pub async fn stats_background(
    app: AppHandle,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<BackgroundDto> {
    super::query(app, move |conn| {
        background_in(conn, &Local, &range, until_ms)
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
    super::query(app, move |conn| blocks_in(conn, &Local, &range, until_ms)).await
}

/// The top `limit` (at most [`MAX_TOP_LIMIT`]) entries of `block` in `range`.
#[tauri::command]
pub async fn stats_top(app: AppHandle, query: TopQuery) -> CmdResult<TopDto> {
    super::query(app, move |conn| top_in(conn, &Local, &query)).await
}

/// What the top entry `key` of `block` holds in `range` (Detailed, task
/// 4.9): a site's pages/videos or an app's window titles, at most `limit`
/// (≤ [`MAX_TOP_LIMIT`]). Alias and private entries have none.
#[tauri::command]
pub async fn stats_block_detail(app: AppHandle, query: DetailQuery) -> CmdResult<DetailDto> {
    super::query(app, move |conn| detail_in(conn, &Local, &query)).await
}

/// One day strip per day overlapping `range` (at most [`MAX_STRIP_DAYS`]):
/// `main`-layer time as bars colored by state.
#[tauri::command]
pub async fn stats_strips(
    app: AppHandle,
    range: RangeArg,
    until_ms: Option<i64>,
) -> CmdResult<StripsDto> {
    super::query(app, move |conn| strips_in(conn, &Local, &range, until_ms)).await
}

/// The `DayKey` (`"YYYY-MM-DD"`) the current moment belongs to, honouring
/// `day_start_hour`: the starting point for day navigation.
#[tauri::command]
pub async fn stats_current_day(app: AppHandle) -> CmdResult<String> {
    super::query(app, move |conn| {
        current_day_in(conn, &Local, Local::now().timestamp_millis())
    })
    .await
}

#[cfg(test)]
mod tests;
