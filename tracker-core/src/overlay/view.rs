//! The overlay's view models (SPEC §9.10): one pass over the stored totals
//! up to the settled point plus the live snapshot ([`overlay_data`]), then a
//! pure projection per widget that honours its item toggles. Privacy-
//! filtered like the tray: names, aliases or "Private time", never titles
//! or URLs.

use chrono::TimeZone;
use rusqlite::{Connection, OptionalExtension, params};

use super::settings::{BlocksItems, CardItems, PillItems};
use crate::collector::LiveSnapshot;
use crate::error::Result;
use crate::model::{SampleKey, State};
use crate::stats::{
    CLIPPED_MAIN, LiveTotals, NowLabel, TimeRange, day_of, day_range, live, stats_blocks,
    stats_summary,
};

/// What is in front. `session_ms` and `session_afk_ms` are `None` for
/// Desktop and Away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Front {
    pub label: NowLabel,
    /// The site with a browser in front (task 4.6.1).
    pub site: Option<String>,
    pub state: State,
    /// Since it last came to the front (AFK does not restart it).
    pub session_ms: Option<i64>,
    /// AFK time of the same app (or alias / private time) in the session.
    pub session_afk_ms: Option<i64>,
}

/// Today's time for all apps, per state; `pending_ms` is tentative used
/// time in no state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Today {
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub pending_ms: i64,
}

impl Today {
    pub fn used_ms(&self) -> i64 {
        self.active_ms + self.passive_ms + self.afk_ms + self.pending_ms
    }
}

/// Today's used time per dashboard block.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockUse {
    pub browser_ms: i64,
    pub games_ms: i64,
    pub apps_ms: i64,
}

/// The game in front (under its own name) and its time today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pub name: String,
    pub played_ms: i64,
    pub afk_ms: i64,
}

/// Everything the widgets need, computed once per tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayData {
    pub front: Option<Front>,
    pub today: Today,
    pub blocks: BlockUse,
    pub game: Option<Game>,
}

/// Whether the app in front is a `game`-kind app (whatever its privacy), for
/// auto-hide "only over games".
pub fn front_is_game(conn: &Connection, snap: &LiveSnapshot) -> Result<bool> {
    let Some(app) = snap
        .current
        .filter(|c| c.key.state != State::Away)
        .and_then(|c| c.key.app_id)
    else {
        return Ok(false);
    };
    Ok(app_kind(conn, app.0)?.as_deref() == Some("game"))
}

fn app_kind(conn: &Connection, app: i64) -> Result<Option<String>> {
    let kind = conn
        .prepare_cached("SELECT kind FROM apps WHERE id = ?1")?
        .query_row([app], |r| r.get(0))
        .optional()?
        .flatten();
    Ok(kind)
}

/// Stored active and AFK time of the plain app `app` in `range`, without its
/// alias and private time (those must not be tied to the app's name).
fn stored_app(conn: &Connection, range: TimeRange, app: i64) -> Result<(i64, i64)> {
    let sql = format!(
        "WITH {CLIPPED_MAIN} \
         SELECT coalesce(sum(CASE WHEN state = 'active' THEN dur END), 0), \
                coalesce(sum(CASE WHEN state = 'afk' THEN dur END), 0) \
         FROM clipped WHERE app_id = ?3 AND alias_id IS NULL AND NOT private"
    );
    let r = conn
        .prepare_cached(&sql)?
        .query_row(params![range.from_ms, range.to_ms, app], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })?;
    Ok(r)
}

/// Stored AFK time in `range` of exactly the identity of `key` (same app,
/// alias and private flag).
fn stored_identity_afk(conn: &Connection, range: TimeRange, key: &SampleKey) -> Result<i64> {
    if range.to_ms <= range.from_ms {
        return Ok(0);
    }
    let sql = format!(
        "WITH {CLIPPED_MAIN} \
         SELECT coalesce(sum(dur), 0) FROM clipped \
         WHERE state = 'afk' AND app_id IS ?3 AND alias_id IS ?4 AND private = ?5"
    );
    let ms = conn.prepare_cached(&sql)?.query_row(
        params![
            range.from_ms,
            range.to_ms,
            key.app_id.map(|a| a.0),
            key.alias_id.map(|a| a.0),
            key.private
        ],
        |r| r.get(0),
    )?;
    Ok(ms)
}

fn same_identity(a: &SampleKey, b: &SampleKey) -> bool {
    a.app_id == b.app_id && a.alias_id == b.alias_id && a.private == b.private
}

