//! When the PC is used (SPEC §8 Heatmap): the average used time of each hour
//! of each weekday over a range. Days without data are not in the average.

use std::collections::BTreeSet;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use tracker_base::model::Layer;
use tracker_store::Result;

use crate::range::{DayKey, day_of, out_of_range};
use crate::strip::StripState;
use crate::timeline::{Owner, Piece};

pub const HOURS: usize = 24;
pub const WEEKDAYS: usize = 7;

/// Average used ms by weekday (Monday first), then by hour of the clock.
pub type Heat = [[i64; HOURS]; WEEKDAYS];

/// The instant the clock's next hour begins.
fn next_hour(tz: &TimeZone, ms: i64) -> Result<(i8, i64)> {
    let instant = Timestamp::from_millisecond(ms).map_err(|_| out_of_range())?;
    let now = tz.to_datetime(instant);
    let into = i64::from(now.minute()) * 60_000
        + i64::from(now.second()) * 1_000
        + i64::from(now.millisecond());
    Ok((now.hour(), ms - into + 3_600_000))
}

/// A weekday's number, Monday 0.
fn weekday(day: DayKey) -> usize {
    usize::try_from(day.weekday().to_monday_zero_offset()).unwrap_or_default()
}

/// The averages, and how many days had data.
///
/// A day of the tracker (it starts at `day_start_hour`) is a weekday's, also
/// in its hours after midnight.
pub fn heatmap(tz: &TimeZone, pieces: &[Piece], day_start_hour: u32) -> Result<(Heat, usize)> {
    let mut heat: Heat = [[0; HOURS]; WEEKDAYS];
    let mut days = BTreeSet::new();
    let used = pieces.iter().filter(|p| {
        p.layer == Layer::Main && p.state != StripState::Away && p.owner != Owner::Nobody
    });
    for piece in used {
        let mut from = piece.from_ms;
        while from < piece.to_ms {
            let (hour, end) = next_hour(tz, from)?;
            let to = end.min(piece.to_ms);
            let day = day_of(tz, from, day_start_hour)?;
            days.insert(day);
            let cell = heat
                .get_mut(weekday(day))
                .and_then(|row| row.get_mut(usize::from(hour.unsigned_abs())));
            if let Some(cell) = cell {
                *cell += to - from;
            }
            from = to;
        }
    }
    for (i, row) in heat.iter_mut().enumerate() {
        let count = days.iter().filter(|d| weekday(**d) == i).count();
        let count = i64::try_from(count.max(1)).unwrap_or(1);
        row.iter_mut().for_each(|cell| *cell /= count);
    }
    Ok((heat, days.len()))
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use jiff::tz::Offset;

    use super::*;
    use crate::range::day_range;

    const HOUR: i64 = 3_600_000;

    #[test]
    fn a_cell_is_the_average_over_the_days_of_its_weekday() {
        let tz = TimeZone::fixed(Offset::constant(2));
        // Two Wednesdays, and the same hour of a Thursday with no data.
        let start = |d| day_range(&tz, date(2026, 12, d), 4).expect("day").from_ms;
        let piece = |from: i64, to: i64| Piece {
            from_ms: from,
            to_ms: to,
            layer: Layer::Main,
            state: StripState::Active,
            owner: Owner::Private,
            title: None,
            url: None,
            activity_id: None,
            alias_id: None,
        };
        // 09:00 is five hours after the day's start.
        let pieces = [
            piece(start(2) + 5 * HOUR, start(2) + 6 * HOUR),
            piece(
                start(9) + 5 * HOUR + HOUR / 2,
                start(9) + 6 * HOUR + HOUR / 2,
            ),
            // 01:00 on Thursday's clock is still Wednesday.
            piece(start(9) + 21 * HOUR, start(9) + 22 * HOUR),
        ];
        let (heat, days) = heatmap(&tz, &pieces, 4).expect("heat");
        assert_eq!(days, 2);
        assert_eq!(heat[2][9], 3 * HOUR / 4);
        assert_eq!(heat[2][10], HOUR / 4);
        assert_eq!(heat[2][1], HOUR / 2);
        assert_eq!(heat[3][1], 0);
    }
}
