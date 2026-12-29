//! Statistics over a generated year (task R.10.3, AUDIT T4): the results
//! against sums over the same segments in plain Rust, and the work SQLite
//! does for recent days, which must not grow with the history.
//!
//! Work is counted in steps of SQLite's virtual machine, a fixed number per
//! row it visits. It is the same on every PC, unlike the time.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::Connection;
use tracker_base::model::{
    AliasId, AppId, AppKind, AwayReason, Layer, SampleKey, Segment, SiteId, State, TitleId, UrlId,
};
use tracker_base::test_support::rng::Rng;
use tracker_store as db;
use tracker_store::Result;

use super::super::*;
use crate::union::Union;

const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;
const YEAR: i64 = 365;
/// The start of the first day.
const T0: i64 = 1_730_000_000_000;

/// Active, passive and AFK time.
type Used = [i64; 3];

struct App {
    id: AppId,
    kind: AppKind,
}

struct Page {
    site: SiteId,
    domain: String,
    url: UrlId,
    address: String,
    title: TitleId,
}

/// The names segments can have, the same ids in every database.
struct Names {
    apps: Vec<App>,
    pages: Vec<Page>,
    titles: Vec<(TitleId, String)>,
    aliases: Vec<AliasId>,
}

impl Names {
    fn store(conn: &Connection) -> Self {
        let kinds = [
            ("chrome.exe", AppKind::Browser),
            ("msedge.exe", AppKind::Browser),
            ("one.exe", AppKind::Game),
            ("two.exe", AppKind::Game),
            ("code.exe", AppKind::App),
            ("slack.exe", AppKind::App),
            ("word.exe", AppKind::App),
            ("taskmgr.exe", AppKind::System),
        ];
        let apps = kinds.map(|(exe, kind)| {
            let id = db::upsert_app(conn, exe, None, T0).expect("app");
            db::set_app_kind(conn, id, Some(kind)).expect("kind");
            App { id, kind }
        });
        let pages = (0..40).map(|n| {
            let domain = format!("site{}.com", n % 12);
            let address = format!("https://{domain}/page{n}");
            let site = db::upsert_site(conn, &domain).expect("site");
            Page {
                site,
                url: db::upsert_url(conn, site, &address).expect("url"),
                title: db::upsert_title(conn, &format!("Page {n}")).expect("title"),
                domain,
                address,
            }
        });
        let titles = (0..60).map(|n| {
            let text = format!("Window {n}");
            (db::upsert_title(conn, &text).expect("title"), text)
        });
        for name in ["Reading", "Project"] {
            conn.execute("INSERT INTO aliases (name) VALUES (?1)", [name])
                .expect("alias");
        }
        Self {
            apps: apps.into(),
            pages: pages.collect(),
            titles: titles.collect(),
            aliases: vec![AliasId(1), AliasId(2)],
        }
    }

    fn kind(&self, app: AppId) -> AppKind {
        let found = self.apps.iter().find(|a| a.id == app);
        found.expect("a known app").kind
    }
}

// ---- The year -------------------------------------------------------------

/// Who is in front: an app with a title or page, an alias, private time or
/// the desktop.
fn front(rng: &mut Rng, names: &Names, state: State) -> SampleKey {
    let mut key = SampleKey {
        layer: Layer::Main,
        state,
        app_id: None,
        title_id: None,
        url_id: None,
        site_id: None,
        alias_id: None,
        kept_id: None,
        addr_hash: None,
        private: false,
        away_reason: None,
    };
    if rng.chance(5) {
        return key; // desktop
    }
    let app = rng.pick(&names.apps);
    key.app_id = Some(app.id);
    match rng.range(0, 99) {
        0..=4 => key.private = true,
        5..=9 => key.alias_id = Some(*rng.pick(&names.aliases)),
        10..=19 => {} // no title, no site data
        _ if app.kind == AppKind::Browser => {
            let page = rng.pick(&names.pages);
            key.site_id = Some(page.site);
            key.url_id = Some(page.url);
            key.title_id = Some(page.title);
        }
        _ => key.title_id = Some(rng.pick(&names.titles).0),
    }
    key
}

fn push(segs: &mut Vec<Segment>, start_ms: i64, ms: u64, key: SampleKey) -> i64 {
    let end_ms = start_ms + i64::try_from(ms).expect("ms");
    segs.push(Segment::new(start_ms, end_ms, key).expect("segment"));
    end_ms
}

