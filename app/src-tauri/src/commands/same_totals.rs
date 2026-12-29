//! The dashboard adds live to stored time in TypeScript, the tray, popup and
//! overlay in Rust (`tracker_stats::TodayParts`). This writes what both start
//! from and what Rust makes of it to `app/src/dashboard/live.totals.json`;
//! `live.totals.test.ts` makes its own from the same file (AUDIT C1).

use jiff::tz::Offset;
use jiff::tz::TimeZone;
use rusqlite::params;
use serde_json::{Value, json};
use tracker_base::live::{CurrentFocus, LivePiece, LiveSnapshot};
use tracker_base::model::{AliasId, AppId, AwayReason, Layer, SampleKey, SiteId, State};
use tracker_stats::{LiveSplit, TodayParts};

use rusqlite::Connection;
use tracker_stats::{self as stats, Block};

use super::RangeArg;
use super::stats::{TopQuery, blocks_in, current_day_in, summary_in, top_in};

const FILE: &str = "../src/dashboard/live.totals.json";
const SEC: i64 = 1000;
const MIN: i64 = 60 * SEC;
/// 2026-12-09, 04:00 at UTC+2.
const DAY: i64 = 1_796_781_600_000;

fn tz() -> TimeZone {
    TimeZone::fixed(Offset::constant(2))
}

fn key(state: State, app: Option<i64>) -> SampleKey {
    SampleKey {
        layer: Layer::Main,
        state,
        app_id: app.map(AppId),
        title_id: None,
        url_id: None,
        site_id: None,
        alias_id: None,
        addr_hash: None,
        kept_id: None,
        private: false,
        away_reason: (state == State::Away).then_some(AwayReason::Lock),
    }
}

/// What can be in front.
struct Keys {
    code: SampleKey,
    tab: SampleKey,
    game: SampleKey,
    alias: SampleKey,
    private: SampleKey,
    desktop: SampleKey,
    away: SampleKey,
}

fn keys(conn: &Connection) -> Keys {
    let app = |exe| {
        let id = tracker_store::upsert_app(conn, exe, None, 0).expect("app");
        key(State::Active, Some(id.0))
    };
    let (code, game) = (app("code.exe"), app("game.exe"));
    conn.execute(
        "UPDATE apps SET kind = 'game' WHERE exe_name = 'game.exe'",
        [],
    )
    .expect("kind");
    conn.execute("INSERT INTO aliases (name) VALUES ('Reading')", [])
        .expect("alias");
    let alias = AliasId(conn.last_insert_rowid());
    let site = tracker_store::repo::upsert_site(conn, "youtube.com").expect("site");
    let mut tab = app("chrome.exe");
    tab.site_id = Some(SiteId(site.0));
    Keys {
        code,
        tab,
        game,
        alias: SampleKey {
            alias_id: Some(alias),
            ..code
        },
        private: SampleKey {
            private: true,
            ..code
        },
        desktop: key(State::Active, None),
        away: key(State::Away, None),
    }
}

fn store(conn: &Connection, from: i64, to: i64, k: SampleKey) {
    conn.execute(
        "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, site_id, alias_id, \
         private, away_reason) VALUES (?1, ?2, 'main', ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            from,
            to,
            k.state.as_str(),
            k.app_id.map(|i| i.0),
            k.site_id.map(|i| i.0),
            k.alias_id.map(|i| i.0),
            k.private,
            (k.state == State::Away).then_some("lock"),
        ],
    )
    .expect("segment");
}

/// Live time from `settled` on: one piece per `(ms, key, pending)`.
fn snapshot(settled: i64, live: &[(i64, SampleKey, bool)]) -> LiveSnapshot {
    let mut at = settled;
    let mut pieces = Vec::new();
    for (ms, key, pending) in live {
        pieces.push(LivePiece {
            start_ms: at,
            end_ms: at + ms,
            key: *key,
            pending: *pending,
        });
        at += ms;
    }
    let front = pieces.last().map(|p| CurrentFocus {
        key: p.key,
        since_ms: p.start_ms,
    });
    LiveSnapshot {
        trouble: None,
        settled_ms: settled,
        now_ms: at,
        pieces,
        current: front,
        pending_since_ms: None,
        session: None,
        bg_watch: vec![(settled, at)],
        bg_audio: Vec::new(),
        playing: Vec::new(),
    }
}

