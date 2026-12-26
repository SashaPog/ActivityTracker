//! Tests of the overlay's view models.

use std::ops::Range;

use jiff::civil::date;
use jiff::tz::Offset;
use jiff::tz::TimeZone;
use rusqlite::params;
use tracker_base::live::{CurrentFocus, LivePiece};
use tracker_base::model::{AliasId, AppId, AwayReason, Layer, SampleKey, TitleId};
use tracker_stats::day_range;
use tracker_store::{open_in_memory, upsert_app};

use super::*;
use crate::settings::Widgets;
use crate::table::def;

const SEC: i64 = 1000;
const MIN: i64 = 60 * SEC;

fn tz() -> TimeZone {
    TimeZone::fixed(Offset::constant(2))
}

/// Start of 2026-12-09 (04:00 local) in UTC ms.
fn day_start() -> i64 {
    day_range(&tz(), date(2026, 12, 9), 4).expect("day").from_ms
}

struct Db {
    conn: Connection,
    code: i64,
    chrome: i64,
    game: i64,
    alias: i64,
}

/// code.exe ("VS Code"), chrome.exe (browser), game.exe (game, "Space
/// Game"), an alias "Reading".
fn db() -> Db {
    let conn = open_in_memory().expect("db");
    let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
    conn.execute(
        "UPDATE apps SET display_name = 'VS Code' WHERE id = ?1",
        [code],
    )
    .expect("name");
    let chrome = upsert_app(&conn, "chrome.exe", None, 0).expect("app").0;
    conn.execute("UPDATE apps SET kind = 'browser' WHERE id = ?1", [chrome])
        .expect("kind");
    let game = upsert_app(&conn, "game.exe", None, 0).expect("app").0;
    conn.execute(
        "UPDATE apps SET kind = 'game', display_name = 'Space Game' WHERE id = ?1",
        [game],
    )
    .expect("kind");
    conn.execute("INSERT INTO aliases (name) VALUES ('Reading')", [])
        .expect("alias");
    let alias = conn.last_insert_rowid();
    Db {
        conn,
        code,
        chrome,
        game,
        alias,
    }
}

fn seg(conn: &Connection, time: Range<i64>, state: &str, app: Option<i64>, private: bool) {
    conn.execute(
        "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, private) \
         VALUES (?1, ?2, 'main', ?3, ?4, ?5)",
        params![time.start, time.end, state, app, private],
    )
    .expect("segment");
}

fn key(state: State, app: Option<i64>) -> SampleKey {
    SampleKey {
        layer: Layer::Main,
        state,
        app_id: app.map(AppId),
        title_id: Some(TitleId(1)),
        url_id: None,
        site_id: None,
        alias_id: None,
        addr_hash: None,
        private: false,
        away_reason: None,
    }
}

/// Settled at `t`; one live piece `[t, t + live)` of `k`, which is in
/// front since `since`.
fn snap(t: i64, live: i64, k: SampleKey, pending: bool, since: i64) -> LiveSnapshot {
    LiveSnapshot {
        trouble: None,
        settled_ms: t,
        now_ms: t + live,
        pieces: vec![LivePiece {
            start_ms: t,
            end_ms: t + live,
            key: k,
            pending,
        }],
        current: Some(CurrentFocus {
            key: k,
            since_ms: since,
        }),
        pending_since_ms: None,
        session: None,
        bg_watch: Vec::new(),
        bg_audio: Vec::new(),
        playing: Vec::new(),
    }
}

fn data(d: &Db, s: &LiveSnapshot) -> OverlayData {
    let cache = &mut StoredCache::default();
    overlay_data(&d.conn, &tz(), s, Some(5 * MIN), cache).expect("data")
}

