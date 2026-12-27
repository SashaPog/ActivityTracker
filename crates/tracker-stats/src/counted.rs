//! What counts, for every statistic (SPEC §8): which rows of a layer lie in
//! a range and for how long, whether that is used time, which dashboard block
//! it belongs to and whose time it is. A rule that hides time goes here too.
//!
//! The same rules for time that is not stored yet are below the SQL; a test
//! compares the two.

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
use rusqlite::{Connection, OptionalExtension, Row};
use tracker_base::model::{AppId, Layer, SampleKey, State};
use tracker_store::Result;

/// A dashboard block (SPEC §9.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "snake_case")]
pub enum Block {
    /// Focused apps of kind `browser`, by site (task 4.6).
    Browser,
    /// Focused apps of kind `game`.
    Games,
    /// Everything else: kinds `app` and `system`, and alias or private time
    /// without an app. Desktop time (no app at all) is in no block.
    Apps,
}

/// The block of the app `a`, which may be missing.
const BLOCK: &str = "CASE a.kind WHEN 'browser' THEN 'browser' WHEN 'game' THEN 'games' \
     ELSE 'apps' END";

impl Block {
    pub const fn as_str(self) -> &'static str {
        match self {
            Block::Browser => "browser",
            Block::Games => "games",
            Block::Apps => "apps",
        }
    }
}

impl FromSql for Block {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "browser" => Ok(Block::Browser),
            "games" => Ok(Block::Games),
            "apps" => Ok(Block::Apps),
            _ => Err(FromSqlError::InvalidType),
        }
    }
}

/// What a row `c` of [`counted`] names: its app `a`, site `s`, page `u`,
/// title `t` and alias `al`, each if it has one.
pub const NAMED: &str = "LEFT JOIN apps a ON a.id = c.app_id \
     LEFT JOIN sites s ON s.id = c.site_id \
     LEFT JOIN urls u ON u.id = c.url_id \
     LEFT JOIN titles t ON t.id = c.title_id \
     LEFT JOIN aliases al ON al.id = c.alias_id";

/// How many rows after a range are looked at to find where reading can stop.
/// The segments of a layer don't overlap, so one would do; the others are for
/// rows written while the PC's clock was wrong.
const LOOK_AHEAD: u32 = 16;

/// The table `counted` for a `WITH`: the segments of `layer` overlapping
/// `[?1, ?2)`, cut to it (SPEC §5.2).
///
/// - `from_ms`, `to_ms`, `dur`: the time inside the range
/// - `state`; `nobody`: no app, alias or private flag. Such time is away or
///   desktop time (desktop, shell, a minimized window). The state isn't
///   checked here, because that would cost a quarter more per query
/// - `app_id`, `alias_id`, `private`, `site_id`, `url_id`, `title_id`: as
///   they may be shown, a Hidden activity under its cover (SPEC §6.3)
/// - `activity_id`, `stored_alias_id`: as stored, for what does not show a
///   name, such as the category a Hidden activity keeps
///
/// It reads only rows near the range, however long the history is: those
/// that end after `?1` (`INDEXED BY`, task R.0.6: SQLite can't know that these
/// are few), and no further than the first rows that start after `?2`.
pub fn counted(layer: Layer) -> String {
    let hidden = if layer == Layer::Main {
        ""
    } else {
        HIDDEN_BY_LIST
    };
    format!("{} {hidden})", rows(layer))
}

/// [`counted`] with everything that was recorded, also what a background
/// list hides now: what the lists are chosen from.
pub(crate) fn recorded(layer: Layer) -> String {
    format!("{})", rows(layer))
}

/// A background row that the working list keeps out, while that list also
/// hides past time (SPEC §3.3). Nothing is deleted.
const HIDDEN_BY_LIST: &str = "AND NOT EXISTS ( \
     SELECT 1 FROM settings w JOIN settings p \
            ON p.key = 'counts.background.' || w.value || '.hide_past' \
     WHERE w.key = 'counts.background.list' \
       AND (w.value = 'allow') != EXISTS ( \
           SELECT 1 FROM count_lists l \
           WHERE l.part = 'background' AND l.list = w.value \
             AND (l.app_id = s.app_id OR l.site_id = s.site_id)))";

