//! The overlay's view model (SPEC §9.10): what it shows, from the stored
//! totals up to the settled point plus the live snapshot. Privacy-filtered
//! like the tray: names, aliases or "Private time", never titles or URLs.

use chrono::TimeZone;
use rusqlite::{Connection, OptionalExtension, params};

use super::settings::Items;
use crate::collector::LiveSnapshot;
use crate::error::Result;
use crate::model::{SampleKey, State};
use crate::stats::{CLIPPED_MAIN, NowLabel, TimeRange, day_of, day_range, live, stats_summary};

/// The app in front; `on_ms` (time since it came to the front) is `None`
/// for Desktop and Away.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrontApp {
    pub label: NowLabel,
    pub on_ms: Option<i64>,
}

/// Today's totals for all apps; an item turned off is `None`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Today {
    pub used_ms: Option<i64>,
    pub active_ms: Option<i64>,
    pub afk_ms: Option<i64>,
}

/// The game in front and its time today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pub name: String,
    pub played_ms: i64,
    pub afk_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayView {
    pub app: Option<FrontApp>,
    pub today: Today,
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

/// Stored active and AFK time of `app` in `range`, without its alias and
/// private time (those must not be tied to the app's name).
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

/// Live (unsettled, not pending) active and AFK time of the plain app
/// `app` within `range`.
fn live_app(snap: &LiveSnapshot, range: TimeRange, app: i64) -> (i64, i64) {
    let mut out = (0, 0);
    for p in &snap.pieces {
        let k: &SampleKey = &p.key;
        if p.pending || k.private || k.alias_id.is_some() || k.app_id.map(|a| a.0) != Some(app) {
            continue;
        }
        let ms = (p.end_ms.min(range.to_ms) - p.start_ms.max(range.from_ms)).max(0);
        match k.state {
            State::Active => out.0 += ms,
            State::Afk => out.1 += ms,
            _ => {}
        }
    }
    out
}

/// The overlay content at `snap.now_ms`, for the day (in `tz`, starting at
/// `day_start_hour`) that contains it.
pub fn overlay_view<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    day_start_hour: u32,
    snap: &LiveSnapshot,
    items: &Items,
) -> Result<OverlayView> {
    let today = day_range(tz, day_of(tz, snap.now_ms, day_start_hour)?, day_start_hour)?;
    let stored_range = TimeRange {
        from_ms: today.from_ms,
        to_ms: snap.settled_ms.clamp(today.from_ms, today.to_ms),
    };
    let lv = live::live_overlay(conn, tz, day_start_hour, snap)?;
    let now = lv.now.as_ref();

    let app = if items.app {
        now.map(|n| FrontApp {
            label: n.label.clone(),
            on_ms: matches!(
                n.label,
                NowLabel::App(_) | NowLabel::Alias(_) | NowLabel::Private
            )
            .then(|| (snap.now_ms - n.since_ms).max(0)),
        })
    } else {
        None
    };

    let mut today_view = Today::default();
    if items.used || items.active || items.afk {
        let stored = stats_summary(conn, stored_range)?;
        let live_today = lv
            .days
            .iter()
            .find(|d| d.range == today)
            .map(|d| d.summary)
            .unwrap_or_default();
        let active = stored.active_ms + live_today.active_ms;
        let afk = stored.afk_ms + live_today.afk_ms;
        let used = stored.used_ms()
            + live_today.active_ms
            + live_today.passive_ms
            + live_today.afk_ms
            + live_today.pending_ms;
        today_view = Today {
            used_ms: items.used.then_some(used),
            active_ms: items.active.then_some(active),
            afk_ms: items.afk.then_some(afk),
        };
    }

    // The game item names the app, so only for plain (not alias, not
    // private) game time in front.
    let mut game = None;
    if items.game
        && let Some(n) = now
        && let NowLabel::App(name) = &n.label
        && let Some(app_id) = snap.current.and_then(|c| c.key.app_id)
        && app_kind(conn, app_id.0)?.as_deref() == Some("game")
    {
        let (sa, sf) = stored_app(conn, stored_range, app_id.0)?;
        let (la, lf) = live_app(snap, today, app_id.0);
        game = Some(Game {
            name: name.clone(),
            played_ms: sa + la,
            afk_ms: sf + lf,
        });
    }

    Ok(OverlayView {
        app,
        today: today_view,
        game,
    })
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
        game: i64,
        alias: i64,
    }

    /// code.exe ("VS Code"), game.exe (kind game, "Space Game"), an alias.
    fn db() -> Db {
        let conn = open_in_memory().expect("db");
        let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
        conn.execute(
            "UPDATE apps SET display_name = 'VS Code' WHERE id = ?1",
            [code],
        )
        .expect("name");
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

    fn all() -> Items {
        Items::default()
    }

    #[test]
    fn app_in_front_with_today_totals_and_no_game() {
        let d = db();
        let t0 = day_start();
        // Yesterday's time is not today's.
        seg(
            &d.conn,
            t0 - 30 * MIN,
            t0 + 10 * MIN,
            "active",
            Some(d.code),
            false,
        );
        seg(
            &d.conn,
            t0 + 10 * MIN,
            t0 + 15 * MIN,
            "afk",
            Some(d.code),
            false,
        );
        seg(
            &d.conn,
            t0 + 15 * MIN,
            t0 + 20 * MIN,
            "passive",
            Some(d.code),
            false,
        );
        let t = t0 + 20 * MIN;
        let s = snap(
            t,
            30 * SEC,
            key(State::Active, Some(d.code)),
            false,
            t0 + 15 * MIN,
        );
        let v = overlay_view(&d.conn, &tz(), 4, &s, &all()).expect("view");
        assert_eq!(
            v.app,
            Some(FrontApp {
                label: NowLabel::App("VS Code".into()),
                on_ms: Some(5 * MIN + 30 * SEC)
            })
        );
        assert_eq!(
            v.today,
            Today {
                used_ms: Some(20 * MIN + 30 * SEC),
                active_ms: Some(10 * MIN + 30 * SEC),
                afk_ms: Some(5 * MIN),
            }
        );
        assert_eq!(v.game, None, "no game in front");
        assert!(!front_is_game(&d.conn, &s).expect("kind"));
    }

    #[test]
    fn pending_time_is_used_but_not_active() {
        let d = db();
        let t = day_start() + 60 * MIN;
        let s = snap(t, 40 * SEC, key(State::Active, Some(d.code)), true, t);
        let v = overlay_view(&d.conn, &tz(), 4, &s, &all()).expect("view");
        assert_eq!(v.today.used_ms, Some(40 * SEC));
        assert_eq!(v.today.active_ms, Some(0));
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
        let v = overlay_view(&d.conn, &tz(), 4, &s, &all()).expect("view");
        assert_eq!(
            v.game,
            Some(Game {
                name: "Space Game".into(),
                played_ms: 30 * MIN + 10 * SEC,
                afk_ms: 5 * MIN,
            })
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
        let v = overlay_view(&d.conn, &tz(), 4, &s, &all()).expect("view");
        assert_eq!(
            v.app.map(|a| a.label),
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
        let v = overlay_view(&d.conn, &tz(), 4, &s, &all()).expect("view");
        let app = v.app.expect("app");
        assert_eq!(app.label, NowLabel::Private);
        assert_eq!(app.on_ms, Some(5 * SEC));
        assert_eq!(v.game, None);
    }

    #[test]
    fn desktop_and_away_have_no_time_on_app() {
        let d = db();
        let t = day_start() + 60 * MIN;
        let s = snap(t, 5 * SEC, key(State::Active, None), false, t);
        let v = overlay_view(&d.conn, &tz(), 4, &s, &all()).expect("view");
        assert_eq!(
            v.app,
            Some(FrontApp {
                label: NowLabel::Desktop,
                on_ms: None
            })
        );
        let mut k = key(State::Away, None);
        k.away_reason = Some(AwayReason::Lock);
        let s = snap(t, 5 * SEC, k, false, t);
        let v = overlay_view(&d.conn, &tz(), 4, &s, &all()).expect("view");
        assert_eq!(v.app.map(|a| a.on_ms), Some(None));
        assert!(!front_is_game(&d.conn, &s).expect("kind"));
    }

    #[test]
    fn items_turned_off_are_left_out() {
        let d = db();
        let t = day_start() + 60 * MIN;
        let s = snap(t, 5 * SEC, key(State::Active, Some(d.game)), false, t);
        let items = Items {
            app: false,
            used: true,
            active: false,
            afk: false,
            game: false,
        };
        let v = overlay_view(&d.conn, &tz(), 4, &s, &items).expect("view");
        assert_eq!(v.app, None);
        assert_eq!(
            v.today,
            Today {
                used_ms: Some(5 * SEC),
                active_ms: None,
                afk_ms: None
            }
        );
        assert_eq!(v.game, None);
    }
}
