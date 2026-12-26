//! The overlay's view models (SPEC §9.10): one pass over the stored totals
//! up to the settled point (kept between ticks in a [`StoredCache`]) plus the
//! live snapshot ([`overlay_data`]), then a
//! pure projection per widget that honours its item toggles. Privacy-
//! filtered like the tray: names, aliases or "Private time", never titles
//! or URLs.

use rusqlite::Connection;
use tracker_base::live::{CurrentFocus, LiveSnapshot};
use tracker_base::model::{AppId, State};
use tracker_stats::counted::{Block, block_of};
use tracker_stats::{
    self as stats, BlockUse, LiveNow, NowLabel, TimeRange, Today, TodayParts, stats_blocks,
    stats_summary,
};
use tracker_store::Result;

use super::settings::Widget;
use super::table::WidgetDef;

pub mod content;
mod stored;
#[cfg(test)]
mod tests;

pub use content::Content;
use jiff::tz::TimeZone;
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
    /// Today's top categories. The app fills them: the overlay knows no
    /// categories.
    pub categories: Vec<CategoryBar>,
}

/// One category in widget D.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryBar {
    pub name: String,
    pub color: Option<String>,
    pub ms: i64,
    pub share: u8,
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
pub fn overlay_data(
    conn: &Connection,
    tz: &TimeZone,
    snap: &LiveSnapshot,
    keep_ms: Option<i64>,
    cache: &mut StoredCache,
) -> Result<OverlayData> {
    cache.refresh(conn)?;
    let snap = &*stats::covered(conn, snap)?;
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
        categories: Vec::new(),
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

/// What `widget` shows: the fill of each of its items that is on.
pub fn widget_content(def: &WidgetDef, widget: &Widget, d: &OverlayData) -> Content {
    let mut c = Content::default();
    for item in def.items.iter().filter(|i| widget.item_on(i.key)) {
        (item.fill)(&mut c, d);
    }
    c
}
