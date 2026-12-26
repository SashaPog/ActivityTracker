//! Resolving the stored activities (SPEC §5.3.3) into
//! `activity_categories`. Writes come in small transactions, so that the
//! collector never waits long.

use std::collections::HashMap;

use rusqlite::types::FromSql;
use rusqlite::{Connection, TransactionBehavior, params};
use tracker_base::model::CategoryId;
use tracker_store::Result;
use tracker_store::repo::stored_activities;
use tracker_store::settings::MODULE_CATEGORIES;

use crate::model::{Outcome, Productivity, Subject};
use crate::tree::Tree;

/// Rows per write transaction.
const BATCH: usize = 2000;

/// A row of `activity_categories`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stored {
    pub category: Option<CategoryId>,
    pub productivity: Productivity,
    pub rule: Option<i64>,
}

impl From<&Outcome> for Stored {
    fn from(o: &Outcome) -> Self {
        Self {
            category: o.category,
            productivity: o.productivity,
            rule: o.winner,
        }
    }
}

/// Every stored activity with what rules look at. Only what the privacy gate
/// stored has one.
pub fn stored_subjects(conn: &Connection) -> Result<Vec<(i64, Subject)>> {
    let mut genres = activity_genres(conn)?;
    let subjects = stored_activities(conn)?.into_iter();
    Ok(subjects
        .map(|(id, names, kind)| {
            let subject = Subject {
                exe: names.exe,
                kind,
                title: names.title,
                host: names.host,
                url: names.url,
                genre: genres.remove(&id),
            };
            (id, subject)
        })
        .collect())
}

/// The genre of each activity whose address has one.
fn activity_genres(conn: &Connection) -> Result<HashMap<i64, String>> {
    by_id(
        conn,
        "SELECT a.id, g.name FROM activities a \
         JOIN urls u ON u.id = a.url_id JOIN genres g ON g.id = u.genre_id",
    )
}

/// The rows of a query of an id and a value, by the id.
pub(crate) fn by_id<T: FromSql>(conn: &Connection, sql: &str) -> Result<HashMap<i64, T>> {
    let rows = conn
        .prepare_cached(sql)?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

pub(crate) fn stored_outcomes(conn: &Connection) -> Result<HashMap<i64, Stored>> {
    let rows = conn
        .prepare_cached(
            "SELECT activity_id, category_id, productivity, rule_id FROM activity_categories",
        )?
        .query_map([], |r| {
            let stored = Stored {
                category: r.get::<_, Option<i64>>(1)?.map(CategoryId),
                productivity: Productivity::from_level(r.get(2)?).unwrap_or_default(),
                rule: r.get(3)?,
            };
            Ok((r.get(0)?, stored))
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

fn write(conn: &mut Connection, rows: &[(i64, Stored)]) -> Result<()> {
    for batch in rows.chunks(BATCH) {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let mut upsert = tx.prepare_cached(
            "INSERT OR REPLACE INTO activity_categories \
                 (activity_id, category_id, productivity, rule_id) VALUES (?1, ?2, ?3, ?4)",
        )?;
        for (activity, s) in batch {
            upsert.execute(params![
                activity,
                s.category.map(|c| c.0),
                s.productivity.level(),
                s.rule
            ])?;
        }
        drop(upsert);
        tx.commit()?;
    }
    Ok(())
}

/// Whether an activity waits to be resolved; reads only.
fn any_new(conn: &Connection) -> Result<bool> {
    let found = conn
        .prepare_cached(
            "SELECT EXISTS (SELECT 1 FROM activities a WHERE NOT EXISTS \
                 (SELECT 1 FROM activity_categories c WHERE c.activity_id = a.id))",
        )?
        .query_row([], |r| r.get(0))?;
    Ok(found)
}

/// Resolves the activities that have no row yet: those recorded since the
/// last call, or while the module was off. Returns how many.
pub fn classify_new(conn: &mut Connection) -> Result<usize> {
    if !any_new(conn)? {
        return Ok(0);
    }
    let rules = Tree::load(conn)?.matcher();
    let known = stored_outcomes(conn)?;
    let rows: Vec<(i64, Stored)> = stored_subjects(conn)?
        .iter()
        .filter(|(activity, _)| !known.contains_key(activity))
        .map(|(activity, subject)| (*activity, Stored::from(&rules.resolve(subject))))
        .collect();
    write(conn, &rows)?;
    Ok(rows.len())
}

/// What a reader of categories calls first: resolves what is new, unless the
/// module is off (SPEC §5.3.3).
pub fn update(conn: &mut Connection) -> Result<()> {
    if MODULE_CATEGORIES.read(conn)? {
        classify_new(conn)?;
    }
    Ok(())
}

/// Resolves all activities again, unless the module is off: at the start of
/// the app, when the module is switched on and after an app's kind changed.
pub fn refresh(conn: &mut Connection) -> Result<()> {
    if MODULE_CATEGORIES.read(conn)? {
        recompute(conn)?;
    }
    Ok(())
}

/// Resolves every activity again and writes those that changed. Returns how
/// many. For a changed rule, and for what may have changed while nobody
/// looked, such as the kind of an app.
pub fn recompute(conn: &mut Connection) -> Result<usize> {
    let rules = Tree::load(conn)?.matcher();
    let known = stored_outcomes(conn)?;
    let rows: Vec<(i64, Stored)> = stored_subjects(conn)?
        .iter()
        .filter_map(|(activity, subject)| {
            let new = Stored::from(&rules.resolve(subject));
            (known.get(activity) != Some(&new)).then_some((*activity, new))
        })
        .collect();
    write(conn, &rows)?;
    tracing::info!(changed = rows.len(), "categories resolved again");
    Ok(rows.len())
}
