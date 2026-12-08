//! `stats_top` (SPEC §8): the top entries of a dashboard block in a range.

use rusqlite::{Connection, params};

use super::{CLIPPED_MAIN, TimeRange};
use crate::error::{Error, Result};
use crate::model::{AliasId, AppId};

/// A dashboard block (SPEC §9.2). `Browser` (task 4.6) and `Games` are added
/// with their phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Block {
    /// Focused apps of kind `app` or `system`, plus "Desktop" (no window).
    Apps,
}

impl Block {
    /// SQL condition on `a.kind` (the segment's app, NULL for no app).
    const fn kind_filter(self) -> &'static str {
        match self {
            Block::Apps => "(a.kind IS NULL OR a.kind IN ('app', 'system'))",
        }
    }
}

/// What an entry groups (SPEC §8: alias segments group by alias, never by app).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TopKey {
    App(AppId),
    Alias(AliasId),
    /// "Private time".
    Private,
    /// No foreground window.
    Desktop,
}

/// One row of a block's top list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopEntry {
    pub key: TopKey,
    /// The app's display name (falls back to its exe name) or the alias name.
    /// `None` for `Private` and `Desktop`, which the UI labels itself.
    pub name: Option<String>,
    /// Lowercase exe name, for apps only.
    pub exe_name: Option<String>,
    /// Active + passive.
    pub used_ms: i64,
    /// Active only ("played" for games).
    pub active_ms: i64,
    /// Active + passive + afk ("open" time).
    pub open_ms: i64,
}

