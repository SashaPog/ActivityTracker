//! The overlay's view models (SPEC §9.10): one pass over the stored totals
//! up to the settled point (kept between ticks in a [`StoredCache`]) plus the
//! live snapshot ([`overlay_data`]), then a
//! pure projection per widget that honours its item toggles. Privacy-
//! filtered like the tray: names, aliases or "Private time", never titles
//! or URLs.

use chrono::TimeZone;
use rusqlite::{Connection, OptionalExtension, params};
use tracker_base::live::LiveSnapshot;
use tracker_base::model::{AliasId, AppId, Layer, SampleKey, State};
use tracker_stats::{
    self as stats, Blocks, LiveTotals, NowLabel, Summary, TimeRange, day_of, day_range, live,
    stats_blocks, stats_summary,
};
use tracker_store::Result;

use super::settings::{BlocksItems, CardItems, PillItems};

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

/// The "app today" line (task 3.12.1): what is in front (app, alias or
/// private time, named as the label) and its time today. Games show played
/// (active) time; a browser adds the site in front with its time today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppLine {
    pub label: NowLabel,
    /// A `game`-kind app under its own name: `used_ms` is played time.
    pub game: bool,
    pub used_ms: i64,
    pub afk_ms: i64,
    /// The site (eTLD+1) and its used time today.
    pub site: Option<(String, i64)>,
}

/// Everything the widgets need, computed once per tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OverlayData {
    pub front: Option<Front>,
    pub today: Today,
    pub blocks: BlockUse,
    pub app_line: Option<AppLine>,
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

/// Time of one identity in a range: used (incl. pending), active, AFK.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct IdTime {
    used: i64,
    active: i64,
    afk: i64,
}

/// Stored time in `range` of exactly the identity of `key` (same app,
/// alias and private flag), never tying alias or private time to the app.
fn stored_identity(conn: &Connection, range: TimeRange, key: &SampleKey) -> Result<IdTime> {
    if range.to_ms <= range.from_ms {
        return Ok(IdTime::default());
    }
    let sql = format!(
        "WITH {} \
         SELECT coalesce(sum(CASE WHEN state != 'away' THEN dur END), 0), \
                coalesce(sum(CASE WHEN state = 'active' THEN dur END), 0), \
                coalesce(sum(CASE WHEN state = 'afk' THEN dur END), 0) \
         FROM counted WHERE app_id IS ?3 AND alias_id IS ?4 AND private = ?5",
        stats::counted(Layer::Main)
    );
    Ok(conn.prepare_cached(&sql)?.query_row(
        params![
            range.from_ms,
            range.to_ms,
            key.app_id.map(|a| a.0),
            key.alias_id.map(|a| a.0),
            key.private
        ],
        |r| {
            Ok(IdTime {
                used: r.get(0)?,
                active: r.get(1)?,
                afk: r.get(2)?,
            })
        },
    )?)
}

/// Live time in `range` of the identity of `key`; pending time is used
/// time in no state.
fn live_identity(snap: &LiveSnapshot, range: TimeRange, key: &SampleKey) -> IdTime {
    let mut t = IdTime::default();
    for p in &snap.pieces {
        if p.key.state == State::Away || !same_identity(&p.key, key) {
            continue;
        }
        let ms = clipped(p.start_ms, p.end_ms, range);
        t.used += ms;
        if p.pending {
            continue;
        }
        match p.key.state {
            State::Active => t.active += ms,
            State::Afk => t.afk += ms,
            _ => {}
        }
    }
    t
}

fn add_id(a: IdTime, b: IdTime) -> IdTime {
    IdTime {
        used: a.used + b.used,
        active: a.active + b.active,
        afk: a.afk + b.afk,
    }
}

/// The last value computed and what it was computed for.
#[derive(Debug)]
struct Memo<K, V>(Option<(K, V)>);

impl<K, V> Default for Memo<K, V> {
    fn default() -> Self {
        Memo(None)
    }
}

