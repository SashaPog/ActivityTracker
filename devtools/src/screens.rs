//! What the screens beyond the day view ask for (task 7.12.6), one line per
//! command of the app. Prints times only.

use jiff::tz::TimeZone;
use rusqlite::Connection;
use tracker_categories::{self as categories, Labels};
use tracker_reports::Request;
use tracker_stats::{self as stats, Block, TimeRange};
use tracker_store::Result;

use crate::measure::{Times, timed};

/// The day hour and the newest recorded moment.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Now {
    pub hour: u32,
    pub ms: i64,
}

/// The ranges a screen can show around [`Now`].
fn ranges(now: Now) -> Result<[(&'static str, TimeRange); 3]> {
    let tz = TimeZone::system();
    let day = stats::day_of(&tz, now.ms, now.hour)?;
    Ok([
        ("day", stats::day_range(&tz, day, now.hour)?),
        ("week", stats::week_range(&tz, day, now.hour)?),
        ("month", stats::month_range(&tz, day, now.hour)?),
    ])
}

/// The Dashboard over a range: the stored part of each of its cards.
fn cards(c: &Connection, range: TimeRange) -> Result<()> {
    stats::stats_summary(c, range)?;
    stats::stats_blocks(c, range)?;
    for block in [Block::Browser, Block::Games, Block::Apps] {
        stats::stats_top(c, range, block, 3)?;
    }
    stats::stats_background(c, range)?;
    Ok(())
}

/// `categories_overview`: the shares, what is in them and, for more than
/// one day, the shares of each day.
fn overview(c: &Connection, range: TimeRange, now: Now) -> Result<()> {
    let days = stats::days_in(&TimeZone::system(), range, now.hour, 31)?.unwrap_or_default();
    if days.len() > 1 {
        let begun = days.into_iter().map(|(_, d)| d);
        let begun: Vec<_> = begun.filter(|d| d.from_ms <= now.ms).collect();
        categories::shares_by_day(c, range, &begun)?;
    } else {
        categories::shares(c, range)?;
    }
    categories::entries(c, range)?;
    Ok(())
}

/// The four cards of Detailed, which read the range once between them.
fn habits(c: &Connection, range: TimeRange, now: Now) -> Result<()> {
    let tz = TimeZone::system();
    let pieces = stats::timeline(c, range)?;
    stats::focus_sessions(&pieces, |p| stats::owner_name(&p.owner).to_owned());
    stats::switches(&pieces);
    stats::heatmap(&tz, &pieces, now.hour)?;
    stats::played::sources(&tz, &pieces, now.hour)?;
    Ok(())
}

fn report(c: &Connection, now: Now) -> Result<()> {
    let request = Request {
        tz: TimeZone::system(),
        day_start_hour: now.hour,
        now_ms: now.ms,
        week: None,
        categories: true,
        detailed: true,
    };
    tracker_reports::report(c, &request)?;
    Ok(())
}

/// Every screen's time, range by range.
pub(crate) fn times(c: &Connection, now: Now) -> Result<Times> {
    let mut out = Times::new();
    for (name, range) in ranges(now)? {
        out.push(timed(&format!("dashboard cards, {name}"), || {
            cards(c, range)
        })?);
        out.push(timed(&format!("categories overview, {name}"), || {
            overview(c, range, now)
        })?);
        out.push(timed(&format!("detailed cards, {name}"), || {
            habits(c, range, now)
        })?);
        out.push(timed(&format!("timeline rows, {name}"), || {
            stats::timeline(c, range).map(drop)
        })?);
    }
    out.push(timed("category labels", || Labels::load(c).map(drop))?);
    out.push(timed("rule conflicts, all time", || {
        categories::conflicts(c).map(drop)
    })?);
    let all = TimeRange {
        from_ms: 0,
        to_ms: i64::MAX,
    };
    out.push(timed("uncategorized list, all time", || {
        categories::entries(c, all).map(drop)
    })?);
    out.push(timed("report, last week", || report(c, now))?);
    Ok(out)
}
