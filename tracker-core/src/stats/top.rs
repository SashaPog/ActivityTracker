//! `stats_top` (SPEC §8): the top entries of a dashboard block in a range.

use rusqlite::{Connection, params};

use super::{CLIPPED_MAIN, TimeRange};
use crate::error::{Error, Result};
use crate::model::{AliasId, AppId};

/// A dashboard block (SPEC §9.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Block {
    /// Focused apps of kind `browser`, by site (task 4.6).
    Browser,
    /// Focused apps of kind `game`.
    Games,
    /// Focused apps of kind `app` or `system`. Desktop time (no app) is in no
    /// block (SPEC §8).
    Apps,
}

impl Block {
    /// SQL condition on `a.kind` (the segment's app, NULL for no app).
    pub(crate) const fn kind_filter(self) -> &'static str {
        match self {
            Block::Browser => "a.kind = 'browser'",
            Block::Games => "a.kind = 'game'",
            Block::Apps => "(a.kind IS NULL OR a.kind IN ('app', 'system'))",
        }
    }
}

/// What an entry groups (SPEC §8: alias segments group by alias, never by app).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum TopKey {
    App(AppId),
    Alias(AliasId),
    /// "Private time".
    Private,
    /// A registrable domain (eTLD+1), or `(browser)` for the browsers' own
    /// pages (Browser block).
    Site(String),
    /// Browser time without extension data (Browser block).
    NoSite,
}

/// A block's top entries and how many there are in all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopList {
    pub entries: Vec<TopEntry>,
    /// All entries before the limit ("+ N more" = `total - entries.len()`).
    pub total: usize,
}

/// One row of a block's top list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopEntry {
    pub key: TopKey,
    /// The app's display name (falls back to its exe name) or the alias name.
    /// `None` for `Private`, which the UI labels itself.
    pub name: Option<String>,
    /// Lowercase exe name, for apps only.
    pub exe_name: Option<String>,
    /// Active ("played" for games).
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
}

impl TopEntry {
    /// Used time (SPEC §8): active + passive + afk.
    pub fn used_ms(&self) -> i64 {
        self.active_ms + self.passive_ms + self.afk_ms
    }
}

/// The top `limit` entries of `block` in `range`: most used time first, then
/// most active time, then by name. Away and desktop time are not counted.
/// Used time of one site (registrable domain) in `range`, as the Browser
/// block counts it (no alias or private time).
pub fn site_used_ms(conn: &Connection, range: TimeRange, domain: &str) -> Result<i64> {
    Ok(sites(conn, range)?
        .iter()
        .filter(|e| matches!(&e.key, TopKey::Site(d) if d == domain))
        .map(|e| e.active_ms + e.passive_ms + e.afk_ms)
        .sum())
}

pub fn stats_top(conn: &Connection, range: TimeRange, block: Block, limit: u32) -> Result<TopList> {
    let mut entries = match block {
        Block::Browser => sites(conn, range)?,
        Block::Games | Block::Apps => apps(conn, range, block)?,
    };
    let total = entries.len();
    entries.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    Ok(TopList { entries, total })
}

/// Ranking order (SPEC §8): used, then active, then name (unnamed last).
fn rank(a: &TopEntry, b: &TopEntry) -> std::cmp::Ordering {
    b.used_ms()
        .cmp(&a.used_ms())
        .then(b.active_ms.cmp(&a.active_ms))
        .then(a.name.is_none().cmp(&b.name.is_none()))
        .then(a.name.cmp(&b.name))
}

