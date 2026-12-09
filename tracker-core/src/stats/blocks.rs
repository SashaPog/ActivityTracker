//! `stats_blocks` (SPEC §8, §9.2): one total per dashboard block, for the
//! Compact view's big numbers.

use rusqlite::{Connection, params};

use super::{CLIPPED_MAIN, TimeRange};
use crate::error::Result;

/// A block's totals in ms.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockTotals {
    /// Active + passive.
    pub used_ms: i64,
    /// Active only ("played" for games).
    pub active_ms: i64,
    /// Active + passive + afk ("open" time).
    pub open_ms: i64,
}

/// The totals of every block in a range.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Blocks {
    /// Focused apps of kind `browser`.
    pub browser: BlockTotals,
    /// Focused apps of kind `game`.
    pub games: BlockTotals,
    /// Everything else: kinds `app` and `system`, and alias or private time
    /// without an app. Desktop time (no app at all) is not in any block.
    pub apps: BlockTotals,
}

/// Totals per block in `range`, `main` layer only, away excluded. Alias and
/// private segments count in the block of their app's kind (SPEC §8).
pub fn stats_blocks(conn: &Connection, range: TimeRange) -> Result<Blocks> {
    let sql = format!(
        "WITH {CLIPPED_MAIN} \
         SELECT \
           CASE a.kind WHEN 'browser' THEN 0 WHEN 'game' THEN 1 ELSE 2 END AS blk, \
           sum(CASE WHEN c.state IN ('active', 'passive') THEN c.dur ELSE 0 END), \
           sum(CASE WHEN c.state = 'active' THEN c.dur ELSE 0 END), \
           sum(c.dur) \
         FROM clipped c \
         LEFT JOIN apps a ON a.id = c.app_id \
         WHERE c.state != 'away' AND NOT c.desktop \
         GROUP BY blk"
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let mut rows = stmt.query(params![range.from_ms, range.to_ms])?;
    let mut blocks = Blocks::default();
    while let Some(r) = rows.next()? {
        let totals = BlockTotals {
            used_ms: r.get(1)?,
            active_ms: r.get(2)?,
            open_ms: r.get(3)?,
        };
        match r.get::<_, i64>(0)? {
            0 => blocks.browser = totals,
            1 => blocks.games = totals,
            _ => blocks.apps = totals,
        }
    }
    Ok(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{open_in_memory, upsert_app};
    use crate::stats::fixture::Seg;

    const MIN: i64 = 60_000;
    const HOUR: i64 = 60 * MIN;

    fn app(conn: &Connection, exe: &str, kind: &str) -> i64 {
        let id = upsert_app(conn, exe, None, 0).expect("app").0;
        conn.execute(
            "UPDATE apps SET kind = ?1 WHERE id = ?2",
            rusqlite::params![kind, id],
        )
        .expect("kind");
        id
    }

    fn totals(used: i64, active: i64, open: i64) -> BlockTotals {
        BlockTotals {
            used_ms: used,
            active_ms: active,
            open_ms: open,
        }
    }

    #[test]
    fn empty_range_gives_zeros() {
        let conn = open_in_memory().expect("db");
        let r = TimeRange {
            from_ms: 0,
            to_ms: HOUR,
        };
        assert_eq!(stats_blocks(&conn, r).expect("query"), Blocks::default());
    }

    #[test]
    fn totals_split_by_app_kind() {
        let conn = open_in_memory().expect("db");
        let chrome = app(&conn, "chrome.exe", "browser");
        let game = app(&conn, "game.exe", "game");
        let code = app(&conn, "code.exe", "app");
        let explorer = app(&conn, "explorer.exe", "system");
        Seg::new(0, 10 * MIN, "active").app(chrome).insert(&conn);
        Seg::new(10 * MIN, 20 * MIN, "passive")
            .app(chrome)
            .insert(&conn);
        Seg::new(20 * MIN, 50 * MIN, "active")
            .app(game)
            .insert(&conn);
        Seg::new(50 * MIN, 60 * MIN, "passive")
            .app(game)
            .insert(&conn);
        Seg::new(60 * MIN, 80 * MIN, "afk").app(game).insert(&conn);
        Seg::new(80 * MIN, 85 * MIN, "active")
            .app(code)
            .insert(&conn);
        Seg::new(85 * MIN, 86 * MIN, "active")
            .app(explorer)
            .insert(&conn);
        Seg::new(86 * MIN, 87 * MIN, "active").insert(&conn); // Desktop: in no block
        Seg::new(87 * MIN, 99 * MIN, "away").insert(&conn); // not counted
        // Alias and private time follow their app's kind; without an app → Apps.
        Seg::new(99 * MIN, 101 * MIN, "active")
            .app(chrome)
            .private()
            .insert(&conn);
        conn.execute("INSERT INTO aliases (name) VALUES ('Reading')", [])
            .expect("alias");
        let reading = conn.last_insert_rowid();
        Seg::new(101 * MIN, 104 * MIN, "active")
            .alias(reading)
            .insert(&conn);
        Seg::new(0, HOUR, "passive")
            .app(chrome)
            .layer("bg_audio")
            .insert(&conn); // background: ignored

        let r = TimeRange {
            from_ms: 0,
            to_ms: 2 * HOUR,
        };
        assert_eq!(
            stats_blocks(&conn, r).expect("query"),
            Blocks {
                browser: totals(22 * MIN, 12 * MIN, 22 * MIN),
                games: totals(40 * MIN, 30 * MIN, 60 * MIN),
                apps: totals(9 * MIN, 9 * MIN, 9 * MIN),
            }
        );
    }

    #[test]
    fn clips_to_the_range() {
        let conn = open_in_memory().expect("db");
        let game = app(&conn, "game.exe", "game");
        Seg::new(0, 2 * HOUR, "active").app(game).insert(&conn);
        let r = TimeRange {
            from_ms: HOUR + 30 * MIN,
            to_ms: 3 * HOUR,
        };
        assert_eq!(
            stats_blocks(&conn, r).expect("query").games,
            totals(30 * MIN, 30 * MIN, 30 * MIN)
        );
    }
}
