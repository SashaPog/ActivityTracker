//! Query ranges (SPEC §5.2).
//!
//! A "day" is `[local midnight + day_start_hour, next day same)` in a time
//! zone. The app passes `TimeZone::system()` (the zone at query time); tests pass
//! fixed or hand-made zones. Weeks start on Monday; months on the 1st. A
//! week or month range runs from the start of its first day to the start of
//! the day after its last day, so ranges tile without gaps or overlaps.
//!
//! Daylight saving: if a day's start falls in a skipped hour (spring
//! forward), the day starts at the first valid local time after it; if it
//! falls in a repeated hour (fall back), at its first occurrence. A day can
//! therefore be 23 or 25 hours long.

use jiff::civil::Date;
use jiff::tz::{AmbiguousOffset, TimeZone};
use jiff::{SignedDuration, Timestamp, ToSpan};

use tracker_base::error::{Error, Result};

/// A calendar day as the user sees it (SPEC §9.9 `DayKey`).
pub type DayKey = Date;

/// A half-open UTC range `[from_ms, to_ms)` in epoch ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct TimeRange {
    pub from_ms: i64,
    pub to_ms: i64,
}

impl TimeRange {
    /// Length of the range in ms (0 if inverted).
    pub fn len_ms(self) -> i64 {
        (self.to_ms - self.from_ms).max(0)
    }
}

/// Step used to search for the first valid local time after a DST gap.
const GAP_STEP_MIN: i64 = 15;
/// Upper bound on that search (no real zone skips more than a day).
const GAP_MAX_STEPS: i64 = 24 * 60 / GAP_STEP_MIN;

fn check_hour(day_start_hour: u32) -> Result<()> {
    if day_start_hour < 24 {
        Ok(())
    } else {
        Err(Error::Invariant(format!(
            "day_start_hour out of range: {day_start_hour}"
        )))
    }
}

pub(crate) fn out_of_range() -> Error {
    Error::Invariant("date out of the supported range".into())
}

/// UTC epoch ms at which `day` starts.
fn day_start_ms(tz: &TimeZone, day: Date, day_start_hour: u32) -> Result<i64> {
    check_hour(day_start_hour)?;
    let hour = i8::try_from(day_start_hour).map_err(|_| out_of_range())?;
    let mut local = day.at(hour, 0, 0, 0);
    for _ in 0..=GAP_MAX_STEPS {
        let found = tz.to_ambiguous_timestamp(local);
        if matches!(found.offset(), AmbiguousOffset::Gap { .. }) {
            local = local
                .checked_add(SignedDuration::from_mins(GAP_STEP_MIN))
                .map_err(|_| out_of_range())?;
            continue;
        }
        // In a repeated hour "compatible" is the first occurrence.
        return found
            .compatible()
            .map(Timestamp::as_millisecond)
            .map_err(|_| out_of_range());
    }
    Err(Error::Invariant(
        "no valid local time for a day start".into(),
    ))
}

/// The range of one day.
pub fn day_range(tz: &TimeZone, day: DayKey, day_start_hour: u32) -> Result<TimeRange> {
    let next = day.tomorrow().map_err(|_| out_of_range())?;
    Ok(TimeRange {
        from_ms: day_start_ms(tz, day, day_start_hour)?,
        to_ms: day_start_ms(tz, next, day_start_hour)?,
    })
}

/// The Monday-to-Sunday week containing `day`.
pub fn week_range(tz: &TimeZone, day: DayKey, day_start_hour: u32) -> Result<TimeRange> {
    let back = day.weekday().to_monday_zero_offset();
    let monday = day
        .checked_sub(i64::from(back).days())
        .map_err(|_| out_of_range())?;
    let next = monday.checked_add(7.days()).map_err(|_| out_of_range())?;
    Ok(TimeRange {
        from_ms: day_start_ms(tz, monday, day_start_hour)?,
        to_ms: day_start_ms(tz, next, day_start_hour)?,
    })
}

/// The calendar month containing `day`.
pub fn month_range(tz: &TimeZone, day: DayKey, day_start_hour: u32) -> Result<TimeRange> {
    let first = day.first_of_month();
    let next = first.checked_add(1.month()).map_err(|_| out_of_range())?;
    Ok(TimeRange {
        from_ms: day_start_ms(tz, first, day_start_hour)?,
        to_ms: day_start_ms(tz, next, day_start_hour)?,
    })
}

/// The day that the instant `ts_ms` belongs to: local times before
/// `day_start_hour` count toward the previous date.
pub fn day_of(tz: &TimeZone, ts_ms: i64, day_start_hour: u32) -> Result<DayKey> {
    check_hour(day_start_hour)?;
    let instant = Timestamp::from_millisecond(ts_ms).map_err(|_| out_of_range())?;
    let date = tz.to_datetime(instant).date();
    // Compare against the day's actual start, so that instants inside a DST
    // gap shift (when the start moved past the nominal hour) stay consistent
    // with `day_range`.
    if ts_ms < day_start_ms(tz, date, day_start_hour)? {
        date.yesterday().map_err(|_| out_of_range())
    } else {
        Ok(date)
    }
}