impl<K: PartialEq, V: Copy> Memo<K, V> {
    fn get(&mut self, key: K, query: impl FnOnce() -> Result<V>) -> Result<V> {
        if let Some((k, v)) = &self.0
            && *k == key
        {
            return Ok(*v);
        }
        let v = query()?;
        self.0 = Some((key, v));
        Ok(v)
    }
}

/// Who the time of an identity belongs to: app, alias, private.
type Identity = (Option<AppId>, Option<AliasId>, bool);

fn identity(key: &SampleKey) -> Identity {
    (key.app_id, key.alias_id, key.private)
}

/// The stored totals of the last tick (task R.0.7). Stored time changes about
/// every 10 s, the overlay every second, so the queries run again only when
/// the settled point (the end of each range) moves, or when another
/// connection wrote (an app's kind set in Settings moves its time to another
/// block).
#[derive(Debug, Default)]
pub struct StoredCache {
    data_version: Option<i64>,
    totals: Memo<TimeRange, (Summary, Blocks)>,
    session: Memo<(TimeRange, Identity), IdTime>,
    day: Memo<(TimeRange, Identity), IdTime>,
    site: Memo<(TimeRange, String), i64>,
}

impl StoredCache {
    /// Empties the cache if another connection changed the database.
    fn refresh(&mut self, conn: &Connection) -> Result<()> {
        let version: i64 = conn
            .prepare_cached("PRAGMA data_version")?
            .query_row([], |r| r.get(0))?;
        if self.data_version != Some(version) {
            *self = Self {
                data_version: Some(version),
                ..Self::default()
            };
        }
        Ok(())
    }
}

fn same_identity(a: &SampleKey, b: &SampleKey) -> bool {
    identity(a) == identity(b)
}