/// The query of [`counted`], not yet closed.
fn rows(layer: Layer) -> String {
    let layer = layer.as_str();
    let last = i64::MAX;
    format!(
        "counted AS ( \
         SELECT max(s.start_ms, ?1) AS from_ms, min(s.end_ms, ?2) AS to_ms, \
                min(s.end_ms, ?2) - max(s.start_ms, ?1) AS dur, s.state, \
                (s.app_id IS NULL AND s.alias_id IS NULL AND NOT s.private) AS nobody, \
                CASE WHEN pr.match_type IS NOT 'app' THEN s.app_id END AS app_id, \
                CASE WHEN h.activity_id IS NULL THEN s.alias_id ELSE pr.alias_id END AS alias_id, \
                CASE WHEN h.activity_id IS NULL THEN s.private \
                     ELSE pr.alias_id IS NULL END AS private, \
                CASE WHEN h.activity_id IS NULL THEN s.site_id END AS site_id, \
                CASE WHEN h.activity_id IS NULL THEN s.url_id END AS url_id, \
                CASE WHEN h.activity_id IS NULL THEN s.title_id END AS title_id, \
                s.activity_id, s.alias_id AS stored_alias_id, s.passive_reason \
         FROM segments s INDEXED BY seg_layer_end \
         LEFT JOIN hidden_activities h \
                ON h.activity_id = s.activity_id AND NOT revealed() \
         LEFT JOIN privacy_rules pr ON pr.id = h.rule_id \
         WHERE s.layer = '{layer}' AND s.end_ms > ?1 AND s.start_ms < ?2 \
           AND s.end_ms <= coalesce( \
             (SELECT n.end_ms FROM segments n INDEXED BY seg_layer_start \
              WHERE n.layer = '{layer}' AND n.start_ms >= ?2 \
              ORDER BY n.start_ms LIMIT 1 OFFSET {LOOK_AHEAD}), \
             {last})"
    )
}

/// Whose time a row `c` of [`counted`] is, with its app `a`: the kind of
/// owner, and its id in that owner's table. Alias and private time is never
/// the app's (SPEC §6.3), and a browser's is its site's.
pub(crate) const WHO: &str = "CASE WHEN c.private THEN 'private' \
     WHEN c.alias_id IS NOT NULL THEN 'alias' WHEN a.kind IS NOT 'browser' THEN 'app' \
     WHEN c.site_id IS NOT NULL THEN 'site' ELSE 'no_site' END";
pub(crate) const WHO_ID: &str = "CASE WHEN c.private THEN NULL \
     WHEN c.alias_id IS NOT NULL THEN c.alias_id \
     WHEN a.kind IS NOT 'browser' THEN c.app_id ELSE c.site_id END";

/// [`counted`] of the `main` layer, and the table `used`: its used time
/// (neither away nor desktop) with
///
/// - `block`: see [`Block`]
/// - `who`, `who_id`: whose time it is. Alias and private time is never the
///   app's (SPEC §6.3), and a browser's is its site's
/// - `state`, `dur`, `url_id`, `title_id`
pub fn used() -> String {
    format!(
        "{}, used AS ( \
         SELECT {BLOCK} AS block, {WHO} AS who, {WHO_ID} AS who_id, \
                c.state, c.dur, c.url_id, c.title_id \
         FROM counted c LEFT JOIN apps a ON a.id = c.app_id \
         WHERE c.state != 'away' AND NOT c.nobody)",
        counted(Layer::Main)
    )
}

/// Used time per state in ms.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Times {
    /// Active ("played" for games).
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
}

impl Times {
    /// The columns [`Times::read`] takes, summed over rows of [`used`].
    pub const SUMS: &str = "sum(CASE WHEN state = 'active'  THEN dur END), \
         sum(CASE WHEN state = 'passive' THEN dur END), \
         sum(CASE WHEN state = 'afk'     THEN dur END)";