/// The top `limit` entries of `block` in `range`: most used time first, then
/// most open time, then by name. Away time is not counted; entries with only
/// AFK time are kept (they have open time).
pub fn stats_top(
    conn: &Connection,
    range: TimeRange,
    block: Block,
    limit: u32,
) -> Result<Vec<TopEntry>> {
    // `grp`: 0 private, 1 alias, 2 desktop, 3 app — precedence as in §6.3.
    let sql = format!(
        "WITH {CLIPPED_MAIN} \
         SELECT grp, gid, name, exe_name, \
                sum(CASE WHEN state IN ('active', 'passive') THEN dur ELSE 0 END) AS used, \
                sum(CASE WHEN state = 'active' THEN dur ELSE 0 END) AS active, \
                sum(dur) AS open \
         FROM ( \
           SELECT c.state, c.dur, \
                  CASE WHEN c.private THEN 0 WHEN c.alias_id IS NOT NULL THEN 1 \
                       WHEN c.app_id IS NULL THEN 2 ELSE 3 END AS grp, \
                  CASE WHEN c.private THEN NULL WHEN c.alias_id IS NOT NULL THEN c.alias_id \
                       ELSE c.app_id END AS gid, \
                  CASE WHEN c.private THEN NULL WHEN c.alias_id IS NOT NULL THEN al.name \
                       ELSE coalesce(a.display_name, a.exe_name) END AS name, \
                  CASE WHEN c.private OR c.alias_id IS NOT NULL THEN NULL \
                       ELSE a.exe_name END AS exe_name \
           FROM clipped c \
           LEFT JOIN apps a ON a.id = c.app_id \
           LEFT JOIN aliases al ON al.id = c.alias_id \
           WHERE c.state != 'away' AND {kind} \
         ) \
         GROUP BY grp, gid \
         HAVING open > 0 \
         ORDER BY used DESC, open DESC, name IS NULL, name, grp, gid \
         LIMIT ?3",
        kind = block.kind_filter(),
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let rows = stmt
        .query_map(params![range.from_ms, range.to_ms, limit], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, Option<i64>>(1)?,
                TopEntry {
                    key: TopKey::Desktop, // set below
                    name: r.get(2)?,
                    exe_name: r.get(3)?,
                    used_ms: r.get(4)?,
                    active_ms: r.get(5)?,
                    open_ms: r.get(6)?,
                },
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    rows.into_iter()
        .map(|(grp, gid, mut entry)| {
            entry.key = match (grp, gid) {
                (0, _) => TopKey::Private,
                (1, Some(id)) => TopKey::Alias(AliasId(id)),
                (2, _) => TopKey::Desktop,
                (3, Some(id)) => TopKey::App(AppId(id)),
                _ => {
                    return Err(Error::Invariant(format!(
                        "unexpected top group {grp} (id present: {})",
                        gid.is_some()
                    )));
                }
            };
            Ok(entry)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, NaiveDate};

    use super::*;
    use crate::db::{open_in_memory, upsert_app};
    use crate::stats::day_range;
    use crate::stats::fixture::Seg;

    const MIN: i64 = 60_000;
    const HOUR: i64 = 60 * MIN;
    const ALL: TimeRange = TimeRange {
        from_ms: 0,
        to_ms: 24 * HOUR,
    };

    fn app(conn: &Connection, exe: &str) -> i64 {
        upsert_app(conn, exe, None, 0).expect("app").0
    }

    fn alias(conn: &Connection, name: &str) -> i64 {
        conn.execute("INSERT INTO aliases (name) VALUES (?1)", [name])
            .expect("alias");
        conn.last_insert_rowid()
    }

    fn entry(key: TopKey, name: Option<&str>, used: i64, active: i64, open: i64) -> TopEntry {
        let exe_name = match key {
            TopKey::App(_) => name.map(Into::into),
            _ => None,
        };
        TopEntry {
            key,
            name: name.map(Into::into),
            exe_name,
            used_ms: used,
            active_ms: active,
            open_ms: open,
        }
    }

    #[test]
    fn ranks_apps_by_used_time_with_open_and_active() {
        let conn = open_in_memory().expect("db");
        let code = app(&conn, "code.exe");
        let vlc = app(&conn, "vlc.exe");
        let calc = app(&conn, "calc.exe");
        Seg::new(0, 30 * MIN, "active").app(code).insert(&conn);
        Seg::new(30 * MIN, 40 * MIN, "afk").app(code).insert(&conn);
        Seg::new(40 * MIN, 45 * MIN, "active")
            .app(vlc)
            .insert(&conn);
        Seg::new(45 * MIN, 85 * MIN, "passive")
            .app(vlc)
            .insert(&conn);
        Seg::new(85 * MIN, 95 * MIN, "afk").app(calc).insert(&conn); // only AFK
        Seg::new(95 * MIN, 99 * MIN, "away").insert(&conn); // not counted
        Seg::new(99 * MIN, 100 * MIN, "active").insert(&conn); // Desktop
        Seg::new(0, HOUR, "passive")
            .app(vlc)
            .layer("bg_audio")
            .insert(&conn); // background: ignored

        assert_eq!(
            stats_top(&conn, ALL, Block::Apps, 10).expect("query"),
            [
                entry(
                    TopKey::App(AppId(vlc)),
                    Some("vlc.exe"),
                    45 * MIN,
                    5 * MIN,
                    45 * MIN
                ),
                entry(
                    TopKey::App(AppId(code)),
                    Some("code.exe"),
                    30 * MIN,
                    30 * MIN,
                    40 * MIN
                ),
                entry(TopKey::Desktop, None, MIN, MIN, MIN),
                entry(TopKey::App(AppId(calc)), Some("calc.exe"), 0, 0, 10 * MIN),
            ]
        );
    }

    #[test]
    fn limit_truncates_and_ties_break_by_name() {
        let conn = open_in_memory().expect("db");
        let b = app(&conn, "b.exe");
        let a = app(&conn, "a.exe");
        let c = app(&conn, "c.exe");
        Seg::new(0, MIN, "active").app(b).insert(&conn);
        Seg::new(MIN, 2 * MIN, "active").app(a).insert(&conn);
        Seg::new(2 * MIN, 3 * MIN, "active").app(c).insert(&conn);

        let top = stats_top(&conn, ALL, Block::Apps, 2).expect("query");
        let keys: Vec<_> = top.iter().map(|e| e.key).collect();
        assert_eq!(keys, [TopKey::App(AppId(a)), TopKey::App(AppId(b))]);
        assert!(
            stats_top(&conn, ALL, Block::Apps, 0)
                .expect("query")
                .is_empty()
        );
    }

    #[test]
    fn display_name_wins_over_exe_name() {
        let conn = open_in_memory().expect("db");
        let code = app(&conn, "code.exe");
        conn.execute(
            "UPDATE apps SET display_name = 'Visual Studio Code' WHERE id = ?1",
            [code],
        )
        .expect("update");
        Seg::new(0, MIN, "active").app(code).insert(&conn);

        let top = stats_top(&conn, ALL, Block::Apps, 10).expect("query");
        assert_eq!(top[0].name.as_deref(), Some("Visual Studio Code"));
        assert_eq!(top[0].exe_name.as_deref(), Some("code.exe"));
    }

    #[test]
    fn aliases_and_private_time_group_apart_from_apps() {
        let conn = open_in_memory().expect("db");
        let chrome = app(&conn, "notepad.exe");
        let reading = alias(&conn, "Reading");
        Seg::new(0, 10 * MIN, "active").app(chrome).insert(&conn);
        // Alias segments of the same app group under the alias.
        Seg::new(10 * MIN, 30 * MIN, "active")
            .app(chrome)
            .alias(reading)
            .insert(&conn);
        Seg::new(30 * MIN, 35 * MIN, "passive")
            .alias(reading)
            .insert(&conn);
        // Private time, with or without an app, is one entry.
        Seg::new(35 * MIN, 50 * MIN, "active")
            .app(chrome)
            .private()
            .insert(&conn);
        Seg::new(50 * MIN, 60 * MIN, "afk").private().insert(&conn);

        assert_eq!(
            stats_top(&conn, ALL, Block::Apps, 10).expect("query"),
            [
                entry(
                    TopKey::Alias(AliasId(reading)),
                    Some("Reading"),
                    25 * MIN,
                    20 * MIN,
                    25 * MIN
                ),
                entry(TopKey::Private, None, 15 * MIN, 15 * MIN, 25 * MIN),
                entry(
                    TopKey::App(AppId(chrome)),
                    Some("notepad.exe"),
                    10 * MIN,
                    10 * MIN,
                    10 * MIN
                ),
            ]
        );
    }

    #[test]
    fn apps_block_excludes_browsers_and_games() {
        let conn = open_in_memory().expect("db");
        let code = app(&conn, "code.exe");
        let chrome = app(&conn, "chrome.exe");
        let game = app(&conn, "game.exe");
        let explorer = app(&conn, "explorer.exe");
        conn.execute_batch(&format!(
            "UPDATE apps SET kind = 'browser' WHERE id = {chrome}; \
             UPDATE apps SET kind = 'game' WHERE id = {game}; \
             UPDATE apps SET kind = 'system' WHERE id = {explorer};"
        ))
        .expect("kinds");
        Seg::new(0, MIN, "active").app(code).insert(&conn);
        Seg::new(MIN, 3 * MIN, "active").app(chrome).insert(&conn);
        Seg::new(3 * MIN, 6 * MIN, "active").app(game).insert(&conn);
        Seg::new(6 * MIN, 8 * MIN, "active")
            .app(explorer)
            .insert(&conn);

        let keys: Vec<_> = stats_top(&conn, ALL, Block::Apps, 10)
            .expect("query")
            .into_iter()
            .map(|e| e.key)
            .collect();
        assert_eq!(
            keys,
            [TopKey::App(AppId(explorer)), TopKey::App(AppId(code))]
        );
    }

    #[test]
    fn midnight_crossing_segments_are_clipped_per_day() {
        // UTC+2, day starts at 04:00 local.
        let tz = FixedOffset::east_opt(2 * 3600).expect("offset");
        let day = |d| NaiveDate::from_ymd_opt(2026, 12, d).expect("date");
        let d9 = day_range(&tz, day(9), 4).expect("range");
        let d10 = day_range(&tz, day(10), 4).expect("range");
        let conn = open_in_memory().expect("db");
        let code = app(&conn, "code.exe");
        let vlc = app(&conn, "vlc.exe");
        // code: 23:30–00:30 local, inside Dec 9.
        Seg::new(
            d9.from_ms + 19 * HOUR + 30 * MIN,
            d9.from_ms + 20 * HOUR + 30 * MIN,
            "active",
        )
        .app(code)
        .insert(&conn);
        // vlc: 03:00–06:00 local Dec 10, crosses the day start: 1 h + 2 h.
        Seg::new(d10.from_ms - HOUR, d10.from_ms + 2 * HOUR, "passive")
            .app(vlc)
            .insert(&conn);

        assert_eq!(
            stats_top(&conn, d9, Block::Apps, 10).expect("query"),
            [
                entry(TopKey::App(AppId(code)), Some("code.exe"), HOUR, HOUR, HOUR),
                entry(TopKey::App(AppId(vlc)), Some("vlc.exe"), HOUR, 0, HOUR),
            ]
        );
        assert_eq!(
            stats_top(&conn, d10, Block::Apps, 10).expect("query"),
            [entry(
                TopKey::App(AppId(vlc)),
                Some("vlc.exe"),
                2 * HOUR,
                0,
                2 * HOUR
            )]
        );
    }
}
