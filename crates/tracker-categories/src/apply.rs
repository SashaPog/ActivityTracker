//! Saving a change and taking it back (SPEC §5.3.3).

use rusqlite::{Connection, TransactionBehavior, params};
use tracker_base::model::CategoryId;
use tracker_base::web::url::QueryAllowlist;
use tracker_store::Result;

use crate::change::Change;
use crate::classify::recompute;
use crate::model::Rule;
use crate::tree::{Tree, write_categories, write_rules};

/// How many rule sets undo keeps.
const UNDO_KEPT: i64 = 20;

/// Keeps `rules` as the set that undo restores next.
fn remember(conn: &Connection, rules: &[Rule], now_ms: i64) -> Result<()> {
    let json = serde_json::to_string(rules)
        .map_err(|e| tracker_base::error::Error::Invariant(e.to_string()))?;
    conn.execute(
        "INSERT INTO category_rule_undo (created_ms, rules_json) VALUES (?1, ?2)",
        params![now_ms, json],
    )?;
    conn.execute(
        "DELETE FROM category_rule_undo WHERE id NOT IN \
             (SELECT id FROM category_rule_undo ORDER BY id DESC LIMIT ?1)",
        [UNDO_KEPT],
    )?;
    Ok(())
}

/// A deleted category takes its aliases and its place along; no older rule
/// set can be restored, since it may name it.
fn drop_category(conn: &Connection, id: CategoryId, to: Option<CategoryId>) -> Result<()> {
    conn.execute(
        "UPDATE aliases SET category_id = ?1 WHERE category_id = ?2",
        params![to.map(|c| c.0), id.0],
    )?;
    conn.execute("DELETE FROM categories WHERE id = ?1", [id.0])?;
    conn.execute("DELETE FROM category_rule_undo", [])?;
    Ok(())
}

/// Makes the change, stores it in one transaction and resolves the activities
/// again.
pub fn save(
    conn: &mut Connection,
    change: &Change,
    allow: &QueryAllowlist,
    now_ms: i64,
) -> Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let before = Tree::load(&tx)?;
    let mut after = before.clone();
    after.apply(change, allow)?;
    write_categories(&tx, &after)?;
    write_rules(&tx, &after.rules)?;
    if let Change::DeleteCategory { id, to } = change {
        drop_category(&tx, *id, *to)?;
    } else if before.rules != after.rules {
        remember(&tx, &before.rules, now_ms)?;
    }
    tx.commit()?;
    recompute(conn)?;
    Ok(())
}

/// How many steps undo can take back.
pub fn undo_steps(conn: &Connection) -> Result<i64> {
    let count = conn.query_row("SELECT count(*) FROM category_rule_undo", [], |r| r.get(0))?;
    Ok(count)
}

/// Restores the rules before the last change. False if there is none.
pub fn undo(conn: &mut Connection) -> Result<bool> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let last = {
        let mut statement =
            tx.prepare("SELECT id, rules_json FROM category_rule_undo ORDER BY id DESC LIMIT 1")?;
        let mut rows = statement.query([])?;
        match rows.next()? {
            Some(r) => Some((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)),
            None => None,
        }
    };
    let Some((id, json)) = last else {
        return Ok(false);
    };
    let rules: Vec<Rule> = serde_json::from_str(&json)
        .map_err(|e| tracker_base::error::Error::Invariant(e.to_string()))?;
    write_rules(&tx, &rules)?;
    tx.execute("DELETE FROM category_rule_undo WHERE id = ?1", [id])?;
    tx.commit()?;
    recompute(conn)?;
    Ok(true)
}

#[cfg(test)]
mod tests;
