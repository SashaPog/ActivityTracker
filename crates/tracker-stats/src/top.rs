//! `stats_top` (SPEC §8): the top entries of a dashboard block in a range.

use std::collections::HashMap;

use rusqlite::{Connection, params};
use tracker_base::error::Error;
use tracker_base::model::{AliasId, AppId};
use tracker_store::Result;

use super::TimeRange;
use super::counted::{Block, Times, used};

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

impl TopKey {
    /// The row's id, which the live rows use too: `app:3`, `alias:2`,
    /// `site:youtube.com`, `no_site` or `private`. Made only here.
    pub fn id(&self) -> String {
        match self {
            TopKey::App(id) => format!("app:{}", id.0),
            TopKey::Alias(id) => format!("alias:{}", id.0),
            TopKey::Private => "private".to_owned(),
            TopKey::Site(domain) => format!("site:{domain}"),
            TopKey::NoSite => "no_site".to_owned(),
        }
    }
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

/// Used time of one site (registrable domain) in `range`, as the Browser
/// block counts it (no alias or private time).
pub fn site_used_ms(conn: &Connection, range: TimeRange, domain: &str) -> Result<i64> {
    Ok(entries(conn, range, Block::Browser)?
        .iter()
        .filter(|e| matches!(&e.key, TopKey::Site(d) if d == domain))
        .map(TopEntry::used_ms)
        .sum())
}

/// The top `limit` entries of `block` in `range`: most used time first, then
/// most active time, then by name. Away and desktop time are not counted.
pub fn stats_top(conn: &Connection, range: TimeRange, block: Block, limit: u32) -> Result<TopList> {
    let mut entries = entries(conn, range, block)?;
    let total = entries.len();
    entries.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    Ok(TopList { entries, total })
}

/// Ranking order (SPEC §8): used, then active, then name (unnamed last).
/// Entries alike in all of that still need a fixed order.
fn rank(a: &TopEntry, b: &TopEntry) -> std::cmp::Ordering {
    let key = |e: &TopEntry| match e.key {
        TopKey::Private => (0, 0),
        TopKey::Alias(id) => (1, id.0),
        TopKey::App(id) => (2, id.0),
        TopKey::Site(_) => (3, 0),
        TopKey::NoSite => (4, 0),
    };
    b.used_ms()
        .cmp(&a.used_ms())
        .then(b.active_ms.cmp(&a.active_ms))
        .then(a.name.is_none().cmp(&b.name.is_none()))
        .then(a.name.cmp(&b.name))
        .then(key(a).cmp(&key(b)))
}

/// The time of one `who` in a block, with the name it has in its table.
struct Group {
    who: String,
    id: Option<i64>,
    name: Option<String>,
    exe_name: Option<String>,
    times: Times,
}

fn groups(conn: &Connection, range: TimeRange, block: Block) -> Result<Vec<Group>> {
    let sql = format!(
        "WITH {}, g AS ( \
           SELECT who, who_id AS id, {} FROM used \
           WHERE block = ?3 GROUP BY who, who_id) \
         SELECT g.*, CASE g.who WHEN 'alias' THEN al.name WHEN 'site' THEN si.domain \
                                WHEN 'app' THEN coalesce(a.display_name, a.exe_name) END, \
                CASE g.who WHEN 'app' THEN a.exe_name END \
         FROM g LEFT JOIN aliases al ON al.id = g.id LEFT JOIN sites si ON si.id = g.id \
                LEFT JOIN apps a ON a.id = g.id",
        used(),
        Times::SUMS,
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let rows = stmt.query_map(params![range.from_ms, range.to_ms, block.as_str()], |r| {
        Ok(Group {
            who: r.get(0)?,
            id: r.get(1)?,
            times: Times::read(r, 2)?,
            name: r.get(5)?,
            exe_name: r.get(6)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// What the list calls a group: sites by their registrable domain, private
/// time and browser time without a site by nothing.
pub(crate) fn named(
    who: &str,
    id: Option<i64>,
    name: Option<String>,
) -> Result<(TopKey, Option<String>)> {
    Ok(match (who, id, name) {
        ("private", _, _) => (TopKey::Private, None),
        ("no_site", _, _) => (TopKey::NoSite, None),
        ("alias", Some(id), name) => (TopKey::Alias(AliasId(id)), name),
        ("app", Some(id), name) => (TopKey::App(AppId(id)), name),
        ("site", Some(_), Some(domain)) => {
            let site = tracker_base::web::psl::registrable_domain(&domain).to_owned();
            (TopKey::Site(site.clone()), Some(site))
        }
        (who, id, _) => {
            let text = format!("unexpected top group {who} (id present: {})", id.is_some());
            return Err(Error::Invariant(text).into());
        }
    })
}

/// All entries of `block`, ranked.
fn entries(conn: &Connection, range: TimeRange, block: Block) -> Result<Vec<TopEntry>> {
    let mut by_key: HashMap<TopKey, TopEntry> = HashMap::new();
    for g in groups(conn, range, block)? {
        let (key, name) = named(&g.who, g.id, g.name)?;
        let e = by_key.entry(key.clone()).or_insert(TopEntry {
            key,
            name,
            exe_name: g.exe_name,
            active_ms: 0,
            passive_ms: 0,
            afk_ms: 0,
        });
        e.active_ms += g.times.active_ms;
        e.passive_ms += g.times.passive_ms;
        e.afk_ms += g.times.afk_ms;
    }
    let mut entries: Vec<TopEntry> = by_key.into_values().filter(|e| e.used_ms() > 0).collect();
    entries.sort_by(rank);
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use jiff::tz::Offset;
    use jiff::tz::TimeZone;
    use tracker_store::{open_in_memory, upsert_app};

    use super::*;
    use crate::day_range;
    use crate::fixture::Seg;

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
        let tz = TimeZone::fixed(Offset::constant(2));
        let day = |d| date(2026, 12, d);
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
        Seg::new(0, 10 * MIN, "active")
            .app(chrome)
            .site(&conn, "youtube.com")
            .insert(&conn);
        Seg::new(10 * MIN, 15 * MIN, "active")
            .app(chrome)
            .site(&conn, "m.youtube.com")
            .insert(&conn);
        Seg::new(15 * MIN, 17 * MIN, "afk")
            .app(chrome)
            .site(&conn, "music.youtube.com")
            .insert(&conn);
        Seg::new(17 * MIN, 25 * MIN, "active")
            .app(chrome)
            .site(&conn, "github.com")
            .insert(&conn);
        Seg::new(25 * MIN, 28 * MIN, "active")
            .app(chrome)
            .site(&conn, "news.bbc.co.uk")
            .insert(&conn);
        Seg::new(28 * MIN, 29 * MIN, "active")
            .app(chrome)
            .site(&conn, "(browser)")
            .insert(&conn);
        Seg::new(29 * MIN, 33 * MIN, "active")
            .app(chrome)
            .insert(&conn); // no extension data
        Seg::new(33 * MIN, 40 * MIN, "active")
            .app(code)
            .insert(&conn); // not a browser
        Seg::new(40 * MIN, 45 * MIN, "away")
            .app(chrome)
            .site(&conn, "github.com")
            .insert(&conn); // away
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