#[test]
fn front_session_today_and_blocks() {
    let d = db();
    let t0 = day_start();
    // Yesterday's part is not today's.
    seg(
        &d.conn,
        t0 - 30 * MIN..t0 + 10 * MIN,
        "active",
        Some(d.chrome),
        false,
    );
    seg(
        &d.conn,
        t0 + 10 * MIN..t0 + 15 * MIN,
        "active",
        Some(d.code),
        false,
    );
    // The current session (since t0 + 15 min) has 2 min AFK stored.
    seg(
        &d.conn,
        t0 + 15 * MIN..t0 + 17 * MIN,
        "afk",
        Some(d.code),
        false,
    );
    seg(
        &d.conn,
        t0 + 17 * MIN..t0 + 20 * MIN,
        "passive",
        Some(d.code),
        false,
    );
    let t = t0 + 20 * MIN;
    let mut s = snap(
        t,
        30 * SEC,
        key(State::Afk, Some(d.code)),
        false,
        t0 + 15 * MIN,
    );
    s.current = s.current.map(|mut c| {
        c.key.state = State::Afk;
        c
    });
    let v = data(&d, &s);
    assert_eq!(
        v.front,
        Some(Front {
            label: NowLabel::App("VS Code".into()),
            site: None,
            state: State::Afk,
            session_ms: Some(5 * MIN + 30 * SEC),
            session_afk_ms: Some(2 * MIN + 30 * SEC),
        })
    );
    assert_eq!(
        v.today,
        Today {
            active_ms: 15 * MIN,
            passive_ms: 3 * MIN,
            afk_ms: 2 * MIN + 30 * SEC,
            pending_ms: 0,
        }
    );
    assert_eq!(
        v.blocks,
        BlockUse {
            browser_ms: 10 * MIN,
            games_ms: 0,
            apps_ms: 10 * MIN + 30 * SEC,
        }
    );
    assert_eq!(
        v.app_line,
        Some(AppLine {
            label: NowLabel::App("VS Code".into()),
            game: false,
            used_ms: 10 * MIN + 30 * SEC,
            afk_ms: 2 * MIN + 30 * SEC,
            site: None,
        }),
        "any app has its line"
    );
    assert!(!front_is_game(&d.conn, &s).expect("kind"));
}

#[test]
fn browser_line_has_the_site_and_its_time_today() {
    let d = db();
    let t0 = day_start();
    let yt = tracker_store::repo::upsert_site(&d.conn, "www.youtube.com").expect("site");
    let gh = tracker_store::repo::upsert_site(&d.conn, "github.com").expect("site");
    let site_seg = |start: i64, end: i64, site: tracker_base::model::SiteId| {
        d.conn
            .execute(
                "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, site_id) \
                 VALUES (?1, ?2, 'main', 'active', ?3, ?4)",
                params![start, end, d.chrome, site.0],
            )
            .expect("segment");
    };
    site_seg(t0, t0 + 40 * MIN, yt);
    site_seg(t0 + 40 * MIN, t0 + 50 * MIN, gh);
    let t = t0 + 50 * MIN;
    let mut k = key(State::Active, Some(d.chrome));
    k.site_id = Some(yt);
    let s = snap(t, 6 * MIN, k, false, t);
    let line = data(&d, &s).app_line.expect("line");
    assert_eq!(line.label, NowLabel::App("chrome.exe".into()));
    assert_eq!(line.used_ms, 56 * MIN, "the browser's time today");
    assert_eq!(line.site, Some(("youtube.com".into(), 46 * MIN)));
}