fn clipped(start: i64, end: i64, range: TimeRange) -> i64 {
    (end.min(range.to_ms) - start.max(range.from_ms)).max(0)
}

/// Live (unsettled, not pending) active and AFK time of the plain app `app`
/// within `range`.
fn live_app(snap: &LiveSnapshot, range: TimeRange, app: i64) -> (i64, i64) {
    let mut out = (0, 0);
    for p in &snap.pieces {
        let k = &p.key;
        if p.pending || k.private || k.alias_id.is_some() || k.app_id.map(|a| a.0) != Some(app) {
            continue;
        }
        let ms = clipped(p.start_ms, p.end_ms, range);
        match k.state {
            State::Active => out.0 += ms,
            State::Afk => out.1 += ms,
            _ => {}
        }
    }
    out
}

fn add_live(t: &mut Today, l: &LiveTotals) {
    t.active_ms += l.active_ms;
    t.passive_ms += l.passive_ms;
    t.afk_ms += l.afk_ms;
    t.pending_ms += l.pending_ms;
}

fn live_used(l: &LiveTotals) -> i64 {
    l.active_ms + l.passive_ms + l.afk_ms + l.pending_ms
}

/// The overlay data at `snap.now_ms`, for the day (in `tz`, starting at
/// `day_start_hour`) that contains it.
pub fn overlay_data<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    day_start_hour: u32,
    snap: &LiveSnapshot,
) -> Result<OverlayData> {
    let today_range = day_range(tz, day_of(tz, snap.now_ms, day_start_hour)?, day_start_hour)?;
    let stored_range = TimeRange {
        from_ms: today_range.from_ms,
        to_ms: snap
            .settled_ms
            .clamp(today_range.from_ms, today_range.to_ms),
    };
    let lv = live::live_overlay(conn, tz, day_start_hour, snap)?;
    let live_day = lv.days.iter().find(|d| d.range == today_range);

    let stored = stats_summary(conn, stored_range)?;
    let mut today = Today {
        active_ms: stored.active_ms,
        passive_ms: stored.passive_ms,
        afk_ms: stored.afk_ms,
        pending_ms: 0,
    };
    let sb = stats_blocks(conn, stored_range)?;
    let mut blocks = BlockUse {
        browser_ms: sb.browser.used_ms(),
        games_ms: sb.games.used_ms(),
        apps_ms: sb.apps.used_ms(),
    };
    if let Some(d) = live_day {
        add_live(&mut today, &d.summary);
        blocks.browser_ms += live_used(&d.blocks.browser);
        blocks.games_ms += live_used(&d.blocks.games);
        blocks.apps_ms += live_used(&d.blocks.apps);
    }

    let mut front = None;
    if let (Some(now), Some(cur)) = (lv.now.as_ref(), snap.current) {
        let in_session = matches!(
            now.label,
            NowLabel::App(_) | NowLabel::Alias(_) | NowLabel::Private
        );
        let (session_ms, session_afk_ms) = if in_session {
            let session = TimeRange {
                from_ms: cur.since_ms,
                to_ms: snap.now_ms,
            };
            let stored_part = TimeRange {
                from_ms: cur.since_ms,
                to_ms: snap.settled_ms.clamp(cur.since_ms, snap.now_ms),
            };
            let live_afk: i64 = snap
                .pieces
                .iter()
                .filter(|p| !p.pending && p.key.state == State::Afk)
                .filter(|p| same_identity(&p.key, &cur.key))
                .map(|p| clipped(p.start_ms, p.end_ms, session))
                .sum();
            (
                Some((snap.now_ms - cur.since_ms).max(0)),
                Some(stored_identity_afk(conn, stored_part, &cur.key)? + live_afk),
            )
        } else {
            (None, None)
        };
        front = Some(Front {
            label: now.label.clone(),
            site: now.site.clone(),
            state: now.state,
            session_ms,
            session_afk_ms,
        });
    }

    // The game line names the app, so only for plain (not alias, not
    // private) game time in front.
    let mut game = None;
    if let Some(Front {
        label: NowLabel::App(name),
        site: None,
        ..
    }) = &front
        && let Some(app_id) = snap.current.and_then(|c| c.key.app_id)
        && app_kind(conn, app_id.0)?.as_deref() == Some("game")
    {
        let (sa, sf) = stored_app(conn, stored_range, app_id.0)?;
        let (la, lf) = live_app(snap, today_range, app_id.0);
        game = Some(Game {
            name: name.clone(),
            played_ms: sa + la,
            afk_ms: sf + lf,
        });
    }

    Ok(OverlayData {
        front,
        today,
        blocks,
        game,
    })
}