/// One day: about 14 h at the PC in some 250 segments, then away over night,
/// past the start of the next day.
fn day(rng: &mut Rng, names: &Names, start_ms: i64) -> Vec<Segment> {
    let mut segs = Vec::new();
    let mut t = start_ms + 4 * HOUR;
    while t < start_ms + 18 * HOUR {
        if rng.chance(3) {
            t += 5000; // the app was not running
        }
        let state = *rng.pick(&[
            State::Active,
            State::Active,
            State::Active,
            State::Passive,
            State::Afk,
        ]);
        let key = front(rng, names, state);
        let from = t;
        t = push(&mut segs, from, rng.range(1000, 400_000), key);
        if rng.chance(20) {
            let mut key = front(rng, names, State::Passive);
            key.layer = *rng.pick(&[Layer::BgWatch, Layer::BgAudio]);
            push(&mut segs, from, rng.range(1000, 300_000), key);
        }
    }
    let night = u64::try_from(start_ms + DAY + 3 * HOUR - t).expect("ms");
    push(&mut segs, t, night, SampleKey::away(AwayReason::Lock));
    segs
}

struct History {
    conn: Connection,
    names: Names,
    segs: Vec<Segment>,
}

impl History {
    /// The last `days` days of the year; every length ends with the same.
    fn new(days: i64) -> Self {
        let mut conn = db::open_in_memory().expect("db");
        let names = Names::store(&conn);
        let segs: Vec<Segment> = (YEAR - days..YEAR)
            .flat_map(|d| day(&mut Rng::new(d.unsigned_abs()), &names, T0 + d * DAY))
            .collect();
        db::write_segments(&mut conn, &segs).expect("write");
        Self { conn, names, segs }
    }

    /// The segments of a layer in a range, each with its time inside it.
    fn inside(&self, layer: Layer, range: TimeRange) -> impl Iterator<Item = (&SampleKey, i64)> {
        self.segs
            .iter()
            .filter(move |s| s.key.layer == layer)
            .map(move |s| {
                let ms = s.end_ms.min(range.to_ms) - s.start_ms.max(range.from_ms);
                (&s.key, ms)
            })
            .filter(|(_, ms)| *ms > 0)
    }

    /// The time of a background layer in a range: its segments may overlap.
    fn covered(&self, layer: Layer, range: TimeRange) -> i64 {
        let mut union = Union::default();
        for s in self.segs.iter().filter(|s| s.key.layer == layer) {
            let to = s.end_ms.min(range.to_ms);
            union.add(s.start_ms.max(range.from_ms), to);
        }
        union.ms()
    }

    /// Used time per group: not away, not the desktop.
    fn used<K: std::hash::Hash + Eq>(
        &self,
        range: TimeRange,
        group: impl Fn(&SampleKey) -> Option<K>,
    ) -> HashMap<K, Used> {
        let mut sums: HashMap<K, Used> = HashMap::new();
        for (key, ms) in self.inside(Layer::Main, range) {
            let state = match key.state {
                State::Active => 0,
                State::Passive => 1,
                State::Afk => 2,
                State::Away => continue,
            };
            let desktop = key.app_id.is_none() && key.alias_id.is_none() && !key.private;
            if let Some(k) = group(key).filter(|_| !desktop) {
                sums.entry(k).or_default()[state] += ms;
            }
        }
        sums
    }

    fn block_of(&self, key: &SampleKey) -> Block {
        match key.app_id.map(|app| self.names.kind(app)) {
            Some(AppKind::Browser) => Block::Browser,
            Some(AppKind::Game) => Block::Games,
            _ => Block::Apps,
        }
    }

    /// The row of a top list a segment belongs to.
    fn row_of(&self, key: &SampleKey) -> Option<TopKey> {
        if key.private {
            return Some(TopKey::Private);
        }
        if let Some(alias) = key.alias_id {
            return Some(TopKey::Alias(alias));
        }
        if self.block_of(key) != Block::Browser {
            return key.app_id.map(TopKey::App);
        }
        let page = self.names.pages.iter().find(|p| Some(p.url) == key.url_id);
        Some(page.map_or(TopKey::NoSite, |p| TopKey::Site(p.domain.clone())))
    }

