//! The overlay's view models (SPEC §9.10): one pass over the stored totals
//! up to the settled point (kept between ticks in a [`StoredCache`]) plus the
//! live snapshot ([`overlay_data`]), then a
//! pure projection per widget that honours its item toggles. Privacy-
//! filtered like the tray: names, aliases or "Private time", never titles
//! or URLs.

use chrono::TimeZone;
use rusqlite::Connection;
use tracker_base::live::{CurrentFocus, LiveSnapshot};
use tracker_base::model::{AppId, State};
use tracker_stats::counted::{Block, block_of};
use tracker_stats::{
    self as stats, BlockUse, LiveNow, NowLabel, TimeRange, Today, TodayParts, stats_blocks,
    stats_summary,
};
use tracker_store::Result;

use super::settings::{BlocksItems, CardItems, PillItems};

mod stored;
#[cfg(test)]
mod tests;

pub use stored::StoredCache;
use stored::{IdTime, identity, live_identity, stored_identity};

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
    match snap.current.filter(|c| c.key.state != State::Away) {
        Some(front) => is_game(conn, front.key.app_id),
        None => Ok(false),
    }
}

fn is_game(conn: &Connection, app: Option<AppId>) -> Result<bool> {
    Ok(block_of(conn, app)? == Block::Games)
}

/// One tick with a name in front: an app, an alias or private time.
struct Tick<'a> {
    conn: &'a Connection,
    snap: &'a LiveSnapshot,
    today: &'a TodayParts,
    now: &'a LiveNow,
    front: CurrentFocus,
}

impl Tick<'_> {
    /// What is in front in the session. The session rule (task 3.12.1): the
    /// chain gives where the session starts; its clock is this identity's time
    /// since.
    fn session(&self, keep_ms: Option<i64>, cache: &mut StoredCache) -> Result<IdTime> {
        let (snap, key, since) = (self.snap, &self.front.key, self.front.since_ms);
        let start = snap
            .session
            .as_ref()
            .map_or(since, |c| c.session_start(keep_ms, since))
            .min(since);
        let session = TimeRange {
            from_ms: start,
            to_ms: snap.now_ms,
        };
        let stored = TimeRange {
            from_ms: start,
            to_ms: snap.settled_ms.clamp(start, snap.now_ms.max(start)),
        };
        let stored = cache.session.get((stored, identity(key)), || {
            stored_identity(self.conn, stored, key)
        })?;
        Ok(stored + live_identity(snap, session, key))
    }

    fn app_line(&self, cache: &mut StoredCache) -> Result<AppLine> {
        let (key, stored) = (&self.front.key, self.today.stored);
        let day = cache.day.get((stored, identity(key)), || {
            stored_identity(self.conn, stored, key)
        })?;
        let t = day + live_identity(self.snap, self.today.range, key);
        let game = matches!(self.now.label, NowLabel::App(_)) && is_game(self.conn, key.app_id)?;
        Ok(AppLine {
            label: self.now.label.clone(),
            game,
            used_ms: if game { t.active } else { t.used },
            afk_ms: t.afk,
            site: self.site(cache)?,
        })
    }

    /// The site in front with its used time today.
    fn site(&self, cache: &mut StoredCache) -> Result<Option<(String, i64)>> {
        let Some(domain) = &self.now.site else {
            return Ok(None);
        };
        let stored = cache.site.get((self.today.stored, domain.clone()), || {
            stats::site_used_ms(self.conn, self.today.stored, domain)
        })?;
        let live = stats::site_live_ms(self.conn, self.today.range, self.snap, domain)?;
        Ok(Some((domain.clone(), stored + live)))
    }
}

/// The overlay data at `snap.now_ms`, for the day (in `tz`) that contains it.
/// `cache` is the one of the last tick on the same connection.
pub fn overlay_data<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    snap: &LiveSnapshot,
    keep_ms: Option<i64>,
    cache: &mut StoredCache,
) -> Result<OverlayData> {
    cache.refresh(conn)?;
    let today = TodayParts::at(conn, tz, snap.now_ms, Some(snap))?;
    let (summary, blocks) = cache.totals.get(today.stored, || {
        Ok((
            stats_summary(conn, today.stored)?,
            stats_blocks(conn, today.stored)?,
        ))
    })?;
    let mut data = OverlayData {
        front: None,
        today: today.totals(&summary),
        blocks: today.blocks(&blocks),
        app_line: None,
    };
    let now = today.live.as_ref().and_then(|l| l.now.as_ref());
    let (Some(now), Some(front)) = (now, snap.current) else {
        return Ok(data);
    };
    let mut session = None;
    if !matches!(now.label, NowLabel::Desktop | NowLabel::Away(_)) {
        let tick = Tick {
            conn,
            snap,
            today: &today,
            now,
            front,
        };
        session = Some(tick.session(keep_ms, cache)?);
        data.app_line = Some(tick.app_line(cache)?);
    }
    data.front = Some(Front {
        label: now.label.clone(),
        site: now.site.clone(),
        state: now.state,
        session_ms: session.map(|t| t.used),
        session_afk_ms: session.map(|t| t.afk),
    });
    Ok(data)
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