fn clipped(start: i64, end: i64, range: TimeRange) -> i64 {
    (end.min(range.to_ms) - start.max(range.from_ms)).max(0)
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
/// `day_start_hour`) that contains it. `cache` is the one of the last tick on
/// the same connection.
pub fn overlay_data<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    day_start_hour: u32,
    snap: &LiveSnapshot,
    keep_ms: Option<i64>,
    cache: &mut StoredCache,
) -> Result<OverlayData> {
    cache.refresh(conn)?;
    let today_range = day_range(tz, day_of(tz, snap.now_ms, day_start_hour)?, day_start_hour)?;
    let stored_range = TimeRange {
        from_ms: today_range.from_ms,
        to_ms: snap
            .settled_ms
            .clamp(today_range.from_ms, today_range.to_ms),
    };
    let lv = live::live_overlay(conn, tz, day_start_hour, snap)?;
    let live_day = lv.days.iter().find(|d| d.range == today_range);

    let (stored, sb) = cache.totals.get(stored_range, || {
        Ok((
            stats_summary(conn, stored_range)?,
            stats_blocks(conn, stored_range)?,
        ))
    })?;
    let mut today = Today {
        active_ms: stored.active_ms,
        passive_ms: stored.passive_ms,
        afk_ms: stored.afk_ms,
        pending_ms: 0,
    };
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
    let mut app_line = None;
    if let (Some(now), Some(cur)) = (lv.now.as_ref(), snap.current) {
        let in_session = matches!(
            now.label,
            NowLabel::App(_) | NowLabel::Alias(_) | NowLabel::Private
        );
        let (mut session_ms, mut session_afk_ms) = (None, None);
        if in_session {
            // The session rule (task 3.12.1): the chain gives where the
            // session starts; its clock is this identity's time since.
            let start = snap
                .session
                .as_ref()
                .map_or(cur.since_ms, |c| c.session_start(keep_ms, cur.since_ms))
                .min(cur.since_ms);
            let session = TimeRange {
                from_ms: start,
                to_ms: snap.now_ms,
            };
            let stored_part = TimeRange {
                from_ms: start,
                to_ms: snap.settled_ms.clamp(start, snap.now_ms.max(start)),
            };
            let t = add_id(
                cache.session.get((stored_part, identity(&cur.key)), || {
                    stored_identity(conn, stored_part, &cur.key)
                })?,
                live_identity(snap, session, &cur.key),
            );
            session_ms = Some(t.used);
            session_afk_ms = Some(t.afk);

            let t = add_id(
                cache.day.get((stored_range, identity(&cur.key)), || {
                    stored_identity(conn, stored_range, &cur.key)
                })?,
                live_identity(snap, today_range, &cur.key),
            );
            let game = matches!(now.label, NowLabel::App(_))
                && match cur.key.app_id {
                    Some(app) => app_kind(conn, app.0)?.as_deref() == Some("game"),
                    None => false,
                };
            let site = match &now.site {
                Some(domain) => {
                    let stored = cache.site.get((stored_range, domain.clone()), || {
                        stats::site_used_ms(conn, stored_range, domain)
                    })?;
                    let live = stats::site_live_ms(conn, today_range, snap, domain)?;
                    Some((domain.clone(), stored + live))
                }
                None => None,
            };
            app_line = Some(AppLine {
                label: now.label.clone(),
                game,
                used_ms: if game { t.active } else { t.used },
                afk_ms: t.afk,
                site,
            });
        }
        front = Some(Front {
            label: now.label.clone(),
            site: now.site.clone(),
            state: now.state,
            session_ms,
            session_afk_ms,
        });
    }

    Ok(OverlayData {
        front,
        today,
        blocks,
        app_line,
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
    pub app_line: Option<AppLine>,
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
        app_line: d.app_line.clone().filter(|_| items.app_today),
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
    use tracker_base::live::{CurrentFocus, LivePiece};
    use tracker_base::model::{AliasId, AppId, AwayReason, Layer, TitleId};
    use tracker_store::{open_in_memory, upsert_app};

    use super::*;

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
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
        }
    }

    fn data(d: &Db, s: &LiveSnapshot) -> OverlayData {
        let cache = &mut StoredCache::default();
        overlay_data(&d.conn, &tz(), 4, s, Some(5 * MIN), cache).expect("data")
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
        seg(&d.conn, t0, t0 + 20 * MIN, "active", Some(d.code), false);
        seg(
            &d.conn,
            t0 + 20 * MIN,
            t0 + 23 * MIN,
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
            overlay_data(&d.conn, &tz(), 4, &s, keep, &mut StoredCache::default())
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
        overlay_data(conn, &tz(), 4, s, Some(5 * MIN), cache).expect("data")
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
                    settled - 10_000,
                    settled,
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
        seg(&d.conn, t - 10 * MIN, t, "active", Some(d.code), false);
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
        seg(&writer, t - 10 * MIN, t, "active", Some(app), false);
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
            app_line: Some(AppLine {
                label: NowLabel::App("Space Game".into()),
                game: true,
                used_ms: 125 * MIN,
                afk_ms: 35 * MIN,
                site: None,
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
        assert_eq!(c.app_line.map(|g| g.used_ms), Some(125 * MIN));
        let c = card_view(
            &d,
            &CardItems {
                app_today: false,
                bar: false,
                ..CardItems::default()
            },
        );
        assert_eq!((c.app_line, c.bar), (None, None));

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
        let tz = FixedOffset::east_opt(0).expect("offset");
        let day =
            tracker_stats::day_range(&tz, NaiveDate::from_ymd_opt(2026, 12, 11).expect("date"), 4)
                .expect("day");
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
            private: false,
            away_reason: None,
        };
        let snap = LiveSnapshot {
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
            pending_since_ms: Some(t(907)),
        };
        let o =
            overlay_data(&conn, &tz, 4, &snap, None, &mut StoredCache::default()).expect("overlay");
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
        let lv = live::live_overlay(&conn, &tz, 4, &snap).expect("live");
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
            + lv.days[0].sites[0].used_ms;
        assert_eq!(Some(("youtube.com".into(), site_row)), p.site);
    }
}
