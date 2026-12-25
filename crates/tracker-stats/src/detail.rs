//! `stats_block_detail` (SPEC §9.2 Detailed, task 4.9): what one top entry
//! of a block holds: a site's pages/videos, or an app's window titles.

use std::collections::HashMap;

use rusqlite::{Connection, params};
use tracker_store::Result;

use super::TimeRange;
use super::counted::{Block, Times, used};
use super::top::TopKey;

/// One page/video of a site, or one window title of an app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailEntry {
    /// The page or window title; `None` when none was stored.
    pub title: Option<String>,
    /// The normalized URL (site pages only).
    pub url: Option<String>,
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
}

impl DetailEntry {
    /// Used time (SPEC §8): active + passive + afk.
    pub fn used_ms(&self) -> i64 {
        self.active_ms + self.passive_ms + self.afk_ms
    }
}

/// An entry's children and how many there are in all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DetailList {
    pub entries: Vec<DetailEntry>,
    /// All children before the limit ("show more").
    pub total: usize,
}

/// The children of the top entry `key` of `block` in `range`, most used
/// first, at most `limit`:
/// - a site (`TopKey::Site`): its pages/videos, one per URL, named by the
///   title it had for the most time;
/// - an app, or browser time without extension data: window titles.
///
/// Alias and private entries have nothing stored below them (SPEC §6.3), so
/// they have no children. Away and desktop time are not counted.
pub fn stats_block_detail(
    conn: &Connection,
    range: TimeRange,
    block: Block,
    key: &TopKey,
    limit: u32,
) -> Result<DetailList> {
    let rows = match key {
        TopKey::Alias(_) | TopKey::Private => Vec::new(),
        TopKey::App(id) => rows(conn, range, block, ("app", Some(id.0)))?,
        TopKey::NoSite => rows(conn, range, block, ("no_site", None))?,
        TopKey::Site(site) => {
            let mut rows = rows(conn, range, block, ("site", None))?;
            rows.retain(|r| {
                let domain = r.domain.as_deref().unwrap_or_default();
                tracker_base::web::psl::registrable_domain(domain) == site
            });
            rows
        }
    };
    let mut entries = entries(rows);
    entries.sort_by(rank);
    let total = entries.len();
    entries.truncate(usize::try_from(limit).unwrap_or(usize::MAX));
    Ok(DetailList { entries, total })
}

/// The time of one page and title.
struct Row {
    /// Of a site's pages only.
    domain: Option<String>,
    url_id: Option<i64>,
    url: Option<String>,
    title_id: Option<i64>,
    title: Option<String>,
    times: Times,
}