/// Browser block: private and alias time as in the other blocks; the rest
/// by registrable domain of its site, and browser time without a site as
/// one "no site data" entry.
fn sites(conn: &Connection, range: TimeRange) -> Result<Vec<TopEntry>> {
    let sql = format!(
        "WITH {CLIPPED_MAIN} \
         SELECT grp, gid, name, \
                sum(CASE WHEN state = 'active'  THEN dur ELSE 0 END), \
                sum(CASE WHEN state = 'passive' THEN dur ELSE 0 END), \
                sum(CASE WHEN state = 'afk'     THEN dur ELSE 0 END) \
         FROM ( \
           SELECT c.state, c.dur, \
                  CASE WHEN c.private THEN 0 WHEN c.alias_id IS NOT NULL THEN 1 \
                       WHEN c.site_id IS NOT NULL THEN 2 ELSE 3 END AS grp, \
                  CASE WHEN c.private THEN NULL WHEN c.alias_id IS NOT NULL THEN c.alias_id \
                       ELSE c.site_id END AS gid, \
                  CASE WHEN c.private THEN NULL WHEN c.alias_id IS NOT NULL THEN al.name \
                       ELSE si.domain END AS name \
           FROM clipped c \
           LEFT JOIN apps a ON a.id = c.app_id \
           LEFT JOIN aliases al ON al.id = c.alias_id \
           LEFT JOIN sites si ON si.id = c.site_id \
           WHERE c.state != 'away' AND NOT c.desktop AND {kind} \
         ) \
         GROUP BY grp, gid",
        kind = Block::Browser.kind_filter(),
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let rows = stmt
        .query_map(params![range.from_ms, range.to_ms], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, Option<i64>>(1)?,
                r.get::<_, Option<String>>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, i64>(4)?,
                r.get::<_, i64>(5)?,
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    let mut by_key: std::collections::HashMap<TopKey, TopEntry> = std::collections::HashMap::new();
    for (grp, gid, name, active, passive, afk) in rows {
        let (key, name) = match (grp, gid, name) {
            (0, _, _) => (TopKey::Private, None),
            (1, Some(id), name) => (TopKey::Alias(AliasId(id)), name),
            (2, Some(_), Some(domain)) => {
                let site = crate::browser::psl::registrable_domain(&domain).to_owned();
                (TopKey::Site(site.clone()), Some(site))
            }
            (3, _, _) => (TopKey::NoSite, None),
            _ => {
                return Err(Error::Invariant(format!(
                    "unexpected top site group {grp} (id present: {})",
                    gid.is_some()
                )));
            }
        };
        let e = by_key.entry(key.clone()).or_insert(TopEntry {
            key,
            name,
            exe_name: None,
            active_ms: 0,
            passive_ms: 0,
            afk_ms: 0,
        });
        e.active_ms += active;
        e.passive_ms += passive;
        e.afk_ms += afk;
    }
    let mut entries: Vec<TopEntry> = by_key.into_values().filter(|e| e.used_ms() > 0).collect();
    entries.sort_by(rank);
    Ok(entries)
}

/// Apps and Games blocks: by app, alias or private time.
fn apps(conn: &Connection, range: TimeRange, block: Block) -> Result<Vec<TopEntry>> {
    // `grp`: 0 private, 1 alias, 2 app — precedence as in §6.3.
    let sql = format!(
        "WITH {CLIPPED_MAIN} \
         SELECT grp, gid, name, exe_name, \
                sum(CASE WHEN state = 'active'  THEN dur ELSE 0 END) AS active, \
                sum(CASE WHEN state = 'passive' THEN dur ELSE 0 END) AS passive, \
                sum(CASE WHEN state = 'afk'     THEN dur ELSE 0 END) AS afk, \
                sum(dur) AS used \
         FROM ( \
           SELECT c.state, c.dur, \
                  CASE WHEN c.private THEN 0 WHEN c.alias_id IS NOT NULL THEN 1 \
                       ELSE 2 END AS grp, \
                  CASE WHEN c.private THEN NULL WHEN c.alias_id IS NOT NULL THEN c.alias_id \
                       ELSE c.app_id END AS gid, \
                  CASE WHEN c.private THEN NULL WHEN c.alias_id IS NOT NULL THEN al.name \
                       ELSE coalesce(a.display_name, a.exe_name) END AS name, \
                  CASE WHEN c.private OR c.alias_id IS NOT NULL THEN NULL \
                       ELSE a.exe_name END AS exe_name \
           FROM clipped c \
           LEFT JOIN apps a ON a.id = c.app_id \
           LEFT JOIN aliases al ON al.id = c.alias_id \
           WHERE c.state != 'away' AND NOT c.desktop AND {kind} \
         ) \
         GROUP BY grp, gid \
         HAVING used > 0 \
         ORDER BY used DESC, active DESC, name IS NULL, name, grp, gid",
        kind = block.kind_filter(),
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let rows = stmt
        .query_map(params![range.from_ms, range.to_ms], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, Option<i64>>(1)?,
                TopEntry {
                    key: TopKey::Private, // set below
                    name: r.get(2)?,
                    exe_name: r.get(3)?,
                    active_ms: r.get(4)?,
                    passive_ms: r.get(5)?,
                    afk_ms: r.get(6)?,
                },
            ))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    rows.into_iter()
        .map(|(grp, gid, mut entry)| {
            entry.key = match (grp, gid) {
                (0, _) => TopKey::Private,
                (1, Some(id)) => TopKey::Alias(AliasId(id)),
                (2, Some(id)) => TopKey::App(AppId(id)),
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

    fn entry(key: TopKey, name: Option<&str>, active: i64, passive: i64, afk: i64) -> TopEntry {
        let exe_name = match key {
            TopKey::App(_) => name.map(Into::into),
            _ => None,
        };
        TopEntry {
            key,
            name: name.map(Into::into),
            exe_name,
            active_ms: active,
            passive_ms: passive,
            afk_ms: afk,
        }
    }

    #[test]
    fn ranks_apps_by_used_time_then_active() {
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
        Seg::new(99 * MIN, 100 * MIN, "active").insert(&conn); // Desktop: not listed
        Seg::new(0, HOUR, "passive")
            .app(vlc)
            .layer("bg_audio")
            .insert(&conn); // background: ignored

        assert_eq!(
            stats_top(&conn, ALL, Block::Apps, 10)
                .expect("query")
                .entries,
            [
                entry(
                    TopKey::App(AppId(vlc)),
                    Some("vlc.exe"),
                    5 * MIN,
                    40 * MIN,
                    0
                ),
                entry(
                    TopKey::App(AppId(code)),
                    Some("code.exe"),
                    30 * MIN,
                    0,
                    10 * MIN
                ),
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

        let top = stats_top(&conn, ALL, Block::Apps, 2)
            .expect("query")
            .entries;
        let keys: Vec<_> = top.iter().map(|e| e.key.clone()).collect();
        assert_eq!(keys, [TopKey::App(AppId(a)), TopKey::App(AppId(b))]);
        assert!(
            stats_top(&conn, ALL, Block::Apps, 0)
                .expect("query")
                .entries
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

        let top = stats_top(&conn, ALL, Block::Apps, 10)
            .expect("query")
            .entries;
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
            stats_top(&conn, ALL, Block::Apps, 10)
                .expect("query")
                .entries,
            [
                entry(
                    TopKey::Alias(AliasId(reading)),
                    Some("Reading"),
                    20 * MIN,
                    5 * MIN,
                    0
                ),
                entry(TopKey::Private, None, 15 * MIN, 0, 10 * MIN),
                entry(
                    TopKey::App(AppId(chrome)),
                    Some("notepad.exe"),
                    10 * MIN,
                    0,
                    0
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
            .entries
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
            stats_top(&conn, d9, Block::Apps, 10)
                .expect("query")
                .entries,
            [
                entry(TopKey::App(AppId(code)), Some("code.exe"), HOUR, 0, 0),
                entry(TopKey::App(AppId(vlc)), Some("vlc.exe"), 0, HOUR, 0),
            ]
        );
        assert_eq!(
            stats_top(&conn, d10, Block::Apps, 10)
                .expect("query")
                .entries,
            [entry(
                TopKey::App(AppId(vlc)),
                Some("vlc.exe"),
                0,
                2 * HOUR,
                0
            )]
        );
    }

    // --- Browser block (task 4.6) ---

    fn site_seg(
        conn: &Connection,
        start: i64,
        end: i64,
        state: &str,
        app: i64,
        domain: Option<&str>,
    ) {
        let site = domain.map(|d| crate::db::repo::upsert_site(conn, d).expect("site").0);
        conn.execute(
            "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, site_id) \
             VALUES (?1, ?2, 'main', ?3, ?4, ?5)",
            params![start, end, state, app, site],
        )
        .expect("insert");
    }

    fn site(name: &str, active: i64, afk: i64) -> TopEntry {
        TopEntry {
            key: TopKey::Site(name.into()),
            name: Some(name.into()),
            exe_name: None,
            active_ms: active,
            passive_ms: 0,
            afk_ms: afk,
        }
    }

    #[test]
    fn browser_block_groups_sites_by_registrable_domain() {
        let conn = open_in_memory().expect("db");
        let chrome = app(&conn, "chrome.exe");
        let code = app(&conn, "code.exe");
        site_seg(&conn, 0, 10 * MIN, "active", chrome, Some("youtube.com"));
        site_seg(
            &conn,
            10 * MIN,
            15 * MIN,
            "active",
            chrome,
            Some("m.youtube.com"),
        );
        site_seg(
            &conn,
            15 * MIN,
            17 * MIN,
            "afk",
            chrome,
            Some("music.youtube.com"),
        );
        site_seg(
            &conn,
            17 * MIN,
            25 * MIN,
            "active",
            chrome,
            Some("github.com"),
        );
        site_seg(
            &conn,
            25 * MIN,
            28 * MIN,
            "active",
            chrome,
            Some("news.bbc.co.uk"),
        );
        site_seg(
            &conn,
            28 * MIN,
            29 * MIN,
            "active",
            chrome,
            Some("(browser)"),
        );
        site_seg(&conn, 29 * MIN, 33 * MIN, "active", chrome, None); // no extension data
        site_seg(&conn, 33 * MIN, 40 * MIN, "active", code, None); // not a browser
        site_seg(
            &conn,
            40 * MIN,
            45 * MIN,
            "away",
            chrome,
            Some("github.com"),
        ); // away
        Seg::new(45 * MIN, 47 * MIN, "active")
            .app(chrome)
            .private()
            .insert(&conn);

        let top = stats_top(&conn, ALL, Block::Browser, 3).expect("query");
        assert_eq!(top.total, 6);
        assert_eq!(
            top.entries,
            [
                site("youtube.com", 15 * MIN, 2 * MIN),
                site("github.com", 8 * MIN, 0),
                TopEntry {
                    key: TopKey::NoSite,
                    name: None,
                    exe_name: None,
                    active_ms: 4 * MIN,
                    passive_ms: 0,
                    afk_ms: 0,
                },
            ]
        );
        let all = stats_top(&conn, ALL, Block::Browser, 100)
            .expect("query")
            .entries;
        let keys: Vec<_> = all.into_iter().map(|e| e.key).collect();
        assert_eq!(
            keys,
            [
                TopKey::Site("youtube.com".into()),
                TopKey::Site("github.com".into()),
                TopKey::NoSite,
                TopKey::Site("bbc.co.uk".into()),
                TopKey::Private,
                TopKey::Site("(browser)".into()),
            ]
        );
    }

    #[test]
    fn games_block_lists_games_only() {
        let conn = open_in_memory().expect("db");
        let game = app(&conn, "aion2.exe");
        let code = app(&conn, "code.exe");
        Seg::new(0, 20 * MIN, "active").app(game).insert(&conn);
        Seg::new(20 * MIN, 25 * MIN, "afk").app(game).insert(&conn);
        Seg::new(25 * MIN, 30 * MIN, "active")
            .app(code)
            .insert(&conn);
        let top = stats_top(&conn, ALL, Block::Games, 10).expect("query");
        assert_eq!(top.total, 1);
        assert_eq!(top.entries[0].key, TopKey::App(AppId(game)));
        assert_eq!(
            (top.entries[0].active_ms, top.entries[0].afk_ms),
            (20 * MIN, 5 * MIN)
        );
    }
}