#[test]
fn session_follows_the_rule() {
    let d = db();
    let t0 = day_start();
    // Code 20 min, Chrome 3 min, Code again (live) 1 min.
    seg(&d.conn, t0..t0 + 20 * MIN, "active", Some(d.code), false);
    seg(
        &d.conn,
        t0 + 20 * MIN..t0 + 23 * MIN,
        "active",
        Some(d.chrome),
        false,
    );
    let t = t0 + 23 * MIN;
    let mut s = snap(t, MIN, key(State::Active, Some(d.code)), false, t);
    s.session = Some(tracker_base::live::SessionChain {
        start_ms: t0,
        breaks: vec![tracker_base::live::SessionBreak {
            gap_ms: 3 * MIN,
            start_ms: t,
        }],
    });
    let session = |keep| {
        overlay_data(&d.conn, &tz(), &s, keep, &mut StoredCache::default())
            .expect("data")
            .front
            .and_then(|f| f.session_ms)
    };
    // Keep 5 min: the session continues, counting Code's time only.
    assert_eq!(session(Some(5 * MIN)), Some(21 * MIN));
    // Keep 2 min, or restart on switch: only the current run.
    assert_eq!(session(Some(2 * MIN)), Some(MIN));
    assert_eq!(session(None), Some(MIN));
}

fn tick(conn: &Connection, s: &LiveSnapshot, cache: &mut StoredCache) -> OverlayData {
    overlay_data(conn, &tz(), s, Some(5 * MIN), cache).expect("data")
}

/// Task R.0.7: with a kept cache every tick shows what a fresh query
/// would, whatever is in front and wherever the settled point is.
#[test]
fn kept_totals_equal_fresh_ones() {
    let d = db();
    let t = day_start() + 60 * MIN;
    let site = tracker_store::repo::upsert_site(&d.conn, "github.com").expect("site");
    let mut browser = key(State::Active, Some(d.chrome));
    browser.site_id = Some(site);
    let fronts = [
        key(State::Active, Some(d.code)),
        browser,
        key(State::Active, Some(d.game)),
        key(State::Afk, Some(d.code)),
        key(State::Active, None),
    ];
    let mut cache = StoredCache::default();
    for step in 0..60 {
        let settled = t + (step / 10) * 10_000;
        if step % 10 == 0 {
            seg(
                &d.conn,
                settled - 10_000..settled,
                "active",
                Some(d.code),
                false,
            );
        }
        let front = fronts[usize::try_from(step / 3).expect("index") % fronts.len()];
        let s = snap(
            settled,
            (step % 10 + 1) * 1000,
            front,
            false,
            settled - 20_000,
        );
        assert_eq!(tick(&d.conn, &s, &mut cache), data(&d, &s), "step {step}");
    }
}

/// Task R.0.7: the stored part is queried once per settled point.
#[test]
fn stored_totals_are_queried_again_only_when_the_settled_point_moves() {
    let d = db();
    let t = day_start() + 60 * MIN;
    seg(&d.conn, t - 10 * MIN..t, "active", Some(d.code), false);
    let k = key(State::Active, Some(d.code));
    let mut cache = StoredCache::default();
    let at = |settled, live| snap(settled, live, k, false, t - 10 * MIN);
    assert_eq!(
        tick(&d.conn, &at(t, 1000), &mut cache).today.active_ms,
        10 * MIN + 1000
    );
    // A query would now find nothing. (Changes of this same connection
    // don't count as another writer's.)
    d.conn.execute("DELETE FROM segments", []).expect("delete");
    let later = tick(&d.conn, &at(t, 5000), &mut cache);
    assert_eq!(later.today.active_ms, 10 * MIN + 5000, "live time goes on");
    assert_eq!(later.blocks.apps_ms, 10 * MIN + 5000);
    assert_eq!(later.app_line.expect("line").used_ms, 10 * MIN + 5000);
    assert_eq!(
        later.front.expect("front").session_ms,
        Some(10 * MIN + 5000)
    );
    let moved = tick(&d.conn, &at(t + 5000, 1000), &mut cache);
    assert_eq!(moved.today.active_ms, 1000, "queried again");
}

