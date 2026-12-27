//! The category and productivity parts: how each changed against the week
//! before.

use rusqlite::Connection;
use tracker_categories::{Shares, Tree, shares};
use tracker_stats::TimeRange;
use tracker_stats::range::DayKey;
use tracker_store::Result;
use tracker_store::settings::PRODUCTIVITY_LABELS;

use crate::Weeks;
use crate::model::{ReportCategories, ReportRow};

/// The time of a category with its children.
fn total(shares: &Shares, id: tracker_base::model::CategoryId) -> i64 {
    let found = shares.categories.iter().find(|c| c.id == id);
    found.map_or(0, |c| c.total_ms)
}

fn row(name: &str, color: Option<&str>, ms: i64, before_ms: i64) -> ReportRow {
    ReportRow {
        name: name.to_owned(),
        color: color.map(str::to_owned),
        ms,
        before_ms,
        kind: None,
    }
}

/// The top categories, Uncategorized and Private time, with time in either
/// week.
fn categories(tree: &Tree, now: &Shares, before: &Shares) -> Vec<ReportRow> {
    let mut rows: Vec<ReportRow> = tree
        .categories
        .iter()
        .filter(|c| c.parent.is_none())
        .map(|c| {
            row(
                &c.name,
                Some(&c.color),
                total(now, c.id),
                total(before, c.id),
            )
        })
        .collect();
    let others = [
        (
            "Uncategorized",
            now.uncategorized_ms,
            before.uncategorized_ms,
        ),
        ("Private time", now.private_ms, before.private_ms),
    ];
    rows.extend(others.map(|(name, ms, was)| row(name, None, ms, was)));
    rows.retain(|r| r.ms > 0 || r.before_ms > 0);
    rows.sort_by(|a, b| b.ms.cmp(&a.ms).then_with(|| a.name.cmp(&b.name)));
    rows
}

pub(crate) fn of(
    conn: &Connection,
    weeks: &Weeks,
    days: &[(DayKey, TimeRange)],
) -> Result<ReportCategories> {
    let now = shares(conn, weeks.range)?;
    let before = shares(conn, weeks.before)?;
    let names = PRODUCTIVITY_LABELS.read(conn)?;
    let levels = names
        .iter()
        .zip(now.levels.into_iter().zip(before.levels))
        .map(|(name, (ms, was))| row(name, None, ms, was))
        .collect();
    let level_days = days
        .iter()
        .map(|(_, range)| Ok(shares(conn, *range)?.levels.to_vec()))
        .collect::<Result<_>>()?;
    Ok(ReportCategories {
        categories: categories(&Tree::load(conn)?, &now, &before),
        levels,
        level_days,
    })
}