    /// What a row of the detail list is called.
    fn detail_of(&self, key: &SampleKey) -> Option<String> {
        if let Some(page) = self.names.pages.iter().find(|p| Some(p.url) == key.url_id) {
            return Some(page.address.clone());
        }
        let title = self.names.titles.iter().find(|t| Some(t.0) == key.title_id);
        title.map(|t| t.1.clone())
    }
}

/// The last `days` days; `ago`: that many days before the end.
fn days(days: i64, ago: i64) -> TimeRange {
    let to_ms = T0 + (YEAR - ago) * DAY;
    TimeRange {
        from_ms: to_ms - days * DAY,
        to_ms,
    }
}

// ---- Results --------------------------------------------------------------

fn check_totals(h: &History, range: TimeRange) {
    let summary = stats_summary(&h.conn, range).expect("summary");
    let all = h.used(range, |_| Some(()));
    let used = all.get(&()).copied().unwrap_or_default();
    assert_eq!(
        [summary.active_ms, summary.passive_ms, summary.afk_ms],
        used
    );
    let main = || h.inside(Layer::Main, range);
    let away: i64 = main()
        .filter(|(k, _)| k.state == State::Away)
        .map(|(_, ms)| ms)
        .sum();
    let everything: i64 = main().map(|(_, ms)| ms).sum();
    assert_eq!(summary.away_ms, away);
    let rest = everything - away - used.iter().sum::<i64>();
    assert_eq!(summary.desktop_ms, rest);

    let blocks = stats_blocks(&h.conn, range).expect("blocks");
    let by_block = h.used(range, |k| Some(h.block_of(k)));
    for (block, b) in [
        (Block::Browser, blocks.browser),
        (Block::Games, blocks.games),
        (Block::Apps, blocks.apps),
    ] {
        let expected = by_block.get(&block).copied().unwrap_or_default();
        assert_eq!([b.active_ms, b.passive_ms, b.afk_ms], expected, "{block:?}");
    }

    let background = stats_background(&h.conn, range).expect("background");
    assert_eq!(background.watch_ms, h.covered(Layer::BgWatch, range));
    assert_eq!(background.audio_ms, h.covered(Layer::BgAudio, range));

    let mut strip: HashMap<StripState, i64> = HashMap::new();
    for bar in day_strip(&h.conn, range).expect("strip") {
        *strip.entry(bar.state).or_default() += bar.end_ms - bar.start_ms;
    }
    let of = |state| strip.get(&state).copied().unwrap_or_default();
    assert_eq!(
        [
            of(StripState::Active),
            of(StripState::Passive),
            of(StripState::Afk)
        ],
        used
    );
    assert_eq!(of(StripState::Away), away);
    assert_eq!(of(StripState::Desktop), summary.desktop_ms);
}

fn check_lists(h: &History, range: TimeRange, block: Block) {
    let in_block = |k: &SampleKey| h.block_of(k) == block;
    let expected = h.used(range, |k| h.row_of(k).filter(|_| in_block(k)));
    let top = stats_top(&h.conn, range, block, u32::MAX).expect("top");
    assert_eq!(top.total, expected.len());
    assert!(top.entries.is_sorted_by_key(|e| -e.used_ms()));
    let rows: HashMap<TopKey, Used> = top
        .entries
        .iter()
        .map(|e| (e.key.clone(), [e.active_ms, e.passive_ms, e.afk_ms]))
        .collect();
    assert_eq!(rows, expected, "{block:?}");

    for row in top.entries.iter().map(|e| &e.key) {
        if matches!(row, TopKey::Alias(_) | TopKey::Private) {
            continue; // nothing is stored below them
        }
        let mine = |k: &SampleKey| in_block(k) && h.row_of(k).as_ref() == Some(row);
        let expected = h.used(range, |k| mine(k).then(|| h.detail_of(k)));
        let list = stats_block_detail(&h.conn, range, block, row, u32::MAX).expect("detail");
        let details: HashMap<Option<String>, Used> = list
            .entries
            .into_iter()
            .map(|e| (e.url.or(e.title), [e.active_ms, e.passive_ms, e.afk_ms]))
            .collect();
        assert_eq!(details, expected, "{row:?}");
    }
}

