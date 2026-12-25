//! A Hidden activity on screen (SPEC §6.3): its cover name, or "Private
//! time", as if it had been aliased. [`super::counted()`] does the same for
//! stored time.

use std::borrow::Cow;

use rusqlite::{Connection, OptionalExtension, params};
use tracker_base::live::LiveSnapshot;
use tracker_base::model::{AliasId, SampleKey};
use tracker_store::Result;

/// `snap` as it may be shown: Hidden names taken out, unless this thread may
/// see them.
pub fn covered<'a>(conn: &Connection, snap: &'a LiveSnapshot) -> Result<Cow<'a, LiveSnapshot>> {
    let any: bool = conn
        .prepare_cached("SELECT NOT revealed() AND EXISTS (SELECT 1 FROM hidden_activities)")?
        .query_row([], |r| r.get(0))?;
    if !any {
        return Ok(Cow::Borrowed(snap));
    }
    let mut out = snap.clone();
    let keys = out
        .pieces
        .iter_mut()
        .map(|p| &mut p.key)
        .chain(out.current.iter_mut().map(|c| &mut c.key))
        .chain(out.playing.iter_mut());
    for key in keys {
        cover(conn, key)?;
    }
    Ok(Cow::Owned(out))
}

fn cover(conn: &Connection, key: &mut SampleKey) -> Result<()> {
    let Some(app) = key
        .app_id
        .filter(|_| key.alias_id.is_none() && !key.private)
    else {
        return Ok(());
    };
    let rule: Option<(bool, Option<i64>)> = conn
        .prepare_cached(
            "SELECT pr.match_type = 'app', pr.alias_id FROM activities v \
             JOIN hidden_activities h ON h.activity_id = v.id \
             JOIN privacy_rules pr ON pr.id = h.rule_id \
             WHERE ifnull(v.app_id,0) = ?1 AND ifnull(v.site_id,0) = ifnull(?2,0) \
               AND ifnull(v.url_id,0) = ifnull(?3,0) AND ifnull(v.title_id,0) = ifnull(?4,0)",
        )?
        .query_row(
            params![
                app.0,
                key.site_id.map(|i| i.0),
                key.url_id.map(|i| i.0),
                key.title_id.map(|i| i.0),
            ],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((of_the_app, alias)) = rule else {
        return Ok(());
    };
    if of_the_app {
        key.app_id = None;
    }
    key.alias_id = alias.map(AliasId);
    key.private = alias.is_none();
    key.title_id = None;
    key.url_id = None;
    key.site_id = None;
    Ok(())
}

#[cfg(test)]
mod tests;