/// A: the Mini pill. Each field is `None` when its item is off or it does
/// not apply (no session on Desktop or Away).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PillView {
    pub label: Option<NowLabel>,
    pub site: Option<String>,
    pub state: Option<State>,
    pub session_ms: Option<i64>,
    pub afk_ms: Option<i64>,
}

pub fn pill_view(d: &OverlayData, items: &PillItems) -> PillView {
    let f = d.front.as_ref();
    PillView {
        label: f.filter(|_| items.app).map(|f| f.label.clone()),
        site: f.filter(|_| items.app).and_then(|f| f.site.clone()),
        state: f.filter(|_| items.app).map(|f| f.state),
        session_ms: f.filter(|_| items.session).and_then(|f| f.session_ms),
        afk_ms: f.filter(|_| items.afk).and_then(|f| f.session_afk_ms),
    }
}

/// B: the Card.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CardView {
    pub label: Option<NowLabel>,
    pub site: Option<String>,
    pub state: Option<State>,
    pub session_ms: Option<i64>,
    /// Today's state bar.
    pub bar: Option<Today>,
    /// Today's used and AFK time.
    pub today: Option<(i64, i64)>,
    pub game: Option<Game>,
}

pub fn card_view(d: &OverlayData, items: &CardItems) -> CardView {
    let f = d.front.as_ref();
    CardView {
        label: f.filter(|_| items.state).map(|f| f.label.clone()),
        site: f.filter(|_| items.state).and_then(|f| f.site.clone()),
        state: f.filter(|_| items.state).map(|f| f.state),
        session_ms: f.filter(|_| items.session).and_then(|f| f.session_ms),
        bar: items.bar.then_some(d.today),
        today: items.today.then_some((d.today.used_ms(), d.today.afk_ms)),
        game: d.game.clone().filter(|_| items.game),
    }
}

/// C: Blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlocksView {
    pub label: Option<NowLabel>,
    pub site: Option<String>,
    pub state: Option<State>,
    pub session_ms: Option<i64>,
    pub browser_ms: Option<i64>,
    pub games_ms: Option<i64>,
    pub apps_ms: Option<i64>,
    pub used_ms: Option<i64>,
}