/// Task R.0.7: a kind set in Settings shows at once, also while the
/// settled point stands still (paused).
#[test]
fn a_write_of_another_connection_empties_the_cache() {
    let dir = std::env::temp_dir().join(format!("overlay-cache-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("mkdir");
    let path = dir.join("tracker.db");
    let writer = tracker_store::open(&path).expect("writer");
    let app = upsert_app(&writer, "thing.exe", None, 0).expect("app").0;
    let t = day_start() + 60 * MIN;
    seg(&writer, t - 10 * MIN..t, "active", Some(app), false);
    let reader = tracker_store::open_read_only(&path).expect("reader");
    let mut cache = StoredCache::default();
    let s = snap(t, 1000, key(State::Active, Some(app)), false, t);
    assert_eq!(
        tick(&reader, &s, &mut cache).blocks.apps_ms,
        10 * MIN + 1000
    );
    writer
        .execute("UPDATE apps SET kind = 'game' WHERE id = ?1", [app])
        .expect("kind");
    let after = tick(&reader, &s, &mut cache).blocks;
    assert_eq!((after.apps_ms, after.games_ms), (0, 10 * MIN + 1000));
    drop((reader, writer));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pending_time_is_used_but_in_no_state() {
    let d = db();
    let t = day_start() + 60 * MIN;
    let s = snap(t, 40 * SEC, key(State::Active, Some(d.code)), true, t);
    let v = data(&d, &s);
    assert_eq!(v.today.used_ms(), 40 * SEC);
    assert_eq!(v.today.active_ms, 0);
    assert_eq!(v.today.pending_ms, 40 * SEC);
    assert_eq!(v.blocks.apps_ms, 40 * SEC);
}

#[test]
fn game_in_front_shows_its_played_and_afk_today() {
    let d = db();
    let t0 = day_start();
    seg(&d.conn, t0..t0 + 30 * MIN, "active", Some(d.game), false);
    seg(
        &d.conn,
        t0 + 30 * MIN..t0 + 35 * MIN,
        "afk",
        Some(d.game),
        false,
    );
    // Private game time is not tied to the game's name.
    seg(
        &d.conn,
        t0 + 35 * MIN..t0 + 50 * MIN,
        "active",
        Some(d.game),
        true,
    );
    seg(
        &d.conn,
        t0 + 50 * MIN..t0 + 60 * MIN,
        "active",
        Some(d.code),
        false,
    );
    let t = t0 + 60 * MIN;
    let s = snap(t, 10 * SEC, key(State::Active, Some(d.game)), false, t);
    let v = data(&d, &s);
    assert_eq!(
        v.app_line,
        Some(AppLine {
            label: NowLabel::App("Space Game".into()),
            game: true,
            used_ms: 30 * MIN + 10 * SEC,
            afk_ms: 5 * MIN,
            site: None,
        })
    );
    assert_eq!(
        v.blocks.games_ms,
        50 * MIN + 10 * SEC,
        "the block has it all"
    );
    assert!(front_is_game(&d.conn, &s).expect("kind"));
}

#[test]
fn alias_and_private_hide_the_app_and_the_game() {
    let d = db();
    let t = day_start() + 60 * MIN;
    let mut k = key(State::Active, Some(d.game));
    k.alias_id = Some(AliasId(d.alias));
    let s = snap(t, 5 * SEC, k, false, t);
    let v = data(&d, &s);
    assert_eq!(
        v.front.map(|f| f.label),
        Some(NowLabel::Alias("Reading".into()))
    );
    // The line names the alias, with the alias's time only: not a game.
    let line = v.app_line.expect("line");
    assert_eq!(line.label, NowLabel::Alias("Reading".into()));
    assert!(!line.game);
    assert_eq!(line.used_ms, 5 * SEC);
    assert!(
        front_is_game(&d.conn, &s).expect("kind"),
        "auto-hide still sees a game"
    );

    let mut k = key(State::Active, Some(d.game));
    k.private = true;
    let s = snap(t, 5 * SEC, k, false, t);
    let v = data(&d, &s);
    let f = v.front.expect("front");
    assert_eq!(f.label, NowLabel::Private);
    assert_eq!(f.session_ms, Some(5 * SEC));
    let line = v.app_line.expect("line");
    assert_eq!((line.label, line.game), (NowLabel::Private, false));
    assert_eq!(line.used_ms, 5 * SEC);
}

#[test]
fn desktop_and_away_have_no_session() {
    let d = db();
    let t = day_start() + 60 * MIN;
    let s = snap(t, 5 * SEC, key(State::Active, None), false, t);
    let f = data(&d, &s).front.expect("front");
    assert_eq!(f.label, NowLabel::Desktop);
    assert_eq!((f.session_ms, f.session_afk_ms), (None, None));
    assert_eq!(data(&d, &s).app_line, None);
    let mut k = key(State::Away, None);
    k.away_reason = Some(AwayReason::Lock);
    let s = snap(t, 5 * SEC, k, false, t);
    let f = data(&d, &s).front.expect("front");
    assert_eq!(f.label, NowLabel::Away(AwayReason::Lock));
    assert_eq!(f.session_ms, None);
    assert!(!front_is_game(&d.conn, &s).expect("kind"));
}

fn sample() -> OverlayData {
    OverlayData {
        front: Some(Front {
            label: NowLabel::App("Space Game".into()),
            site: None,
            state: State::Active,
            session_ms: Some(72 * MIN),
            session_afk_ms: Some(4 * MIN),
        }),
        today: Today {
            active_ms: 200 * MIN,
            passive_ms: 50 * MIN,
            afk_ms: 42 * MIN,
            pending_ms: 0,
        },
        blocks: BlockUse {
            browser_ms: 72 * MIN,
            games_ms: 160 * MIN,
            apps_ms: 60 * MIN,
        },
        categories: Vec::new(),
        app_line: Some(AppLine {
            label: NowLabel::App("Space Game".into()),
            game: true,
            used_ms: 125 * MIN,
            afk_ms: 35 * MIN,
            site: None,
        }),
    }
}

fn content_of(id: &str, d: &OverlayData, off: &[&str]) -> Content {
    let mut widget = Widgets::default().get(id).expect("widget").clone();
    for key in off {
        widget.set_item(key, false);
    }
    widget_content(def(id).expect("def"), &widget, d)
}

#[test]
fn widgets_show_the_site_with_the_app() {
    let mut d = sample();
    if let Some(f) = d.front.as_mut() {
        f.label = NowLabel::App("Google Chrome".into());
        f.site = Some("youtube.com".into());
    }
    let site = Some("youtube.com".to_owned());
    for id in ["pill", "card", "blocks"] {
        assert_eq!(content_of(id, &d, &[]).site, site, "{id}");
    }
    // Off with the app item.
    assert_eq!(content_of("pill", &d, &["app"]).site, None);
}

#[test]
fn widgets_show_only_their_items() {
    let d = sample();
    let p = content_of("pill", &d, &[]);
    assert_eq!(p.label, Some(NowLabel::App("Space Game".into())));
    assert_eq!(
        (p.session_ms, p.session_afk_ms),
        (Some(72 * MIN), Some(4 * MIN))
    );
    let p = content_of("pill", &d, &["app", "afk"]);
    assert_eq!((p.label, p.state, p.session_afk_ms), (None, None, None));
    assert_eq!(p.session_ms, Some(72 * MIN));

    let c = content_of("card", &d, &[]);
    assert_eq!((c.used_ms, c.afk_ms), (Some(292 * MIN), Some(42 * MIN)));
    assert_eq!(c.bar, Some(d.today));
    assert_eq!(c.app_line.map(|g| g.used_ms), Some(125 * MIN));
    let c = content_of("card", &d, &["app_today", "bar"]);
    assert_eq!((c.app_line, c.bar), (None, None));

    let b = content_of("blocks", &d, &[]);
    assert_eq!(
        (
            b.blocks.browser_ms,
            b.blocks.games_ms,
            b.blocks.apps_ms,
            b.used_ms
        ),
        (
            Some(72 * MIN),
            Some(160 * MIN),
            Some(60 * MIN),
            Some(292 * MIN)
        )
    );
    let b = content_of("blocks", &d, &["app", "browser"]);
    assert_eq!(
        (b.label, b.session_ms, b.blocks.browser_ms),
        (None, None, None)
    );
}

/// Task 4.10.2: for one snapshot the overlay and the popup show the same
/// used today and site time, and the overlay's Browser block equals the
/// dashboard's (stored blocks up to the settled point + live blocks).
#[test]
fn overlay_popup_and_dashboard_totals_agree() {
    const SEC: i64 = 1000;
    let conn = open_in_memory().expect("db");
    let chrome = upsert_app(&conn, "chrome.exe", None, 0).expect("app").0;
    let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
    let yt = tracker_store::repo::upsert_site(&conn, "youtube.com").expect("site");
    let tz = TimeZone::UTC;
    let day = tracker_stats::day_range(&tz, date(2026, 12, 11), 4).expect("day");
    let t = |s: i64| day.from_ms + 3_600_000 + s * SEC;
    let seg = |s: i64, e: i64, app: i64, site: Option<i64>| {
        conn.execute(
            "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, site_id) \
             VALUES (?1, ?2, 'main', 'active', ?3, ?4)",
            params![t(s), t(e), app, site],
        )
        .expect("insert");
    };
    seg(0, 300, code, None);
    seg(300, 900, chrome, Some(yt.0));
    let key = SampleKey {
        layer: Layer::Main,
        state: State::Active,
        app_id: Some(AppId(chrome)),
        title_id: None,
        url_id: None,
        site_id: Some(yt),
        alias_id: None,
        addr_hash: None,
        private: false,
        away_reason: None,
    };
    let snap = LiveSnapshot {
        trouble: None,
        settled_ms: t(900),
        now_ms: t(912),
        pieces: vec![
            LivePiece {
                start_ms: t(900),
                end_ms: t(907),
                key,
                pending: false,
            },
            LivePiece {
                start_ms: t(907),
                end_ms: t(912),
                key,
                pending: true,
            },
        ],
        current: Some(CurrentFocus {
            key,
            since_ms: t(300),
        }),
        session: None,
        bg_watch: Vec::new(),
        bg_audio: Vec::new(),
        playing: Vec::new(),
        pending_since_ms: Some(t(907)),
    };
    let o = overlay_data(&conn, &tz, &snap, None, &mut StoredCache::default()).expect("overlay");
    let p = tracker_stats::today_status(&conn, &tz, t(912), Some(&snap), None).expect("popup");
    assert_eq!(o.today.used_ms(), 912 * SEC);
    assert_eq!(p.used_ms, o.today.used_ms());
    let o_site = o.app_line.and_then(|l| l.site);
    assert_eq!(o_site, Some(("youtube.com".into(), 612 * SEC)));
    assert_eq!(p.site, o_site);
    // The dashboard: stored blocks up to settled + the live day's blocks.
    let stored = tracker_stats::stats_blocks(
        &conn,
        TimeRange {
            from_ms: day.from_ms,
            to_ms: snap.settled_ms,
        },
    )
    .expect("blocks");
    let lv = tracker_stats::live_overlay(&conn, &tz, 4, &snap).expect("live");
    let b = &lv.days[0].blocks.browser;
    let dashboard_browser =
        stored.browser.used_ms() + b.active_ms + b.passive_ms + b.afk_ms + b.pending_ms;
    assert_eq!(o.blocks.browser_ms, dashboard_browser);
    // And the dashboard's site row: stored site + live site row.
    let site_row = tracker_stats::site_used_ms(
        &conn,
        TimeRange {
            from_ms: day.from_ms,
            to_ms: snap.settled_ms,
        },
        "youtube.com",
    )
    .expect("site")
        + lv.days[0].rows[0].used_ms;
    assert_eq!(Some(("youtube.com".into(), site_row)), p.site);
}
