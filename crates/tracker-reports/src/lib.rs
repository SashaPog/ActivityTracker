//! The weekly report (SPEC §9.4): a Monday-to-Sunday week, from Monday at
//! `day_start_hour`, against the week before it. Only finished weeks, and
//! nothing is written: the numbers are those of [`tracker_stats`], and with
//! categories those of [`tracker_categories`].
#![forbid(unsafe_code)]

mod categories;
mod detail;
mod model;

use jiff::ToSpan;
use jiff::tz::TimeZone;
use rusqlite::Connection;
use tracker_base::error::Error;
use tracker_categories::Labels;
use tracker_stats::range::DayKey;
use tracker_stats::{
    TimeRange, day_of, day_range, focus_sessions, owner_name, stats_summary, timeline, week_range,
};
use tracker_store::{Result, StoreError};

pub use model::{
    Report, ReportBlock, ReportCategories, ReportDay, ReportDetail, ReportFocus, ReportRow,
    ReportSession, ReportTotals,
};

/// Which report is asked for.
#[derive(Debug, Clone)]
pub struct Request {
    pub tz: TimeZone,
    pub day_start_hour: u32,
    pub now_ms: i64,
    /// Any day of the week wanted; none: the last finished week.
    pub week: Option<DayKey>,
    /// Whether the categories module is on.
    pub categories: bool,
    pub detailed: bool,
}

fn out_of_range() -> StoreError {
    Error::Invariant("date out of the supported range".into()).into()
}

/// The Monday of `day`'s week.
fn monday(day: DayKey) -> Result<DayKey> {
    let back = day.weekday().to_monday_zero_offset();
    day.checked_sub(i64::from(back).days())
        .map_err(|_| out_of_range())
}

fn weeks_back(monday: DayKey) -> Result<DayKey> {
    monday.checked_sub(7.days()).map_err(|_| out_of_range())
}

/// The Monday of the last finished week.
pub fn last_week(tz: &TimeZone, now_ms: i64, day_start_hour: u32) -> Result<DayKey> {
    weeks_back(monday(day_of(tz, now_ms, day_start_hour)?)?)
}

/// The week a report is about, with the week before it.
struct Weeks {
    monday: DayKey,
    last: DayKey,
    range: TimeRange,
    before: TimeRange,
}

impl Weeks {
    fn of(request: &Request) -> Result<Self> {
        let (tz, hour) = (&request.tz, request.day_start_hour);
        let last = last_week(tz, request.now_ms, hour)?;
        // The running week has no report.
        let wanted = request.week.map(monday).transpose()?.unwrap_or(last);
        let monday = wanted.min(last);
        Ok(Self {
            monday,
            last,
            range: week_range(tz, monday, hour)?,
            before: week_range(tz, weeks_back(monday)?, hour)?,
        })
    }

    /// The seven days of the week.
    fn days(&self, request: &Request) -> Result<Vec<(DayKey, TimeRange)>> {
        (0..7_i64)
            .map(|n| {
                let day = self
                    .monday
                    .checked_add(n.days())
                    .map_err(|_| out_of_range())?;
                Ok((day, day_range(&request.tz, day, request.day_start_hour)?))
            })
            .collect()
    }
}

fn totals(conn: &Connection, range: TimeRange) -> Result<ReportTotals> {
    let s = stats_summary(conn, range)?;
    Ok(ReportTotals {
        used_ms: s.used_ms(),
        active_ms: s.active_ms,
        passive_ms: s.passive_ms,
        afk_ms: s.afk_ms,
    })
}

fn data_before(conn: &Connection, ms: i64) -> Result<bool> {
    let sql = "SELECT EXISTS(SELECT 1 FROM segments WHERE start_ms < ?1)";
    Ok(conn.query_row(sql, [ms], |r| r.get(0))?)
}

/// The longest focus session, by category where there is one.
fn longest_focus(
    conn: &Connection,
    request: &Request,
    pieces: &[tracker_stats::Piece],
) -> Result<Option<ReportFocus>> {
    let labels = request
        .categories
        .then(|| Ok::<_, StoreError>((Labels::load(conn)?, tracker_categories::Tree::load(conn)?)))
        .transpose()?;
    let name = |p: &tracker_stats::Piece| {
        let category = labels.as_ref().and_then(|(labels, tree)| {
            let id = labels.of(p.activity_id, p.alias_id)?.0?;
            tree.category(id).map(|c| c.name.clone())
        });
        category.unwrap_or_else(|| owner_name(&p.owner).to_owned())
    };
    let longest = focus_sessions(pieces, name)
        .into_iter()
        .max_by_key(tracker_stats::Run::ms);
    Ok(longest.map(|r| ReportFocus {
        start_ms: r.from_ms,
        end_ms: r.to_ms,
        name: r.name,
    }))
}

pub fn report(conn: &Connection, request: &Request) -> Result<Report> {
    let weeks = Weeks::of(request)?;
    let days = weeks.days(request)?;
    let pieces = timeline(conn, weeks.range)?;
    let day_totals = days.iter().map(|(day, range)| {
        Ok(ReportDay {
            day: day.to_string(),
            used_ms: stats_summary(conn, *range)?.used_ms(),
        })
    });
    let categories = request
        .categories
        .then(|| categories::of(conn, &weeks, &days))
        .transpose()?;
    let detail = request
        .detailed
        .then(|| detail::of(conn, request, &weeks, &days, &pieces))
        .transpose()?;
    Ok(Report {
        week: weeks.monday.to_string(),
        start_ms: weeks.range.from_ms,
        end_ms: weeks.range.to_ms,
        older: data_before(conn, weeks.range.from_ms)?,
        newer: weeks.monday < weeks.last,
        totals: totals(conn, weeks.range)?,
        before: totals(conn, weeks.before)?,
        days: day_totals.collect::<Result<_>>()?,
        focus: longest_focus(conn, request, &pieces)?,
        categories,
        detail,
    })
}

/// The last finished week, if "report ready" is to be said for it: it holds
/// used time and it is not the week said last.
pub fn week_to_announce(
    conn: &Connection,
    tz: &TimeZone,
    now_ms: i64,
    day_start_hour: u32,
    announced: &str,
) -> Result<Option<String>> {
    let week = last_week(tz, now_ms, day_start_hour)?;
    if week.to_string() == announced {
        return Ok(None);
    }
    let used = stats_summary(conn, week_range(tz, week, day_start_hour)?)?.used_ms();
    Ok((used > 0).then(|| week.to_string()))
}

#[cfg(test)]
mod tests;
