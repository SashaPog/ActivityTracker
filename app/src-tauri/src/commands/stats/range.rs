//! The ranges the commands take, resolved to times.

use jiff::civil::Date;
use jiff::tz::TimeZone;
use tracker_stats::range::DayKey;
use tracker_stats::{self as stats, TimeRange};

use crate::commands::{CmdResult, CommandError, RangeArg};

fn parse_day(day: &str) -> CmdResult<DayKey> {
    Date::strptime("%Y-%m-%d", day)
        .map_err(|_| CommandError::InvalidArgument("invalid day: expected YYYY-MM-DD".into()))
}

pub(super) fn format_day(day: DayKey) -> String {
    day.to_string()
}

fn between(from_ms: i64, to_ms: i64) -> CmdResult<TimeRange> {
    if from_ms > to_ms {
        return Err(CommandError::InvalidArgument(
            "range ends before it starts".into(),
        ));
    }
    Ok(TimeRange { from_ms, to_ms })
}

/// Resolves `arg` to UTC epoch ms in `tz` with `day_start_hour`.
pub fn resolve_range(arg: &RangeArg, tz: &TimeZone, day_start_hour: u32) -> CmdResult<TimeRange> {
    let range = match arg {
        RangeArg::Ms { from_ms, to_ms } => between(*from_ms, *to_ms)?,
        RangeArg::Day { day } => stats::day_range(tz, parse_day(day)?, day_start_hour)?,
        RangeArg::Week { day } => stats::week_range(tz, parse_day(day)?, day_start_hour)?,
        RangeArg::Month { day } => stats::month_range(tz, parse_day(day)?, day_start_hour)?,
        RangeArg::Days { first, last } => {
            let from = stats::day_range(tz, parse_day(first)?, day_start_hour)?;
            let to = stats::day_range(tz, parse_day(last)?, day_start_hour)?;
            between(from.from_ms, to.to_ms)?
        }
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
