//! What a change would move (SPEC §5.3.3): computed in memory, nothing
//! written.

use std::collections::{BTreeMap, HashMap};

use rusqlite::Connection;
use tracker_base::model::CategoryId;
use tracker_base::web::url::QueryAllowlist;
use tracker_store::Result;

use crate::change::Change;
use crate::classify::{Stored, stored_outcomes, stored_subjects};
use crate::model::Productivity;
use crate::tree::Tree;

/// Used time that changes its category or productivity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Move {
    pub from: (Option<CategoryId>, Productivity),
    pub to: (Option<CategoryId>, Productivity),
    pub ms: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preview {
    /// The most time first.
    pub moves: Vec<Move>,
    /// How many activities move, also those without time of their own.
    pub activities: usize,
    /// The time that the saved rules match, whether they win or not.
    pub covers_ms: i64,
}

/// Time of the `main` layer of each activity, over all history.
fn activity_times(conn: &Connection) -> Result<HashMap<i64, i64>> {
    let rows = conn
        .prepare_cached(
            "SELECT activity_id, sum(end_ms - start_ms) FROM segments \
             WHERE layer = 'main' AND activity_id IS NOT NULL GROUP BY activity_id",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// Time of each alias's category, which its segments take (SPEC §5.3.1).
fn alias_times(conn: &Connection) -> Result<Vec<(CategoryId, i64)>> {
    let rows = conn
        .prepare_cached(
            "SELECT a.category_id, sum(s.end_ms - s.start_ms) FROM segments s \
             JOIN aliases a ON a.id = s.alias_id \
             WHERE s.layer = 'main' AND a.category_id IS NOT NULL GROUP BY a.category_id",
        )?
        .query_map([], |r| Ok((CategoryId(r.get(0)?), r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

type Label = (Option<CategoryId>, Productivity);

#[derive(Default)]
struct Moves(BTreeMap<(i64, i64, i64, i64), Move>);

impl Moves {
    fn add(&mut self, from: Label, to: Label, ms: i64) {
        if from == to {
            return;
        }
        let key = |(c, p): Label| (c.map_or(0, |c| c.0), p.level());
        let (a, b) = key(from);
        let (c, d) = key(to);
        let entry = self.0.entry((a, b, c, d));
        entry.or_insert(Move { from, to, ms: 0 }).ms += ms;
    }

    fn sorted(self) -> Vec<Move> {
        let mut moves: Vec<Move> = self.0.into_values().filter(|m| m.ms > 0).collect();
        moves.sort_by_key(|m| std::cmp::Reverse(m.ms));
        moves
    }
}

/// The label of alias time in `category`: its default productivity.
fn alias_label(tree: &Tree, category: Option<CategoryId>) -> Label {
    let found = category.and_then(|c| tree.category(c));
    (
        found.map(|c| c.id),
        found.map(|c| c.productivity).unwrap_or_default(),
    )
}

/// Where a change takes the time of aliases: only a changed or deleted
/// category does.
fn alias_moves(
    conn: &Connection,
    before: &Tree,
    after: &Tree,
    change: &Change,
    moves: &mut Moves,
) -> Result<()> {
    for (category, ms) in alias_times(conn)? {
        let new = match change {
            Change::DeleteCategory { id, to } if *id == category => *to,
            _ => Some(category),
        };
        moves.add(
            alias_label(before, Some(category)),
            alias_label(after, new),
            ms,
        );
    }
    Ok(())
}

/// The ids of the rules that are new or changed.
fn saved_rules(before: &Tree, after: &Tree) -> Vec<i64> {
    let new = after.rules.iter().filter(|r| !before.rules.contains(r));
    new.map(|r| r.id).collect()
}

/// Which rules lose against a rule that says otherwise, as `(loser, winner)`:
/// where "Move this rule up" means something.
pub fn conflicts(conn: &Connection) -> Result<Vec<(i64, i64)>> {
    let tree = Tree::load(conn)?;
    let rules = tree.matcher();
    let category = |id: i64| tree.rules.iter().find(|r| r.id == id)?.category;
    let mut found = BTreeMap::new();
    for (_, subject) in stored_subjects(conn)? {
        let outcome = rules.resolve(&subject);
        let Some(winner) = outcome.winner else {
            continue;
        };
        let won = category(winner);
        for loser in outcome.others {
            if category(loser).is_some_and(|c| Some(c) != won) && won.is_some() {
                found.insert(loser, winner);
            }
        }
    }
    Ok(found.into_iter().collect())
}

pub fn preview(conn: &Connection, change: &Change, allow: &QueryAllowlist) -> Result<Preview> {
    let before = Tree::load(conn)?;
    let mut after = before.clone();
    after.apply(change, allow)?;
    let (old_rules, new_rules) = (before.matcher(), after.matcher());
    let stored = stored_outcomes(conn)?;
    let times = activity_times(conn)?;
    let saved = saved_rules(&before, &after);
    let mut moves = Moves::default();
    let (mut activities, mut covers_ms) = (0, 0);
    for (activity, subject) in stored_subjects(conn)? {
        // One not resolved yet would be resolved by the rules of today.
        let old = stored
            .get(&activity)
            .copied()
            .unwrap_or_else(|| Stored::from(&old_rules.resolve(&subject)));
        let outcome = new_rules.resolve(&subject);
        let ms = times.get(&activity).copied().unwrap_or(0);
        let mut matched = outcome.winner.iter().chain(&outcome.others);
        covers_ms += ms * i64::from(matched.any(|id| saved.contains(id)));
        let new = Stored::from(&outcome);
        let from = (old.category, old.productivity);
        let to = (new.category, new.productivity);
        activities += usize::from(from != to);
        moves.add(from, to, ms);
    }
    alias_moves(conn, &before, &after, change, &mut moves)?;
    Ok(Preview {
        moves: moves.sorted(),
        activities,
        covers_ms,
    })
}