/// What the dashboard gets for the day of `now`, and Rust's totals.
fn case(conn: &Connection, name: &str, now: i64, snap: Option<&LiveSnapshot>) -> Value {
    let tz = tz();
    let range = RangeArg::Day {
        day: current_day_in(conn, &tz, now).expect("day"),
    };
    let until = snap.map(|s| s.settled_ms);
    let live =
        snap.map(|s| crate::live::live_dto_in(conn, &tz, s, LiveSplit::Sites).expect("live"));
    let parts = TodayParts::at(conn, &tz, now, snap).expect("today");
    let summary = stats::stats_summary(conn, parts.stored).expect("summary");
    let blocks = stats::stats_blocks(conn, parts.stored).expect("blocks");
    let (today, blocks) = (parts.totals(&summary), parts.blocks(&blocks));
    let popup = stats::today_status(conn, &tz, now, snap, None).expect("popup");
    json!({
        "name": name,
        "stats": {
            "summary": summary_in(conn, &tz, &range, until).expect("summary"),
            "blocks": blocks_in(conn, &tz, &range, until).expect("blocks"),
            "strips": [],
            "sites": top_in(
                conn,
                &tz,
                &TopQuery {
                    range,
                    until_ms: until,
                    block: Block::Browser,
                    limit: 5,
                },
            ).expect("sites"),
        },
        "live": live,
        "expected": {
            "active_ms": today.active_ms,
            "passive_ms": today.passive_ms,
            "afk_ms": today.afk_ms,
            "pending_ms": today.pending_ms,
            "used_ms": today.used_ms(),
            "browser_ms": blocks.browser_ms,
            "games_ms": blocks.games_ms,
            "apps_ms": blocks.apps_ms,
        },
        "site_in_front": popup.site,
    })
}

fn afk(key: SampleKey) -> SampleKey {
    SampleKey {
        state: State::Afk,
        ..key
    }
}

fn passive(key: SampleKey) -> SampleKey {
    SampleKey {
        state: State::Passive,
        ..key
    }
}

/// Stores a day with time of every kind; returns where it ends.
fn store_day(conn: &Connection, k: &Keys) -> i64 {
    let mut at = DAY - 10 * MIN;
    // Yesterday's last ten minutes reach one minute into the day.
    for (min, key) in [
        (11, k.code),
        (20, k.tab),
        (7, passive(k.tab)),
        (30, k.game),
        (4, afk(k.game)),
        (3, k.alias),
        (2, k.private),
        (5, k.desktop),
        (15, k.away),
        (1, k.code),
    ] {
        store(conn, at, at + min * MIN, key);
        at += min * MIN;
    }
    at
}

fn cases() -> Value {
    let conn = tracker_store::open_in_memory().expect("db");
    let k = keys(&conn);
    let at = store_day(&conn, &k);
    let every_kind = [
        (3 * SEC, k.code, false),
        (2 * SEC, afk(k.game), false),
        (4 * SEC, k.alias, false),
        (SEC, k.private, false),
        (6 * SEC, k.desktop, false),
        (8 * SEC, k.away, false),
        (5 * SEC, k.tab, false),
        (7 * SEC, passive(k.tab), false),
        (9 * SEC, k.tab, true),
    ];
    let before = snapshot(at, &every_kind);
    let earlier = snapshot(at - 2 * MIN, &[(30 * SEC, k.code, false)]);
    let new_day = snapshot(
        DAY - 4 * SEC,
        &[(10 * SEC, k.tab, false), (SEC, k.tab, true)],
    );
    json!([
        case(
            &conn,
            "live time of every kind",
            before.now_ms,
            Some(&before)
        ),
        case(
            &conn,
            "rows after the settled point",
            earlier.now_ms,
            Some(&earlier)
        ),
        case(
            &conn,
            "live time across the day start",
            new_day.now_ms,
            Some(&new_day)
        ),
        case(&conn, "no tracker", at, None),
    ])
}

#[test]
fn the_dashboard_gets_the_same_totals() {
    let json = serde_json::to_string_pretty(&cases()).expect("json");
    crate::ts_types::compare_or_write(FILE, &(json + "\n"));
}
