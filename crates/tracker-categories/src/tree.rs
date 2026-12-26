//! The categories and rules as a whole. Both tables are small, so a change is
//! made to the whole in memory and written back ([`crate::save`]).

use std::collections::HashMap;

use rusqlite::{Connection, params};
use tracker_base::model::CategoryId;
use tracker_store::Result;

use crate::model::{Category, MatchType, Productivity, Rule};
use crate::resolve::Rules;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tree {
    /// By parent, then by their place among the siblings.
    pub categories: Vec<Category>,
    /// By id.
    pub rules: Vec<Rule>,
}

impl Tree {
    pub fn load(conn: &Connection) -> Result<Self> {
        Ok(Self {
            categories: load_categories(conn)?,
            rules: load_rules(conn)?,
        })
    }

    pub fn category(&self, id: CategoryId) -> Option<&Category> {
        self.categories.iter().find(|c| c.id == id)
    }

    /// The rules ready to match.
    pub fn matcher(&self) -> Rules {
        let defaults: HashMap<_, _> = self
            .categories
            .iter()
            .map(|c| (c.id, c.productivity))
            .collect();
        Rules::new(self.rules.clone(), defaults)
    }
}

fn productivity(level: i64) -> Productivity {
    // A CHECK constraint keeps the columns to the five levels.
    Productivity::from_level(level).unwrap_or_default()
}

fn load_categories(conn: &Connection) -> Result<Vec<Category>> {
    let rows = conn
        .prepare_cached(
            "SELECT id, parent_id, name, color, default_productivity, sort FROM categories \
             ORDER BY ifnull(parent_id, 0), sort, id",
        )?
        .query_map([], |r| {
            Ok(Category {
                id: CategoryId(r.get(0)?),
                parent: r.get::<_, Option<i64>>(1)?.map(CategoryId),
                name: r.get(2)?,
                color: r.get(3)?,
                productivity: productivity(r.get(4)?),
                sort: r.get(5)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

fn load_rules(conn: &Connection) -> Result<Vec<Rule>> {
    let mut statement = conn.prepare_cached(
        "SELECT id, match_type, pattern, title_contains, category_id, productivity, rank, \
                enabled FROM category_rules ORDER BY id",
    )?;
    let mut rows = statement.query([])?;
    let mut rules = Vec::new();
    while let Some(r) = rows.next()? {
        let match_type: String = r.get(1)?;
        rules.push(Rule {
            id: r.get(0)?,
            match_type: MatchType::parse(&match_type)?,
            pattern: r.get(2)?,
            title_contains: r.get(3)?,
            category: r.get::<_, Option<i64>>(4)?.map(CategoryId),
            productivity: r.get::<_, Option<i64>>(5)?.map(productivity),
            rank: r.get(6)?,
            enabled: r.get(7)?,
        });
    }
    Ok(rules)
}

/// Writes `categories`, each parent before its children. Ones that are not
/// listed stay: [`drop_categories`] removes them.
pub(crate) fn write_categories(conn: &Connection, tree: &Tree) -> Result<()> {
    let mut upsert = conn.prepare(
        "INSERT INTO categories (id, parent_id, name, color, default_productivity, sort) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
         ON CONFLICT(id) DO UPDATE SET parent_id = ?2, name = ?3, color = ?4, \
             default_productivity = ?5, sort = ?6",
    )?;
    for c in parents_first(&tree.categories) {
        upsert.execute(params![
            c.id.0,
            c.parent.map(|p| p.0),
            c.name,
            c.color,
            c.productivity.level(),
            c.sort
        ])?;
    }
    Ok(())
}

/// Parents before their children; `categories` has no cycle.
fn parents_first(categories: &[Category]) -> Vec<&Category> {
    let mut done: Vec<&Category> = categories.iter().filter(|c| c.parent.is_none()).collect();
    let mut next = 0;
    while let Some(parent) = done.get(next).map(|c| c.id) {
        done.extend(categories.iter().filter(|c| c.parent == Some(parent)));
        next += 1;
    }
    done
}

/// Replaces the stored rules.
pub(crate) fn write_rules(conn: &Connection, rules: &[Rule]) -> Result<()> {
    conn.execute("DELETE FROM category_rules", [])?;
    let mut insert = conn.prepare(
        "INSERT INTO category_rules (id, match_type, pattern, title_contains, category_id, \
             productivity, rank, enabled) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?;
    for r in rules {
        insert.execute(params![
            r.id,
            r.match_type.as_str(),
            r.pattern,
            r.title_contains,
            r.category.map(|c| c.0),
            r.productivity.map(Productivity::level),
            r.rank,
            r.enabled
        ])?;
    }
    Ok(())
}