    /// Reads [`Times::SUMS`], of which `first` is the first column.
    pub fn read(r: &Row<'_>, first: usize) -> rusqlite::Result<Self> {
        // A sum over nothing is NULL: the sums leave out the zeros, which cost.
        let ms = |i| Ok::<i64, rusqlite::Error>(r.get::<_, Option<i64>>(i)?.unwrap_or(0));
        Ok(Self {
            active_ms: ms(first)?,
            passive_ms: ms(first + 1)?,
            afk_ms: ms(first + 2)?,
        })
    }

    /// Used time (SPEC §8): active + passive + afk ("open" for games).
    pub fn used_ms(&self) -> i64 {
        self.active_ms + self.passive_ms + self.afk_ms
    }
}

// ---- The same for time that is not stored yet -----------------------------

/// Desktop time: `nobody` of [`counted`], and not away.
pub fn is_desktop(key: &SampleKey) -> bool {
    key.state != State::Away && key.app_id.is_none() && key.alias_id.is_none() && !key.private
}

/// Whether [`used`] has it.
pub fn is_used(key: &SampleKey) -> bool {
    key.state != State::Away && !is_desktop(key)
}

/// `block` of [`used`] for time of `app`.
pub fn block_of(conn: &Connection, app: Option<AppId>) -> Result<Block> {
    let Some(app) = app else {
        return Ok(Block::Apps);
    };
    let sql = format!("SELECT {BLOCK} FROM apps a WHERE a.id = ?1");
    let block = conn.prepare_cached(&sql)?.query_row([app.0], |r| r.get(0));
    Ok(block.optional()?.unwrap_or(Block::Apps))
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{AliasId, AppKind, AwayReason};
    use tracker_store::{open_in_memory, set_app_kind, upsert_app};

    use super::*;
    use crate::fixture::Seg;

    const KINDS: [AppKind; 4] = [
        AppKind::Browser,
        AppKind::Game,
        AppKind::App,
        AppKind::System,
    ];

    /// Whether it is desktop time, and its block if it is used time.
    fn stored(conn: &Connection, key: &SampleKey) -> (bool, Option<Block>) {
        conn.execute("DELETE FROM segments", []).expect("clear");
        let seg = Seg {
            app: key.app_id.map(|a| a.0),
            alias: key.alias_id.map(|a| a.0),
            private: key.private,
            ..Seg::new(0, 10, key.state.as_str())
        };
        seg.insert(conn);
        let used = used();
        let sql = format!(
            "WITH {used} SELECT c.state != 'away' AND c.nobody, u.block FROM counted c LEFT JOIN used u"
        );
        conn.query_row(&sql, [0, 10], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("row")
    }

    /// Every state, without an app and with one of each kind, as itself, as
    /// an alias and as private time.
    #[test]
    fn stored_and_live_time_follow_the_same_rules() {
        let conn = open_in_memory().expect("db");
        conn.execute("INSERT INTO aliases (name) VALUES ('Reading')", [])
            .expect("alias");
        let apps = KINDS.map(|kind| {
            let app = upsert_app(&conn, kind.as_str(), None, 0).expect("app");
            set_app_kind(&conn, app, Some(kind)).expect("kind");
            Some(app)
        });
        let whose = [(None, false), (Some(AliasId(1)), false), (None, true)];
        for state in [State::Active, State::Passive, State::Afk, State::Away] {
            for app_id in std::iter::once(None).chain(apps) {
                for (alias_id, private) in whose {
                    let key = SampleKey {
                        state,
                        app_id,
                        alias_id,
                        addr_hash: None,
                        private,
                        ..SampleKey::away(AwayReason::Lock)
                    };
                    let block = block_of(&conn, app_id).expect("block");
                    let live = (is_desktop(&key), is_used(&key).then_some(block));
                    assert_eq!(stored(&conn, &key), live, "{key:?}");
                }
            }
        }
    }
}
