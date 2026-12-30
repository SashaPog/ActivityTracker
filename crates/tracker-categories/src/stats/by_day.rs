//! The shares of each day of a range and of the whole, from one read of it
//! (task 7.12.6): a month asked day by day read the rows thirty more times.

use rusqlite::Connection;
use tracker_base::model::Layer;
use tracker_stats::{TimeRange, counted};
use tracker_store::Result;

use super::{Group, Shares, Tally, WHOSE, WHOSE_JOINS, group};
use crate::tree::Tree;

/// The shares of `range` and of each of `days`, which lie in it in order and
/// don't overlap.
pub fn shares_by_day(
    conn: &Connection,
    range: TimeRange,
    days: &[TimeRange],
) -> Result<(Shares, Vec<Shares>)> {
    let sql = format!(
        "WITH {} SELECT {WHOSE}, c.dur, c.from_ms, c.to_ms FROM counted c {WHOSE_JOINS}",
        counted(Layer::Main)
    );
    let mut whole = Tally::default();
    let mut of_day: Vec<Tally> = days.iter().map(|_| Tally::default()).collect();
    let mut stmt = conn.prepare_cached(&sql)?;
    let mut rows = stmt.query([range.from_ms, range.to_ms])?;
    while let Some(r) = rows.next()? {
        let row = group(r)?;
        let (from_ms, to_ms): (i64, i64) = (r.get(4)?, r.get(5)?);
        whole.add(&row);
        // The first day that doesn't end before the row begins, and on.
        let first = days.partition_point(|d| d.to_ms <= from_ms);
        for (day, tally) in days.iter().zip(&mut of_day).skip(first) {
            if day.from_ms >= to_ms {
                break;
            }
            let ms = to_ms.min(day.to_ms) - from_ms.max(day.from_ms);
            tally.add(&Group { ms, ..row });
        }
    }
    let tree = Tree::load(conn)?;
    let days = of_day.into_iter().map(|t| t.shares(&tree)).collect();
    Ok((whole.shares(&tree), days))
}