pub fn blocks_view(d: &OverlayData, items: &BlocksItems) -> BlocksView {
    let f = d.front.as_ref().filter(|_| items.app);
    BlocksView {
        label: f.map(|f| f.label.clone()),
        site: f.and_then(|f| f.site.clone()),
        state: f.map(|f| f.state),
        session_ms: f.and_then(|f| f.session_ms),
        browser_ms: items.browser.then_some(d.blocks.browser_ms),
        games_ms: items.games.then_some(d.blocks.games_ms),
        apps_ms: items.apps.then_some(d.blocks.apps_ms),
        used_ms: items.today.then_some(d.today.used_ms()),
    }
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, NaiveDate};
    use rusqlite::params;

    use super::*;
    use crate::collector::{CurrentFocus, LivePiece};
    use crate::db::{open_in_memory, upsert_app};
    use crate::model::{AliasId, AppId, AwayReason, Layer, TitleId};

    const SEC: i64 = 1000;
    const MIN: i64 = 60 * SEC;

    fn tz() -> FixedOffset {
        FixedOffset::east_opt(2 * 3600).expect("offset")
    }

    /// Start of 2026-12-09 (04:00 local) in UTC ms.
    fn day_start() -> i64 {
        day_range(&tz(), NaiveDate::from_ymd_opt(2026, 12, 9).expect("d"), 4)
            .expect("day")
            .from_ms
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

    fn seg(conn: &Connection, start: i64, end: i64, state: &str, app: Option<i64>, private: bool) {
        conn.execute(
            "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, private) \
             VALUES (?1, ?2, 'main', ?3, ?4, ?5)",
            params![start, end, state, app, private],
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
            private: false,
            away_reason: None,
        }
    }

    /// Settled at `t`; one live piece `[t, t + live)` of `k`, which is in
    /// front since `since`.
    fn snap(t: i64, live: i64, k: SampleKey, pending: bool, since: i64) -> LiveSnapshot {
        LiveSnapshot {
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
        }
    }

    fn data(d: &Db, s: &LiveSnapshot) -> OverlayData {
        overlay_data(&d.conn, &tz(), 4, s).expect("data")
    }

    #[test]
    fn front_session_today_and_blocks() {
        let d = db();
        let t0 = day_start();
        // Yesterday's part is not today's.
        seg(
            &d.conn,
            t0 - 30 * MIN,
            t0 + 10 * MIN,
            "active",
            Some(d.chrome),
            false,
        );
        seg(
            &d.conn,
            t0 + 10 * MIN,
            t0 + 15 * MIN,
            "active",
            Some(d.code),
            false,
        );
        // The current session (since t0 + 15 min) has 2 min AFK stored.
        seg(
            &d.conn,
            t0 + 15 * MIN,
            t0 + 17 * MIN,
            "afk",
            Some(d.code),
            false,
        );
        seg(
            &d.conn,
            t0 + 17 * MIN,
            t0 + 20 * MIN,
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
        assert_eq!(v.game, None, "no game in front");
        assert!(!front_is_game(&d.conn, &s).expect("kind"));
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
        seg(&d.conn, t0, t0 + 30 * MIN, "active", Some(d.game), false);
        seg(
            &d.conn,
            t0 + 30 * MIN,
            t0 + 35 * MIN,
            "afk",
            Some(d.game),
            false,
        );
        // Private game time is not tied to the game's name.
        seg(
            &d.conn,
            t0 + 35 * MIN,
            t0 + 50 * MIN,
            "active",
            Some(d.game),
            true,
        );
        seg(
            &d.conn,
            t0 + 50 * MIN,
            t0 + 60 * MIN,
            "active",
            Some(d.code),
            false,
        );
        let t = t0 + 60 * MIN;
        let s = snap(t, 10 * SEC, key(State::Active, Some(d.game)), false, t);
        let v = data(&d, &s);
        assert_eq!(
            v.game,
            Some(Game {
                name: "Space Game".into(),
                played_ms: 30 * MIN + 10 * SEC,
                afk_ms: 5 * MIN,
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
        assert_eq!(v.game, None);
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
        assert_eq!(v.game, None);
    }

    #[test]
    fn desktop_and_away_have_no_session() {
        let d = db();
        let t = day_start() + 60 * MIN;
        let s = snap(t, 5 * SEC, key(State::Active, None), false, t);
        let f = data(&d, &s).front.expect("front");
        assert_eq!(f.label, NowLabel::Desktop);
        assert_eq!((f.session_ms, f.session_afk_ms), (None, None));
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
            game: Some(Game {
                name: "Space Game".into(),
                played_ms: 125 * MIN,
                afk_ms: 35 * MIN,
            }),
        }
    }

    #[test]
    fn widgets_show_the_site_with_the_app() {
        let mut d = sample();
        if let Some(f) = d.front.as_mut() {
            f.label = NowLabel::App("Google Chrome".into());
            f.site = Some("youtube.com".into());
        }
        let site = Some("youtube.com".to_owned());
        assert_eq!(pill_view(&d, &PillItems::default()).site, site);
        assert_eq!(card_view(&d, &CardItems::default()).site, site);
        assert_eq!(blocks_view(&d, &BlocksItems::default()).site, site);
        // Off with the app item.
        let off = PillItems {
            app: false,
            session: true,
            afk: true,
        };
        assert_eq!(pill_view(&d, &off).site, None);
    }

    #[test]
    fn widgets_show_only_their_items() {
        let d = sample();
        let p = pill_view(&d, &PillItems::default());
        assert_eq!(p.label, Some(NowLabel::App("Space Game".into())));
        assert_eq!((p.session_ms, p.afk_ms), (Some(72 * MIN), Some(4 * MIN)));
        let p = pill_view(
            &d,
            &PillItems {
                app: false,
                session: true,
                afk: false,
            },
        );
        assert_eq!((p.label, p.state, p.afk_ms), (None, None, None));

        let c = card_view(&d, &CardItems::default());
        assert_eq!(c.today, Some((292 * MIN, 42 * MIN)));
        assert_eq!(c.bar, Some(d.today));
        assert_eq!(c.game.map(|g| g.played_ms), Some(125 * MIN));
        let c = card_view(
            &d,
            &CardItems {
                game: false,
                bar: false,
                ..CardItems::default()
            },
        );
        assert_eq!((c.game, c.bar), (None, None));

        let b = blocks_view(&d, &BlocksItems::default());
        assert_eq!(
            (b.browser_ms, b.games_ms, b.apps_ms, b.used_ms),
            (
                Some(72 * MIN),
                Some(160 * MIN),
                Some(60 * MIN),
                Some(292 * MIN)
            )
        );
        let b = blocks_view(
            &d,
            &BlocksItems {
                app: false,
                browser: false,
                ..BlocksItems::default()
            },
        );
        assert_eq!((b.label, b.session_ms, b.browser_ms), (None, None, None));
    }
}