/// The time of `who` (with the id, if one is given) in `block`.
fn rows(
    conn: &Connection,
    range: TimeRange,
    block: Block,
    (who, id): (&str, Option<i64>),
) -> Result<Vec<Row>> {
    let sql = format!(
        "WITH {}, g AS ( \
           SELECT who, who_id, url_id, title_id, {} FROM used \
           WHERE block = ?3 AND who = ?4 AND (?5 IS NULL OR who_id = ?5) \
           GROUP BY who_id, url_id, title_id) \
         SELECT g.*, u.url, t.text, si.domain FROM g \
         LEFT JOIN urls u ON u.id = g.url_id LEFT JOIN titles t ON t.id = g.title_id \
         LEFT JOIN sites si ON g.who = 'site' AND si.id = g.who_id",
        used(),
        Times::SUMS,
    );
    let mut stmt = conn.prepare_cached(&sql)?;
    let rows = stmt.query_map(
        params![range.from_ms, range.to_ms, block.as_str(), who, id],
        |r| {
            Ok(Row {
                url_id: r.get(2)?,
                title_id: r.get(3)?,
                times: Times::read(r, 4)?,
                url: r.get(7)?,
                title: r
                    .get::<_, Option<String>>(8)?
                    .map(|t| shown_title(block, &t)),
                domain: r.get(9)?,
            })
        },
    )?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// A title as the lists show it, so that titles that differ in nothing the
/// user cares about are one row: titles stored before task 4.10.3 may still
/// carry a counter ("(170) Song"), which browser titles never show; apps
/// mark unsaved changes in front of the name (task F.1.14).
pub(crate) fn shown_title(block: Block, title: &str) -> String {
    let shown = match block {
        Block::Browser => tracker_base::web::title::strip_counter(title),
        Block::Games | Block::Apps => title.trim_start_matches(['*', '\u{25cf}']).trim_start(),
    };
    shown.to_owned()
}

type TitleRank = (bool, i64, std::cmp::Reverse<Option<i64>>);

struct Group {
    entry: DetailEntry,
    /// How the title chosen so far ranks: (stored, used ms, lower id first).
    title_rank: Option<TitleRank>,
}

impl Group {
    fn new(url: Option<String>) -> Self {
        let entry = DetailEntry {
            title: None,
            url,
            active_ms: 0,
            passive_ms: 0,
            afk_ms: 0,
        };
        Self {
            entry,
            title_rank: None,
        }
    }

    /// The entry gets the title it had for the most time (ties: the lower
    /// title id); a stored title wins over none.
    fn add(&mut self, title: Option<String>, title_id: Option<i64>, times: &Times) {
        self.entry.active_ms += times.active_ms;
        self.entry.passive_ms += times.passive_ms;
        self.entry.afk_ms += times.afk_ms;
        let rank = (
            title.is_some(),
            times.used_ms(),
            std::cmp::Reverse(title_id),
        );
        if self.title_rank.is_none_or(|best| rank > best) {
            self.title_rank = Some(rank);
            self.entry.title = title;
        }
    }
}

/// One entry per URL for site pages (one without a URL falls back to its
/// title), else per title. Titles group by their shown text, so old ones that
/// differ only in a stripped counter are one entry.
fn entries(rows: Vec<Row>) -> Vec<DetailEntry> {
    let mut groups: HashMap<(Option<i64>, Option<String>), Group> = HashMap::new();
    for row in rows {
        let of_site = row.domain.is_some();
        let key = match row.url_id.filter(|_| of_site) {
            Some(url) => (Some(url), None),
            None => (None, row.title.clone()),
        };
        let url = row.url.filter(|_| of_site);
        let group = groups.entry(key).or_insert_with(|| Group::new(url));
        group.add(row.title, row.title_id, &row.times);
    }
    let entries = groups.into_values().map(|g| g.entry);
    entries.filter(|e| e.used_ms() > 0).collect()
}

/// Most used first, then most active, then by title (none last) and URL.
fn rank(a: &DetailEntry, b: &DetailEntry) -> std::cmp::Ordering {
    b.used_ms()
        .cmp(&a.used_ms())
        .then(b.active_ms.cmp(&a.active_ms))
        .then(a.title.is_none().cmp(&b.title.is_none()))
        .then(a.title.cmp(&b.title))
        .then(a.url.cmp(&b.url))
}

#[cfg(test)]
mod tests {
    use tracker_base::model::{AliasId, AppId};
    use tracker_store::repo::{upsert_site, upsert_title, upsert_url};
    use tracker_store::{open_in_memory, upsert_app};

    use super::*;

    const MIN: i64 = 60_000;
    const ALL: TimeRange = TimeRange {
        from_ms: 0,
        to_ms: 24 * 60 * MIN,
    };

    struct S<'a> {
        start: i64,
        end: i64,
        state: &'a str,
        app: i64,
        title: Option<&'a str>,
        url: Option<(&'a str, &'a str)>,
        alias: Option<i64>,
        private: bool,
    }

    fn seg(conn: &Connection, s: S<'_>) {
        let title = s.title.map(|t| upsert_title(conn, t).expect("title").0);
        let (site, url) = match s.url {
            Some((domain, url)) => {
                let site = upsert_site(conn, domain).expect("site");
                (
                    Some(site.0),
                    Some(upsert_url(conn, site, url).expect("url").0),
                )
            }
            None => (None, None),
        };
        conn.execute(
            "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, title_id, url_id, \
             site_id, alias_id, private) VALUES (?1, ?2, 'main', ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                s.start, s.end, s.state, s.app, title, url, site, s.alias, s.private
            ],
        )
        .expect("insert");
    }

    fn s<'a>(start: i64, end: i64, app: i64) -> S<'a> {
        S {
            start: start * MIN,
            end: end * MIN,
            state: "active",
            app,
            title: None,
            url: None,
            alias: None,
            private: false,
        }
    }

    fn browser(conn: &Connection) -> i64 {
        let id = upsert_app(conn, "chrome.exe", None, 0).expect("app").0;
        conn.execute("UPDATE apps SET kind = 'browser' WHERE id = ?1", [id])
            .expect("kind");
        id
    }

    fn summary(list: &DetailList) -> Vec<(Option<&str>, Option<&str>, i64)> {
        list.entries
            .iter()
            .map(|e| (e.title.as_deref(), e.url.as_deref(), e.used_ms() / MIN))
            .collect()
    }

    #[test]
    fn site_pages_group_by_url_across_subdomains_with_their_main_title() {
        let conn = open_in_memory().expect("db");
        let chrome = browser(&conn);
        let v1 = ("youtube.com", "youtube.com/watch?v=1");
        let v2 = ("m.youtube.com", "m.youtube.com/watch?v=2");
        // v1: 10 min as "Video 1", 2 min as "(1) Video 1" (title changed).
        seg(
            &conn,
            S {
                title: Some("Video 1"),
                url: Some(v1),
                ..s(0, 10, chrome)
            },
        );
        seg(
            &conn,
            S {
                title: Some("(1) Video 1"),
                url: Some(v1),
                state: "afk",
                ..s(10, 12, chrome)
            },
        );
        seg(
            &conn,
            S {
                title: Some("Video 2"),
                url: Some(v2),
                ..s(12, 15, chrome)
            },
        );
        // Not this site, away, private and alias time are left out.
        seg(
            &conn,
            S {
                title: Some("Repo"),
                url: Some(("github.com", "github.com/x")),
                ..s(15, 20, chrome)
            },
        );
        seg(
            &conn,
            S {
                title: Some("Video 2"),
                url: Some(v2),
                state: "away",
                ..s(20, 30, chrome)
            },
        );
        seg(
            &conn,
            S {
                private: true,
                ..s(30, 40, chrome)
            },
        );

        let list = stats_block_detail(
            &conn,
            ALL,
            Block::Browser,
            &TopKey::Site("youtube.com".into()),
            20,
        )
        .expect("query");
        assert_eq!(list.total, 2);
        assert_eq!(
            summary(&list),
            [
                (Some("Video 1"), Some("youtube.com/watch?v=1"), 12),
                (Some("Video 2"), Some("m.youtube.com/watch?v=2"), 3),
            ]
        );
        assert_eq!(
            (list.entries[0].active_ms, list.entries[0].afk_ms),
            (10 * MIN, 2 * MIN)
        );
    }

    #[test]
    fn no_site_data_and_apps_list_window_titles() {
        let conn = open_in_memory().expect("db");
        let chrome = browser(&conn);
        let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
        seg(
            &conn,
            S {
                title: Some("New Tab"),
                ..s(0, 4, chrome)
            },
        );
        seg(
            &conn,
            S {
                title: Some("main.rs - Code"),
                ..s(4, 10, code)
            },
        );
        seg(
            &conn,
            S {
                title: Some("lib.rs - Code"),
                ..s(10, 12, code)
            },
        );
        seg(
            &conn,
            S {
                title: Some("main.rs - Code"),
                state: "passive",
                ..s(12, 13, code)
            },
        );
        seg(&conn, S { ..s(13, 14, code) }); // no title stored

        let no_site =
            stats_block_detail(&conn, ALL, Block::Browser, &TopKey::NoSite, 20).expect("query");
        assert_eq!(summary(&no_site), [(Some("New Tab"), None, 4)]);

        let apps = stats_block_detail(&conn, ALL, Block::Apps, &TopKey::App(AppId(code)), 2)
            .expect("query");
        assert_eq!(apps.total, 3);
        assert_eq!(
            summary(&apps),
            [
                (Some("main.rs - Code"), None, 7),
                (Some("lib.rs - Code"), None, 2)
            ]
        );
    }

    /// Task 4.10.3: titles stored with a notification counter show without
    /// it, and one page's titles that differ only by it are one row.
    #[test]
    fn browser_titles_show_without_notification_counters() {
        let conn = open_in_memory().expect("db");
        let chrome = browser(&conn);
        let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
        let v = ("youtube.com", "youtube.com/watch?v=1");
        seg(
            &conn,
            S {
                title: Some("(170) Song - YouTube"),
                url: Some(v),
                ..s(0, 5, chrome)
            },
        );
        seg(
            &conn,
            S {
                title: Some("(171) Song - YouTube"),
                url: Some(v),
                ..s(5, 8, chrome)
            },
        );
        seg(
            &conn,
            S {
                title: Some("(2) Home"),
                ..s(8, 10, chrome)
            },
        );
        seg(
            &conn,
            S {
                title: Some("(3) Home"),
                ..s(10, 11, chrome)
            },
        );
        seg(
            &conn,
            S {
                title: Some("(1) notes.txt"),
                ..s(11, 12, code)
            },
        );

        let site = stats_block_detail(
            &conn,
            ALL,
            Block::Browser,
            &TopKey::Site("youtube.com".into()),
            20,
        )
        .expect("query");
        assert_eq!(summary(&site), [(Some("Song - YouTube"), Some(v.1), 8)]);
        let no_site =
            stats_block_detail(&conn, ALL, Block::Browser, &TopKey::NoSite, 20).expect("query");
        assert_eq!(summary(&no_site), [(Some("Home"), None, 3)]);
        // Other apps' titles are shown as they are.
        let app = stats_block_detail(&conn, ALL, Block::Apps, &TopKey::App(AppId(code)), 20)
            .expect("query");
        assert_eq!(summary(&app), [(Some("(1) notes.txt"), None, 1)]);
    }

    #[test]
    fn alias_and_private_entries_have_no_children() {
        let conn = open_in_memory().expect("db");
        let chrome = browser(&conn);
        conn.execute("INSERT INTO aliases (name) VALUES ('Reading')", [])
            .expect("alias");
        let alias = conn.last_insert_rowid();
        seg(
            &conn,
            S {
                alias: Some(alias),
                ..s(0, 5, chrome)
            },
        );
        seg(
            &conn,
            S {
                private: true,
                ..s(5, 9, chrome)
            },
        );
        for key in [TopKey::Alias(AliasId(alias)), TopKey::Private] {
            let list = stats_block_detail(&conn, ALL, Block::Browser, &key, 20).expect("query");
            assert_eq!(
                list,
                DetailList {
                    entries: vec![],
                    total: 0
                }
            );
        }
        // An alias segment keeps its app but is never listed under it.
        let app = stats_block_detail(&conn, ALL, Block::Browser, &TopKey::App(AppId(chrome)), 20)
            .expect("query");
        assert_eq!(app.total, 0);
    }

    #[test]
    fn clips_to_the_range() {
        let conn = open_in_memory().expect("db");
        let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
        seg(
            &conn,
            S {
                title: Some("a"),
                ..s(0, 30, code)
            },
        );
        let range = TimeRange {
            from_ms: 20 * MIN,
            to_ms: 60 * MIN,
        };
        let list = stats_block_detail(&conn, range, Block::Apps, &TopKey::App(AppId(code)), 20)
            .expect("query");
        assert_eq!(summary(&list), [(Some("a"), None, 10)]);
    }

    #[test]
    fn a_mark_of_unsaved_changes_makes_no_row_of_its_own() {
        let shown = |t| shown_title(Block::Apps, t);
        assert_eq!(shown("*notes - Notepad"), "notes - Notepad");
        assert_eq!(shown("\u{25cf} main.rs - Code"), "main.rs - Code");
        assert_eq!(shown("a * b"), "a * b");
        assert_eq!(shown_title(Block::Browser, "* a page"), "* a page");
    }
}
