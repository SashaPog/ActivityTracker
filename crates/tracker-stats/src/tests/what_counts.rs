//! D5: what counts is defined in one place, so a row that doesn't count is
//! missing in every statistic.

use jiff::tz::TimeZone;
use rusqlite::{Connection, params};
use tracker_base::model::{AppId, AppKind};
use tracker_store::{open_in_memory, set_app_kind, upsert_app, upsert_site};

use super::super::*;
use crate::fixture::Seg;

const HOUR: i64 = 3_600_000;
/// 04:00 UTC, the start of a day.
const DAY_START: i64 = 20_430 * 24 * HOUR + 4 * HOUR;
const DAY: TimeRange = TimeRange {
    from_ms: DAY_START,
    to_ms: DAY_START + 24 * HOUR,
};

fn at(hour: i64) -> i64 {
    DAY_START + hour * HOUR
}

/// A browser on a site, a game and an app, an hour each.
fn recorded() -> Connection {
    let conn = open_in_memory().expect("db");
    let kinds = [AppKind::Browser, AppKind::Game, AppKind::App];
    for (hour, kind) in (1..).zip(kinds) {
        let app = upsert_app(&conn, kind.as_str(), None, 0).expect("app");
        set_app_kind(&conn, app, Some(kind)).expect("kind");
        Seg::new(at(hour), at(hour + 1), "active")
            .app(app.0)
            .insert(&conn);
    }
    let site = upsert_site(&conn, "example.com").expect("site");
    let sql = "UPDATE segments SET site_id = ?1 WHERE app_id = 1";
    conn.execute(sql, params![site.0]).expect("site");
    conn
}

/// The used time each statistic finds. A new one belongs on this list.
fn used_time(conn: &Connection) -> Vec<(&'static str, i64)> {
    let top = |block| {
        let list = stats_top(conn, DAY, block, 20).expect("top");
        list.entries.iter().map(TopEntry::used_ms).sum::<i64>()
    };
    let detail = |block, key| {
        let list = stats_block_detail(conn, DAY, block, &key, 20).expect("detail");
        list.entries.iter().map(DetailEntry::used_ms).sum::<i64>()
    };
    let summary = stats_summary(conn, DAY).expect("summary");
    let blocks = stats_blocks(conn, DAY).expect("blocks");
    let strip = day_strip(conn, DAY).expect("strip");
    let shown = [StripState::Active, StripState::Passive, StripState::Afk];
    let bars = strip.iter().filter(|b| shown.contains(&b.state));
    let today = today_status(
        conn,
        &TimeZone::UTC,
        at(23),
        None,
        Some("https://example.com/"),
    );
    let today = today.expect("today");
    let background = stats_background(conn, DAY).expect("background");
    let site = || TopKey::Site("example.com".into());
    vec![
        ("summary", summary.used_ms()),
        ("browser", blocks.browser.used_ms()),
        ("games", blocks.games.used_ms()),
        ("apps", blocks.apps.used_ms()),
        ("top sites", top(Block::Browser)),
        ("top games", top(Block::Games)),
        ("top apps", top(Block::Apps)),
        ("pages of a site", detail(Block::Browser, site())),
        (
            "titles of a game",
            detail(Block::Games, TopKey::App(AppId(2))),
        ),
        (
            "titles of an app",
            detail(Block::Apps, TopKey::App(AppId(3))),
        ),
        ("strip", bars.map(|b| b.end_ms - b.start_ms).sum()),
        ("today", today.used_ms),
        ("the popup's site", today.site.map_or(0, |s| s.1)),
        (
            "a site",
            site_used_ms(conn, DAY, "example.com").expect("site"),
        ),
        ("background", background.watch_ms + background.audio_ms),
    ]
}

#[test]
fn a_row_that_does_not_count_is_missing_in_every_statistic() {
    let conn = recorded();
    let before = used_time(&conn);
    for (name, ms) in &before {
        let expected = match *name {
            "summary" | "strip" | "today" => 3 * HOUR,
            "background" => 0,
            _ => HOUR,
        };
        assert_eq!(*ms, expected, "{name}");
    }
    for app in [1, 2, 3] {
        let uncounted = [
            ("away", Seg::new(at(5), at(6), "away")),
            ("desktop", Seg::new(at(6), at(7), "active")),
            ("the day before", Seg::new(at(-2), at(0), "active").app(app)),
            ("the day after", Seg::new(at(24), at(25), "afk").app(app)),
        ];
        for (what, seg) in uncounted {
            seg.insert(&conn);
            assert_eq!(used_time(&conn), before, "{what}, app {app}");
        }
    }
}

/// Background time is in its own total and in no other.
#[test]
fn background_time_counts_only_as_background() {
    let conn = recorded();
    let before = used_time(&conn);
    for (hour, layer) in [(1, "bg_watch"), (2, "bg_audio")] {
        let seg = Seg::new(at(hour), at(hour + 1), "passive").app(1);
        seg.layer(layer).insert(&conn);
    }
    for ((name, before), (_, after)) in before.into_iter().zip(used_time(&conn)) {
        let added = if name == "background" { 2 * HOUR } else { 0 };
        assert_eq!(after, before + added, "{name}");
    }
}
