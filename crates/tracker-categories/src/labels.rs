//! The category and productivity of single pieces of time, for a view that
//! shows them one by one (the timeline, SPEC §9.3).

use std::collections::HashMap;

use rusqlite::Connection;
use tracker_base::model::CategoryId;
use tracker_store::Result;

use crate::classify::stored_outcomes;
use crate::model::Productivity;

/// What a piece of time was.
pub type Label = (Option<CategoryId>, Productivity);

/// What every activity and alias is.
#[derive(Debug, Default)]
pub struct Labels {
    activities: HashMap<i64, Label>,
    aliases: HashMap<i64, Label>,
}

impl Labels {
    pub fn load(conn: &Connection) -> Result<Self> {
        let activities = stored_outcomes(conn)?
            .into_iter()
            .map(|(id, s)| (id, (s.category, s.productivity)))
            .collect();
        let aliases = conn
            .prepare_cached(
                "SELECT al.id, al.category_id, c.default_productivity FROM aliases al \
                 JOIN categories c ON c.id = al.category_id",
            )?
            .query_map([], |r| {
                let level = Productivity::from_level(r.get(2)?).unwrap_or_default();
                Ok((
                    r.get(0)?,
                    (r.get::<_, Option<i64>>(1)?.map(CategoryId), level),
                ))
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Self {
            activities,
            aliases,
        })
    }

    /// By the activity where there is one, else by the alias; `None` for
    /// time that has neither.
    pub fn of(&self, activity: Option<i64>, alias: Option<i64>) -> Option<Label> {
        let found = match activity {
            Some(id) => self.activities.get(&id),
            None => self.aliases.get(&alias?),
        };
        Some(found.copied().unwrap_or_default())
    }
}