#[test]
fn a_year_of_statistics_equals_plain_sums() {
    let h = History::new(YEAR);
    let rows = h.segs.len();
    assert!(rows > 80_000, "only {rows} rows");
    let ranges = [
        ("today", days(1, 0)),
        ("a day in the middle", days(1, 180)),
        ("the first day", days(1, YEAR - 1)),
        ("a week", days(7, 30)),
        ("a month", days(30, 0)),
        ("the year", days(YEAR, 0)),
        ("a future day", days(1, -5)),
    ];
    for (name, range) in ranges {
        println!("{name}"); // shown if it fails
        check_totals(&h, range);
        for block in [Block::Browser, Block::Games, Block::Apps] {
            check_lists(&h, range, block);
        }
    }
}

// ---- Work -----------------------------------------------------------------

/// How many steps SQLite needs for `query`.
fn steps(conn: &mut Connection, query: &Query) -> u64 {
    let count = Arc::new(AtomicU64::new(0));
    let counter = Arc::clone(&count);
    let on_step = move || {
        counter.fetch_add(1, Ordering::Relaxed);
        false
    };
    conn.progress_handler(1, Some(on_step)).expect("handler");
    query(conn);
    conn.progress_handler(0, None::<fn() -> bool>)
        .expect("no handler");
    count.load(Ordering::Relaxed)
}

type Query = Box<dyn Fn(&Connection)>;

/// A query whose answer doesn't matter here.
fn query<T>(ask: impl Fn(&Connection) -> Result<T> + 'static) -> Query {
    Box::new(move |conn| {
        ask(conn).expect("query");
    })
}

/// Everything that asks for a range, and the rewrite of pending time.
fn queries(range: TimeRange) -> Vec<(&'static str, Query)> {
    let top = |block| query(move |c| stats_top(c, range, block, 20));
    let detail = move |c: &Connection| {
        let key = TopKey::NoSite;
        stats_block_detail(c, range, Block::Browser, &key, 20)
    };
    let rewrite = move |c: &Connection| {
        let tx = c.unchecked_transaction()?;
        let from = range.to_ms - 8 * HOUR;
        db::cut_range(&tx, Layer::Main, from, from + 180_000)?;
        Ok(tx.rollback()?)
    };
    vec![
        ("summary", query(move |c| stats_summary(c, range))),
        ("blocks", query(move |c| stats_blocks(c, range))),
        ("sites", top(Block::Browser)),
        ("games", top(Block::Games)),
        ("apps", top(Block::Apps)),
        ("detail", query(detail)),
        ("strip", query(move |c| day_strip(c, range))),
        ("background", query(move |c| stats_background(c, range))),
        (
            "apps in Settings",
            query(move |c| db::list_apps(c, range.from_ms)),
        ),
        ("rewrite", query(rewrite)),
    ]
}

#[test]
fn recent_days_cost_the_same_after_a_year_as_after_a_week() {
    let (mut short, mut long) = (History::new(8), History::new(YEAR));
    for (name, range) in [("today", days(1, 0)), ("the last week", days(7, 0))] {
        for (query_name, query) in queries(range) {
            let few = steps(&mut short.conn, &query);
            let many = steps(&mut long.conn, &query);
            assert!(few > 0, "{name}, {query_name}: nothing was counted");
            assert!(
                many <= few + few / 10,
                "{name}, {query_name}: {few} steps after 8 days, {many} after a year"
            );
        }
    }
}

/// R.14.2: how long ago a day was doesn't matter either.
#[test]
fn old_days_cost_the_same_as_today() {
    let mut h = History::new(YEAR);
    let today = queries(days(1, 0));
    for (name, ago) in [("the middle", YEAR / 2), ("the first day", YEAR - 1)] {
        for ((query_name, new), (_, old)) in today.iter().zip(queries(days(1, ago))) {
            if ["apps in Settings", "rewrite"].contains(query_name) {
                continue; // only ever asked about the recent past
            }
            let (new, old) = (steps(&mut h.conn, new), steps(&mut h.conn, &old));
            // The days differ in what they hold, and a few rows after an old
            // one are read too. Half the history would be 100 times as much.
            assert!(
                old <= 2 * new,
                "{name}, {query_name}: {old} steps, {new} today"
            );
        }
    }
}
