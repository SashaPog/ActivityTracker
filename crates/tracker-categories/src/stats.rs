//! Used time of a range by category and by productivity (SPEC §5.3.7): the
//! `main` layer, from the one definition of counted time.

use std::collections::HashMap;

use rusqlite::{Connection, Row};
use tracker_base::model::{CategoryId, Layer};
use tracker_stats::{TimeRange, counted};
use tracker_store::Result;

use crate::model::{Category, Productivity};
use crate::tree::Tree;

/// The time of one category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CategoryTime {
    pub id: CategoryId,
    /// Of this category alone.
    pub own_ms: i64,
    /// With its sub-categories, each counted once.
    pub total_ms: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shares {
    /// Those with time, in the order of the tree.
    pub categories: Vec<CategoryTime>,
    pub uncategorized_ms: i64,
    /// "Private time": neither a category nor a productivity.
    pub private_ms: i64,
    /// Time of each level, in the order of [`Productivity::ALL`].
    pub levels: [i64; 5],
    /// All used time: the categories, Uncategorized and Private time.
    pub total_ms: i64,
}

/// Whose time a row of [`counted`] is: the columns [`group`] reads, before
/// the time. An activity has its category resolved; alias time takes its
/// alias's; what has neither is private. Away and desktop time is left out.
const WHOSE: &str = "c.activity_id IS NULL AND c.stored_alias_id IS NULL AS private, \
     CASE WHEN c.activity_id IS NULL THEN al.category_id \
          ELSE ac.category_id END AS category_id, \
     CASE WHEN c.activity_id IS NULL THEN cat.default_productivity \
          ELSE ac.productivity END AS productivity";

const WHOSE_JOINS: &str = "LEFT JOIN activity_categories ac ON ac.activity_id = c.activity_id \
     LEFT JOIN aliases al ON al.id = c.stored_alias_id \
     LEFT JOIN categories cat ON cat.id = al.category_id \
     WHERE c.state != 'away' AND NOT c.nobody";

/// One group of rows of the query, or one row.
#[derive(Clone, Copy)]
struct Group {
    private: bool,
    category: Option<CategoryId>,
    productivity: Productivity,
    ms: i64,
}

/// A row of [`WHOSE`] with its time.
fn group(r: &Row<'_>) -> rusqlite::Result<Group> {
    let level: Option<i64> = r.get(2)?;
    Ok(Group {
        private: r.get(0)?,
        category: r.get::<_, Option<i64>>(1)?.map(CategoryId),
        productivity: level.and_then(Productivity::from_level).unwrap_or_default(),
        ms: r.get::<_, Option<i64>>(3)?.unwrap_or(0),
    })
}

fn groups(conn: &Connection, range: TimeRange) -> Result<Vec<Group>> {
    let sql = format!(
        "WITH {} SELECT {WHOSE}, sum(c.dur) FROM counted c {WHOSE_JOINS} GROUP BY 1, 2, 3",
        counted(Layer::Main)
    );
    let rows = conn
        .prepare_cached(&sql)?
        .query_map([range.from_ms, range.to_ms], group)?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// Each category's time, with that of its children added to every parent.
fn roll_up(categories: &[Category], own: &HashMap<CategoryId, i64>) -> Vec<CategoryTime> {
    let parents: HashMap<_, _> = categories.iter().map(|c| (c.id, c.parent)).collect();
    let mut total: HashMap<CategoryId, i64> = HashMap::new();
    for (&id, &ms) in own {
        let mut at = Some(id);
        // A tree is never deeper than it has categories.
        for _ in 0..categories.len() {
            let Some(here) = at else { break };
            *total.entry(here).or_default() += ms;
            at = parents.get(&here).copied().flatten();
        }
    }
    categories
        .iter()
        .filter_map(|c| {
            Some(CategoryTime {
                id: c.id,
                own_ms: own.get(&c.id).copied().unwrap_or(0),
                total_ms: *total.get(&c.id)?,
            })
        })
        .collect()
}

/// Shares while their rows are added.
#[derive(Default)]
struct Tally {
    shares: Shares,
    own: HashMap<CategoryId, i64>,
}

impl Tally {
    fn add(&mut self, g: &Group) {
        if g.ms <= 0 {
            return;
        }
        self.shares.total_ms += g.ms;
        if g.private {
            self.shares.private_ms += g.ms;
            return;
        }
        if let Some(level) = self.shares.levels.get_mut(g.productivity as usize) {
            *level += g.ms;
        }
        match g.category {
            Some(id) => *self.own.entry(id).or_default() += g.ms,
            None => self.shares.uncategorized_ms += g.ms,
        }
    }

    fn shares(self, tree: &Tree) -> Shares {
        Shares {
            categories: roll_up(&tree.categories, &self.own),
            ..self.shares
        }
    }
}

pub fn shares(conn: &Connection, range: TimeRange) -> Result<Shares> {
    let tree = Tree::load(conn)?;
    let mut tally = Tally::default();
    groups(conn, range)?.iter().for_each(|g| tally.add(g));
    Ok(tally.shares(&tree))
}

/// One row of a short list of the categories.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopRow {
    pub name: String,
    /// `None` for Uncategorized and Private time.
    pub color: Option<String>,
    pub ms: i64,
    /// Whole percent of all used time.
    pub share: u8,
}

/// The `count` rows with the most time: the top-level categories (their
/// sub-categories included), Uncategorized and Private time.
pub fn top(shares: &Shares, categories: &[Category], count: usize) -> Vec<TopRow> {
    let row = |name: &str, color: Option<&String>, ms: i64| TopRow {
        name: name.to_owned(),
        color: color.cloned(),
        ms,
        share: percent(ms, shares.total_ms),
    };
    let roots = shares.categories.iter().filter_map(|t| {
        let c = categories.iter().find(|c| c.id == t.id)?;
        c.parent
            .is_none()
            .then(|| row(&c.name, Some(&c.color), t.total_ms))
    });
    let rest = [
        row("Uncategorized", None, shares.uncategorized_ms),
        row("Private time", None, shares.private_ms),
    ];
    let mut rows: Vec<TopRow> = roots.chain(rest).filter(|r| r.ms > 0).collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.ms));
    rows.truncate(count);
    rows
}

fn percent(part: i64, whole: i64) -> u8 {
    let rounded = (part.max(0) * 100 + whole / 2) / whole.max(1);
    u8::try_from(rounded.min(100)).unwrap_or(100)
}

mod by_day;
#[cfg(test)]
mod tests;

pub use by_day::shares_by_day;