/// The days overlapping `range`, each with its full day range, in order.
/// `None` if there are more than `max_days` (the caller passed a too-long
/// range).
pub fn days_in(
    tz: &TimeZone,
    range: TimeRange,
    day_start_hour: u32,
    max_days: usize,
) -> Result<Option<Vec<(DayKey, TimeRange)>>> {
    let mut days = Vec::new();
    if range.len_ms() == 0 {
        return Ok(Some(days));
    }
    let mut day = day_of(tz, range.from_ms, day_start_hour)?;
    loop {
        let r = day_range(tz, day, day_start_hour)?;
        if r.from_ms >= range.to_ms {
            return Ok(Some(days));
        }
        if days.len() == max_days {
            return Ok(None);
        }
        days.push((day, r));
        day = day.tomorrow().map_err(|_| out_of_range())?;
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use jiff::civil::date as civil_date;
    use jiff::tz::Offset;

    use super::*;

    const HOUR: i64 = 3_600_000;

    fn date(y: i16, m: i8, d: i8) -> Date {
        civil_date(y, m, d)
    }

    /// UTC epoch ms of a UTC wall time.
    fn utc(y: i16, m: i8, d: i8, h: i8, min: i8) -> i64 {
        TimeZone::UTC
            .to_timestamp(date(y, m, d).at(h, min, 0, 0))
            .expect("time")
            .as_millisecond()
    }

    fn plus2() -> TimeZone {
        TimeZone::fixed(Offset::constant(2))
    }

    /// A test zone with EU-style DST: UTC+1, UTC+2 from 2026-03-29 01:00 UTC
    /// (local 02:00 → 03:00) until 2026-10-25 01:00 UTC (local 03:00 → 02:00).
    pub(crate) fn dst_zone() -> TimeZone {
        TimeZone::posix("CET-1CEST,M3.5.0,M10.5.0/3").expect("zone")
    }

    #[test]
    fn day_starts_at_day_start_hour_local() {
        let r = day_range(&plus2(), date(2026, 12, 9), 4).expect("range");
        assert_eq!(
            r,
            TimeRange {
                from_ms: utc(2026, 12, 9, 2, 0),
                to_ms: utc(2026, 12, 10, 2, 0),
            }
        );
        assert_eq!(r.len_ms(), 24 * HOUR);
    }

    #[test]
    fn day_start_hour_zero_is_local_midnight() {
        let r = day_range(&TimeZone::UTC, date(2026, 12, 9), 0).expect("range");
        assert_eq!(r.from_ms, utc(2026, 12, 9, 0, 0));
        assert_eq!(r.to_ms, utc(2026, 12, 10, 0, 0));
    }

    #[test]
    fn rejects_bad_hour() {
        assert!(day_range(&TimeZone::UTC, date(2026, 1, 1), 24).is_err());
        assert!(day_of(&TimeZone::UTC, 0, 24).is_err());
    }

    #[test]
    fn day_of_counts_early_hours_toward_the_previous_day() {
        let tz = plus2();
        // Local 03:59 on Dec 10 → still Dec 9; local 04:00 → Dec 10.
        assert_eq!(
            day_of(&tz, utc(2026, 12, 10, 1, 59), 4).expect("day"),
            date(2026, 12, 9)
        );
        assert_eq!(
            day_of(&tz, utc(2026, 12, 10, 2, 0), 4).expect("day"),
            date(2026, 12, 10)
        );
    }

    #[test]
    fn day_of_agrees_with_day_range() {
        let tz = dst_zone();
        let mut ts = utc(2026, 3, 27, 0, 0);
        while ts < utc(2026, 3, 31, 0, 0) {
            for hour in [0, 2, 4] {
                let day = day_of(&tz, ts, hour).expect("day");
                let r = day_range(&tz, day, hour).expect("range");
                assert!(r.from_ms <= ts && ts < r.to_ms, "ts {ts} hour {hour}");
            }
            ts += 15 * 60_000;
        }
    }

    #[test]
    fn week_runs_monday_to_monday() {
        // 2026-12-09 is a Wednesday.
        let r = week_range(&TimeZone::UTC, date(2026, 12, 9), 4).expect("week");
        assert_eq!(r.from_ms, utc(2026, 12, 7, 4, 0));
        assert_eq!(r.to_ms, utc(2026, 12, 14, 4, 0));
        // Monday and Sunday give the same week.
        assert_eq!(
            week_range(&TimeZone::UTC, date(2026, 12, 7), 4).expect("week"),
            r
        );
        assert_eq!(
            week_range(&TimeZone::UTC, date(2026, 12, 13), 4).expect("week"),
            r
        );
    }

    #[test]
    fn month_runs_first_to_first() {
        let r = month_range(&TimeZone::UTC, date(2026, 12, 9), 4).expect("month");
        assert_eq!(r.from_ms, utc(2026, 12, 1, 4, 0));
        assert_eq!(r.to_ms, utc(2027, 1, 1, 4, 0));
        let feb = month_range(&TimeZone::UTC, date(2028, 2, 29), 0).expect("month");
        assert_eq!(feb.len_ms(), 29 * 24 * HOUR);
    }

    #[test]
    fn spring_forward_day_is_23_hours() {
        let r = day_range(&dst_zone(), date(2026, 3, 29), 0).expect("range");
        assert_eq!(r.from_ms, utc(2026, 3, 28, 23, 0)); // 00:00 at UTC+1
        assert_eq!(r.len_ms(), 23 * HOUR);
    }

    #[test]
    fn fall_back_day_is_25_hours() {
        let r = day_range(&dst_zone(), date(2026, 10, 25), 0).expect("range");
        assert_eq!(r.from_ms, utc(2026, 10, 24, 22, 0)); // 00:00 at UTC+2
        assert_eq!(r.len_ms(), 25 * HOUR);
    }

    #[test]
    fn day_start_in_skipped_hour_moves_to_first_valid_time() {
        // Local 02:00 does not exist on 2026-03-29; the day starts at 03:00
        // local (UTC+2) = 01:00 UTC, the moment of the jump.
        let r = day_range(&dst_zone(), date(2026, 3, 29), 2).expect("range");
        assert_eq!(r.from_ms, utc(2026, 3, 29, 1, 0));
        // The previous day ends there too: ranges tile.
        let prev = day_range(&dst_zone(), date(2026, 3, 28), 2).expect("range");
        assert_eq!(prev.to_ms, r.from_ms);
        assert_eq!(prev.len_ms(), 24 * HOUR);
        assert_eq!(r.len_ms(), 23 * HOUR);
    }

    #[test]
    fn day_start_in_repeated_hour_uses_first_occurrence() {
        // Local 02:00 happens twice on 2026-10-25; the first is at UTC+2.
        let r = day_range(&dst_zone(), date(2026, 10, 25), 2).expect("range");
        assert_eq!(r.from_ms, utc(2026, 10, 25, 0, 0));
        assert_eq!(r.len_ms(), 25 * HOUR);
    }

    #[test]
    fn days_in_lists_the_days_of_a_week() {
        let tz = plus2();
        let w = week_range(&tz, date(2026, 12, 9), 4).expect("week");
        let days = days_in(&tz, w, 4, 7).expect("days").expect("7 days");
        assert_eq!(days.len(), 7);
        assert_eq!(days[0].0, date(2026, 12, 7));
        assert_eq!(days[6].0, date(2026, 12, 13));
        assert_eq!(days[0].1.from_ms, w.from_ms);
        assert_eq!(days[6].1.to_ms, w.to_ms);
        for pair in days.windows(2) {
            assert_eq!(pair[0].1.to_ms, pair[1].1.from_ms);
        }
        assert_eq!(days_in(&tz, w, 4, 6).expect("days"), None);
    }

    #[test]
    fn days_in_covers_partial_days_and_dst() {
        let tz = plus2();
        let d9 = day_range(&tz, date(2026, 12, 9), 4).expect("day");
        // From the middle of Dec 9 to just past the start of Dec 10.
        let r = TimeRange {
            from_ms: d9.from_ms + 5 * HOUR,
            to_ms: d9.to_ms + 1,
        };
        let days: Vec<DayKey> = days_in(&tz, r, 4, 31)
            .expect("days")
            .expect("within the cap")
            .into_iter()
            .map(|(d, _)| d)
            .collect();
        assert_eq!(days, vec![date(2026, 12, 9), date(2026, 12, 10)]);
        let empty = TimeRange {
            from_ms: d9.from_ms,
            to_ms: d9.from_ms,
        };
        assert_eq!(days_in(&tz, empty, 4, 31).expect("days"), Some(vec![]));
        // The week with the fall-back day: one 25-hour day among 24-hour ones.
        let w = week_range(&dst_zone(), date(2026, 10, 25), 0).expect("week");
        let lens: Vec<i64> = days_in(&dst_zone(), w, 0, 7)
            .expect("days")
            .expect("within the cap")
            .into_iter()
            .map(|(_, r)| r.len_ms())
            .collect();
        assert_eq!(
            lens,
            vec![
                24 * HOUR,
                24 * HOUR,
                24 * HOUR,
                24 * HOUR,
                24 * HOUR,
                24 * HOUR,
                25 * HOUR
            ]
        );
    }
}
