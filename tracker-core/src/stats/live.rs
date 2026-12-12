//! Live overlay (task 3.5.1): the collector's [`LiveSnapshot`] aggregated
//! the way the dashboard shows it, per day: state totals, block totals and
//! strip bars, plus what is in front now. The UI adds it to the stats it
//! queried up to `settled_ms` and never sums raw time itself.
//!
//! Privacy: only names leave here, never titles. Private time is "Private
//! time" with no app; alias time shows the alias name, never the app behind
//! it (SPEC §6). Live time per site names the registrable domain only; live
//! time per page (its normalized URL, as the Detailed lists key their rows)
//! is added only when asked for, while the dashboard shows Detailed (task
//! 4.10). Neither exists for alias, private or "no extension data" time.

use std::collections::HashMap;

use chrono::TimeZone;
use rusqlite::{Connection, OptionalExtension};

use super::TimeRange;
use super::range::{DayKey, days_in};
use super::strip::StripState;
use super::summary::Background;
use crate::collector::{LivePiece, LiveSnapshot};
use crate::error::Result;
use crate::model::{AwayReason, SampleKey, State};

/// The live time spans at most a few seconds (or the pending stretch, up to
/// the 30 min pending cap) and so at most two days; three is a safe cap.
const MAX_LIVE_DAYS: usize = 3;

/// Live time per state in ms. `pending_ms` is tentative time (it becomes
/// active, or AFK on the crossing tick); it is used time but in no state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LiveTotals {
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub pending_ms: i64,
    pub away_ms: i64,
    pub desktop_ms: i64,
}

/// Live block totals (away and desktop time are in no block).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LiveBlocks {
    pub browser: LiveTotals,
    pub games: LiveTotals,
    pub apps: LiveTotals,
}

/// A live strip bar; `pending` bars are drawn greyed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LiveBar {
    pub start_ms: i64,
    pub end_ms: i64,
    pub state: StripState,
    pub pending: bool,
}

/// Live used time (incl. pending) of one site or page (task 4.10).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveRow {
    /// A registrable domain (or `(browser)`, as the Browser block lists
    /// it), or a page's normalized URL.
    pub key: String,
    pub used_ms: i64,
    /// The site or page in front now: its row ticks.
    pub current: bool,
}

/// The live time of one day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveDay {
    pub day: DayKey,
    pub range: TimeRange,
    pub summary: LiveTotals,
    pub blocks: LiveBlocks,
    /// Live time in the background layers (task 5.6.1).
    pub background: Background,
    pub bars: Vec<LiveBar>,
    /// Browser block sites with live time (task 4.10).
    pub sites: Vec<LiveRow>,
    /// Their pages with live time, by URL: only when asked for (Detailed).
    pub pages: Vec<LiveRow>,
}

/// What the "Now" bar names, privacy-filtered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NowLabel {
    App(String),
    Alias(String),
    Private,
    Desktop,
    Away(AwayReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveNow {
    pub label: NowLabel,
    /// With a browser in front under its own name: the tab's registrable
    /// domain (task 4.6.1). Never for alias, private or browser pages.
    pub site: Option<String>,
    pub state: State,
    pub since_ms: i64,
    pub pending_since_ms: Option<i64>,
    /// The dashboard row in front (task 4.10.4): its block and its key as
    /// the UI keys top entries (`app:3`, `alias:2`, `private`,
    /// `site:youtube.com`, `no_site`). Ids and domains only. `None` for
    /// desktop and away.
    pub row: Option<(super::Block, String)>,
    /// The page in front (its normalized URL), only when pages are asked
    /// for (Detailed) and never for alias or private time.
    pub page: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveOverlay {
    pub settled_ms: i64,
    pub now_ms: i64,
    pub days: Vec<LiveDay>,
    pub now: Option<LiveNow>,
}

/// Desktop time: not away, no app, alias or private flag (SPEC §8).
fn is_desktop(key: &SampleKey) -> bool {
    key.state != State::Away && key.app_id.is_none() && key.alias_id.is_none() && !key.private
}

/// App kinds, site domains and URLs, looked up once per id per overlay.
struct Apps<'c> {
    conn: &'c Connection,
    kinds: HashMap<i64, Block3>,
    domains: HashMap<i64, Option<String>>,
    urls: HashMap<i64, Option<String>>,
}

/// The dashboard block of a segment (SPEC §8 block totals).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Block3 {
    Browser,
    Games,
    Apps,
}

impl<'c> Apps<'c> {
    fn block(&mut self, key: &SampleKey) -> Result<Block3> {
        let Some(app) = key.app_id else {
            return Ok(Block3::Apps);
        };
        if let Some(b) = self.kinds.get(&app.0) {
            return Ok(*b);
        }
        let kind: Option<String> = self
            .conn
            .query_row("SELECT kind FROM apps WHERE id = ?1", [app.0], |r| r.get(0))
            .optional()?;
        let b = match kind.as_deref() {
            Some("browser") => Block3::Browser,
            Some("game") => Block3::Games,
            _ => Block3::Apps,
        };
        self.kinds.insert(app.0, b);
        Ok(b)
    }
}

impl Apps<'_> {
    /// The registrable domain of a site id, as the Browser block groups it.
    fn domain(&mut self, site: i64) -> Result<Option<String>> {
        if let Some(d) = self.domains.get(&site) {
            return Ok(d.clone());
        }
        let d: Option<String> = self
            .conn
            .query_row("SELECT domain FROM sites WHERE id = ?1", [site], |r| {
                r.get(0)
            })
            .optional()?;
        let d = d.map(|d| crate::browser::psl::registrable_domain(&d).to_owned());
        self.domains.insert(site, d.clone());
        Ok(d)
    }

    fn url(&mut self, url: i64) -> Result<Option<String>> {
        if let Some(u) = self.urls.get(&url) {
            return Ok(u.clone());
        }
        let u: Option<String> = self
            .conn
            .query_row("SELECT url FROM urls WHERE id = ?1", [url], |r| r.get(0))
            .optional()?;
        self.urls.insert(url, u.clone());
        Ok(u)
    }
}

/// Adds `ms` to the row `key`, marking it current if it is.
fn add_row(rows: &mut Vec<LiveRow>, key: String, ms: i64, current: bool) {
    match rows.iter_mut().find(|r| r.key == key) {
        Some(r) => {
            r.used_ms += ms;
            r.current |= current;
        }
        None => rows.push(LiveRow {
            key,
            used_ms: ms,
            current,
        }),
    }
}

impl LiveTotals {
    fn add(&mut self, key: &SampleKey, pending: bool, ms: i64) {
        let slot = match key.state {
            State::Away => &mut self.away_ms,
            _ if is_desktop(key) => &mut self.desktop_ms,
            _ if pending => &mut self.pending_ms,
            State::Active => &mut self.active_ms,
            State::Passive => &mut self.passive_ms,
            State::Afk => &mut self.afk_ms,
        };
        *slot += ms;
    }
}

fn strip_state(key: &SampleKey) -> StripState {
    match key.state {
        State::Away => StripState::Away,
        _ if is_desktop(key) => StripState::Desktop,
        State::Active => StripState::Active,
        State::Passive => StripState::Passive,
        State::Afk => StripState::Afk,
    }
}

/// What a piece adds to: its day, and the sites / pages of the Browser block.
struct PieceCtx<'a> {
    /// The key in front now (its site and page rows tick).
    current: Option<&'a SampleKey>,
    pages: bool,
}

fn add_piece(
    day: &mut LiveDay,
    apps: &mut Apps<'_>,
    ctx: &PieceCtx<'_>,
    p: &LivePiece,
) -> Result<()> {
    let start = p.start_ms.max(day.range.from_ms);
    let end = p.end_ms.min(day.range.to_ms);
    if end <= start {
        return Ok(());
    }
    let ms = end - start;
    day.summary.add(&p.key, p.pending, ms);
    if p.key.state != State::Away && !is_desktop(&p.key) {
        let kind = apps.block(&p.key)?;
        let block = match kind {
            Block3::Browser => &mut day.blocks.browser,
            Block3::Games => &mut day.blocks.games,
            Block3::Apps => &mut day.blocks.apps,
        };
        block.add(&p.key, p.pending, ms);
        // Sites and pages as the Browser block lists them (no alias or
        // private time: they have no site).
        let k = &p.key;
        if kind == Block3::Browser
            && !k.private
            && k.alias_id.is_none()
            && let Some(site) = k.site_id
            && let Some(domain) = apps.domain(site.0)?
        {
            let cur = ctx.current.filter(|c| !c.private && c.alias_id.is_none());
            let site_current = cur.is_some_and(|c| c.site_id == Some(site));
            add_row(&mut day.sites, domain, ms, site_current);
            if ctx.pages
                && let Some(url_id) = k.url_id
                && let Some(url) = apps.url(url_id.0)?
            {
                let page_current = site_current && cur.is_some_and(|c| c.url_id == Some(url_id));
                add_row(&mut day.pages, url, ms, page_current);
            }
        }
    }
    let state = strip_state(&p.key);
    let pending = p.pending && state != StripState::Desktop;
    match day.bars.last_mut() {
        Some(last) if last.state == state && last.pending == pending && last.end_ms == start => {
            last.end_ms = end;
        }
        _ => day.bars.push(LiveBar {
            start_ms: start,
            end_ms: end,
            state,
            pending,
        }),
    }
    Ok(())
}

fn now_label(conn: &Connection, key: &SampleKey) -> Result<NowLabel> {
    if let Some(reason) = key.away_reason.filter(|_| key.state == State::Away) {
        return Ok(NowLabel::Away(reason));
    }
    if key.private {
        return Ok(NowLabel::Private);
    }
    if let Some(alias) = key.alias_id {
        let name: Option<String> = conn
            .query_row("SELECT name FROM aliases WHERE id = ?1", [alias.0], |r| {
                r.get(0)
            })
            .optional()?;
        // An alias never falls back to the app behind it.
        return Ok(NowLabel::Alias(name.unwrap_or_default()));
    }
    let Some(app) = key.app_id else {
        return Ok(NowLabel::Desktop);
    };
    let name: Option<String> = conn
        .query_row(
            "SELECT coalesce(display_name, exe_name) FROM apps WHERE id = ?1",
            [app.0],
            |r| r.get(0),
        )
        .optional()?;
    Ok(NowLabel::App(name.unwrap_or_default()))
}

/// The registrable domain of the key's site, if it has a real one.
fn now_site(conn: &Connection, key: &SampleKey) -> Result<Option<String>> {
    if key.private || key.alias_id.is_some() {
        return Ok(None);
    }
    let Some(site) = key.site_id else {
        return Ok(None);
    };
    let domain: Option<String> = conn
        .query_row("SELECT domain FROM sites WHERE id = ?1", [site.0], |r| {
            r.get(0)
        })
        .optional()?;
    Ok(domain
        .filter(|d| d != crate::browser::url::BROWSER_SITE)
        .map(|d| crate::browser::psl::registrable_domain(&d).to_owned()))
}

/// The dashboard row of the key in front (task 4.10.4), keyed as the UI
/// keys top entries; `None` for desktop and away.
fn now_row(apps: &mut Apps<'_>, key: &SampleKey) -> Result<Option<(super::Block, String)>> {
    if key.state == State::Away || is_desktop(key) {
        return Ok(None);
    }
    let block = match apps.block(key)? {
        Block3::Browser => super::Block::Browser,
        Block3::Games => super::Block::Games,
        Block3::Apps => super::Block::Apps,
    };
    let id = if key.private {
        "private".to_owned()
    } else if let Some(alias) = key.alias_id {
        format!("alias:{}", alias.0)
    } else if block == super::Block::Browser {
        match key.site_id {
            Some(site) => match apps.domain(site.0)? {
                Some(d) => format!("site:{d}"),
                None => "no_site".to_owned(),
            },
            None => "no_site".to_owned(),
        }
    } else {
        match key.app_id {
            Some(app) => format!("app:{}", app.0),
            None => return Ok(None),
        }
    };
    Ok(Some((block, id)))
}

/// The time of `spans` inside `range`.
fn clipped_ms(spans: &[(i64, i64)], range: TimeRange) -> i64 {
    let inside = |&(from, to): &(i64, i64)| to.min(range.to_ms) - from.max(range.from_ms);
    spans.iter().map(inside).filter(|ms| *ms > 0).sum()
}

/// Aggregates `snap` per day (days in `tz` starting at `day_start_hour`),
/// with live time per site but not per page.
pub fn live_overlay<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    day_start_hour: u32,
    snap: &LiveSnapshot,
) -> Result<LiveOverlay> {
    live_overlay_with(conn, tz, day_start_hour, snap, false)
}

/// [`live_overlay`], with live time per page too when `pages` (the
/// dashboard shows Detailed, task 4.10).
pub fn live_overlay_with<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    day_start_hour: u32,
    snap: &LiveSnapshot,
    pages: bool,
) -> Result<LiveOverlay> {
    let bg = snap.bg_watch.iter().chain(&snap.bg_audio);
    let main = snap.pieces.iter().map(|p| (p.start_ms, p.end_ms));
    let spans = main.chain(bg.copied());
    let span = TimeRange {
        from_ms: spans.clone().map(|s| s.0).min().unwrap_or(snap.now_ms),
        to_ms: spans.map(|s| s.1).max().unwrap_or(snap.now_ms),
    };
    let days = days_in(tz, span, day_start_hour, MAX_LIVE_DAYS)?.unwrap_or_default();
    let mut apps = Apps {
        conn,
        kinds: HashMap::new(),
        domains: HashMap::new(),
        urls: HashMap::new(),
    };
    let ctx = PieceCtx {
        current: snap.current.as_ref().map(|c| &c.key),
        pages,
    };
    let mut out = Vec::with_capacity(days.len());
    for (day, range) in days {
        let mut live = LiveDay {
            day,
            range,
            summary: LiveTotals::default(),
            blocks: LiveBlocks::default(),
            background: Background {
                watch_ms: clipped_ms(&snap.bg_watch, range),
                audio_ms: clipped_ms(&snap.bg_audio, range),
            },
            bars: Vec::new(),
            sites: Vec::new(),
            pages: Vec::new(),
        };
        for p in &snap.pieces {
            add_piece(&mut live, &mut apps, &ctx, p)?;
        }
        out.push(live);
    }
    let now = snap
        .current
        .map(|c| -> Result<LiveNow> {
            let label = now_label(conn, &c.key)?;
            let site = match label {
                NowLabel::App(_) => now_site(conn, &c.key)?,
                _ => None,
            };
            let row = now_row(&mut apps, &c.key)?;
            let page = match (&row, c.key.url_id) {
                (Some((super::Block::Browser, k)), Some(url))
                    if pages && k.starts_with("site:") =>
                {
                    apps.url(url.0)?
                }
                _ => None,
            };
            Ok(LiveNow {
                label,
                site,
                state: c.key.state,
                since_ms: c.since_ms,
                pending_since_ms: snap.pending_since_ms,
                row,
                page,
            })
        })
        .transpose()?;
    Ok(LiveOverlay {
        settled_ms: snap.settled_ms,
        now_ms: snap.now_ms,
        days: out,
        now,
    })
}

#[cfg(test)]
mod tests {
    use chrono::{FixedOffset, NaiveDate};

    use super::*;
    use crate::collector::CurrentFocus;
    use crate::db::{open_in_memory, upsert_app};
    use crate::model::{AliasId, AppId, Layer, TitleId};
    use crate::stats::day_range;

    const SEC: i64 = 1000;

    fn key(state: State, app: Option<i64>) -> SampleKey {
        SampleKey {
            layer: Layer::Main,
            state,
            app_id: app.map(AppId),
            title_id: Some(TitleId(7)),
            url_id: None,
            site_id: None,
            alias_id: None,
            private: false,
            away_reason: None,
        }
    }

    fn piece(start: i64, end: i64, key: SampleKey, pending: bool) -> LivePiece {
        LivePiece {
            start_ms: start,
            end_ms: end,
            key,
            pending,
        }
    }

    fn tz() -> FixedOffset {
        FixedOffset::east_opt(2 * 3600).expect("offset")
    }

    /// A DB with code.exe (app, "VS Code"), chrome.exe (browser) and
    /// game.exe (game), and an alias "Reading".
    fn db() -> (Connection, i64, i64, i64, i64) {
        let conn = open_in_memory().expect("db");
        let code = upsert_app(&conn, "code.exe", None, 0).expect("app").0;
        conn.execute(
            "UPDATE apps SET display_name = 'VS Code' WHERE id = ?1",
            [code],
        )
        .expect("name");
        let chrome = upsert_app(&conn, "chrome.exe", None, 0).expect("app").0;
        let game = upsert_app(&conn, "game.exe", None, 0).expect("app").0;
        conn.execute("UPDATE apps SET kind = 'game' WHERE id = ?1", [game])
            .expect("kind");
        conn.execute("INSERT INTO aliases (name) VALUES ('Reading')", [])
            .expect("alias");
        let alias = conn.last_insert_rowid();
        (conn, code, chrome, game, alias)
    }

    fn snap(pieces: Vec<LivePiece>, current: Option<SampleKey>) -> LiveSnapshot {
        let now = pieces.last().map_or(0, |p| p.end_ms);
        LiveSnapshot {
            settled_ms: pieces.first().map_or(0, |p| p.start_ms),
            now_ms: now,
            pieces,
            current: current.map(|key| CurrentFocus { key, since_ms: 5 }),
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
            pending_since_ms: None,
        }
    }

    #[test]
    fn totals_split_settled_and_pending_time_by_state_and_block() {
        let (conn, code, chrome, game, _) = db();
        let d = day_range(
            &tz(),
            NaiveDate::from_ymd_opt(2026, 12, 9).expect("date"),
            4,
        )
        .expect("day");
        let t = |s: i64| d.from_ms + 3_600_000 + s * SEC;
        let s = snap(
            vec![
                piece(t(0), t(4), key(State::Active, Some(code)), false),
                piece(t(4), t(6), key(State::Afk, Some(game)), false),
                piece(t(6), t(9), key(State::Active, None), false), // desktop
                piece(t(9), t(20), key(State::Active, Some(chrome)), true),
                piece(t(20), t(25), key(State::Active, None), true), // desktop beats pending
            ],
            None,
        );
        let o = live_overlay(&conn, &tz(), 4, &s).expect("overlay");
        assert_eq!(o.days.len(), 1);
        let day = &o.days[0];
        assert_eq!(day.day, NaiveDate::from_ymd_opt(2026, 12, 9).expect("date"));
        assert_eq!(
            day.summary,
            LiveTotals {
                active_ms: 4 * SEC,
                afk_ms: 2 * SEC,
                pending_ms: 11 * SEC,
                desktop_ms: 8 * SEC,
                ..LiveTotals::default()
            }
        );
        assert_eq!(day.blocks.apps.active_ms, 4 * SEC);
        assert_eq!(day.blocks.games.afk_ms, 2 * SEC);
        assert_eq!(day.blocks.browser.pending_ms, 11 * SEC);
        assert_eq!(day.blocks.browser.active_ms, 0);
        let bars: Vec<_> = day
            .bars
            .iter()
            .map(|b| ((b.end_ms - b.start_ms) / SEC, b.state, b.pending))
            .collect();
        assert_eq!(
            bars,
            [
                (4, StripState::Active, false),
                (2, StripState::Afk, false),
                (3, StripState::Desktop, false),
                (11, StripState::Active, true),
                (5, StripState::Desktop, false),
            ]
        );
    }

    #[test]
    fn background_time_is_split_by_day_and_in_no_total() {
        let (conn, ..) = db();
        let d10 = day_range(
            &tz(),
            NaiveDate::from_ymd_opt(2026, 12, 10).expect("date"),
            4,
        )
        .expect("day");
        let mut s = snap(Vec::new(), None);
        s.bg_watch = vec![(d10.from_ms - 3 * SEC, d10.from_ms + 2 * SEC)];
        s.bg_audio = vec![(d10.from_ms, d10.from_ms + SEC)];
        let o = live_overlay(&conn, &tz(), 4, &s).expect("overlay");
        let per_day: Vec<_> = o
            .days
            .iter()
            .map(|d| (d.background.watch_ms, d.background.audio_ms))
            .collect();
        assert_eq!(per_day, [(3 * SEC, 0), (2 * SEC, SEC)]);
        assert!(o.days.iter().all(|d| d.summary == LiveTotals::default()));
    }

    #[test]
    fn live_time_crossing_the_day_start_is_split() {
        let (conn, code, ..) = db();
        let d10 = day_range(
            &tz(),
            NaiveDate::from_ymd_opt(2026, 12, 10).expect("date"),
            4,
        )
        .expect("day");
        let s = snap(
            vec![piece(
                d10.from_ms - 3 * SEC,
                d10.from_ms + 2 * SEC,
                key(State::Active, Some(code)),
                false,
            )],
            None,
        );
        let o = live_overlay(&conn, &tz(), 4, &s).expect("overlay");
        let per_day: Vec<_> = o
            .days
            .iter()
            .map(|d| (d.day.to_string(), d.summary.active_ms))
            .collect();
        assert_eq!(
            per_day,
            [
                ("2026-12-09".into(), 3 * SEC),
                ("2026-12-10".into(), 2 * SEC)
            ]
        );
    }

    #[test]
    fn now_label_is_privacy_filtered() {
        let (conn, code, ..) = db();
        let label = |k: SampleKey| {
            live_overlay(&conn, &tz(), 4, &snap(Vec::new(), Some(k)))
                .expect("overlay")
                .now
                .expect("now")
                .label
        };
        assert_eq!(
            label(key(State::Active, Some(code))),
            NowLabel::App("VS Code".into())
        );
        // Private time names nothing, even with an app and a title behind it.
        let mut private = key(State::Active, Some(code));
        private.private = true;
        assert_eq!(label(private), NowLabel::Private);
        // An alias shows its name, never the app.
        let mut alias = key(State::Active, Some(code));
        alias.alias_id = Some(AliasId(1));
        assert_eq!(label(alias), NowLabel::Alias("Reading".into()));
        assert_eq!(label(key(State::Afk, None)), NowLabel::Desktop);
        assert_eq!(
            label(SampleKey::away(AwayReason::Lock)),
            NowLabel::Away(AwayReason::Lock)
        );
    }

    #[test]
    fn empty_snapshot_has_no_days() {
        let (conn, ..) = db();
        let o = live_overlay(&conn, &tz(), 4, &snap(Vec::new(), None)).expect("overlay");
        assert!(o.days.is_empty());
        assert!(o.now.is_none());
    }

    /// Task 4.10: live time per site (registrable domain) and, when asked
    /// for, per page URL; the one in front is marked current. Alias,
    /// private and "no extension data" time give none.
    #[test]
    fn live_sites_and_pages_follow_the_browser_block() {
        let (conn, code, chrome, _, alias) = db();
        let yt = crate::db::repo::upsert_site(&conn, "youtube.com").expect("site");
        let m_yt = crate::db::repo::upsert_site(&conn, "m.youtube.com").expect("site");
        let gh = crate::db::repo::upsert_site(&conn, "github.com").expect("site");
        let v1 =
            crate::db::repo::upsert_url(&conn, yt, "https://youtube.com/watch?v=1").expect("url");
        let v2 = crate::db::repo::upsert_url(&conn, m_yt, "https://m.youtube.com/watch?v=2")
            .expect("url");
        let repo = crate::db::repo::upsert_url(&conn, gh, "https://github.com/x").expect("url");
        let tab = |site, url| {
            let mut k = key(State::Active, Some(chrome));
            k.site_id = Some(site);
            k.url_id = Some(url);
            k
        };
        let d = day_range(
            &tz(),
            NaiveDate::from_ymd_opt(2026, 12, 9).expect("date"),
            4,
        )
        .expect("day");
        let t = |s: i64| d.from_ms + 3_600_000 + s * SEC;
        let mut private = tab(gh, repo);
        private.private = true;
        let mut aliased = tab(gh, repo);
        aliased.alias_id = Some(AliasId(alias));
        let pieces = vec![
            piece(t(0), t(3), tab(gh, repo), false),
            piece(t(3), t(5), key(State::Active, Some(chrome)), false), // no extension data
            piece(t(5), t(6), private, false),
            piece(t(6), t(7), aliased, false),
            piece(t(7), t(8), key(State::Active, Some(code)), false),
            piece(t(8), t(10), tab(m_yt, v2), false),
            piece(t(10), t(14), tab(yt, v1), true), // pending counts
        ];
        let mut s = snap(pieces, Some(tab(yt, v1)));
        s.current = Some(CurrentFocus {
            key: tab(yt, v1),
            since_ms: t(10),
        });
        let row = |k: &str, secs: i64, current: bool| LiveRow {
            key: k.into(),
            used_ms: secs * SEC,
            current,
        };

        let o = live_overlay(&conn, &tz(), 4, &s).expect("overlay");
        assert_eq!(
            o.days[0].sites,
            [row("github.com", 3, false), row("youtube.com", 6, true)]
        );
        assert!(o.days[0].pages.is_empty(), "pages only when asked for");

        let o = live_overlay_with(&conn, &tz(), 4, &s, true).expect("overlay");
        assert_eq!(
            o.days[0].pages,
            [
                row("https://github.com/x", 3, false),
                row("https://m.youtube.com/watch?v=2", 2, false),
                row("https://youtube.com/watch?v=1", 4, true),
            ]
        );

        // Private time in front: nothing is current.
        s.current = Some(CurrentFocus {
            key: private,
            since_ms: t(5),
        });
        let o = live_overlay_with(&conn, &tz(), 4, &s, true).expect("overlay");
        assert!(o.days[0].sites.iter().all(|r| !r.current));
        assert!(o.days[0].pages.iter().all(|r| !r.current));
    }

    /// Task 4.10.4: `now.row` names the dashboard row in front with ids
    /// only; `now.page` its URL, only when pages are asked for.
    #[test]
    fn now_names_the_row_in_front() {
        let (conn, code, chrome, game, alias) = db();
        let yt = crate::db::repo::upsert_site(&conn, "m.youtube.com").expect("site");
        let v =
            crate::db::repo::upsert_url(&conn, yt, "https://m.youtube.com/watch?v=1").expect("url");
        let now = |k: SampleKey, pages: bool| {
            live_overlay_with(&conn, &tz(), 4, &snap(Vec::new(), Some(k)), pages)
                .expect("overlay")
                .now
                .expect("now")
        };
        let mut tab = key(State::Active, Some(chrome));
        tab.site_id = Some(yt);
        tab.url_id = Some(v);
        let n = now(tab, true);
        assert_eq!(
            n.row,
            Some((crate::stats::Block::Browser, "site:youtube.com".into()))
        );
        assert_eq!(n.page.as_deref(), Some("https://m.youtube.com/watch?v=1"));
        assert_eq!(now(tab, false).page, None, "pages only in Detailed");
        assert_eq!(
            now(key(State::Afk, Some(chrome)), true).row,
            Some((crate::stats::Block::Browser, "no_site".into()))
        );
        assert_eq!(
            now(key(State::Active, Some(code)), true).row,
            Some((crate::stats::Block::Apps, format!("app:{code}")))
        );
        assert_eq!(
            now(key(State::Passive, Some(game)), true).row,
            Some((crate::stats::Block::Games, format!("app:{game}")))
        );
        let mut private = tab;
        private.private = true;
        let n = now(private, true);
        assert_eq!(
            n.row,
            Some((crate::stats::Block::Browser, "private".into()))
        );
        assert_eq!(n.page, None);
        let mut aliased = tab;
        aliased.alias_id = Some(AliasId(alias));
        let n = now(aliased, true);
        assert_eq!(
            n.row,
            Some((crate::stats::Block::Browser, format!("alias:{alias}")))
        );
        assert_eq!(n.page, None);
        assert_eq!(now(key(State::Active, None), true).row, None, "desktop");
    }

    #[test]
    fn now_carries_the_site_of_a_browser_tab_only() {
        let (conn, code, ..) = db();
        let yt = crate::db::repo::upsert_site(&conn, "m.youtube.com").expect("site");
        let internal = crate::db::repo::upsert_site(&conn, "(browser)").expect("site");
        let site = |k: SampleKey| {
            live_overlay(&conn, &tz(), 4, &snap(Vec::new(), Some(k)))
                .expect("overlay")
                .now
                .expect("now")
                .site
        };
        let mut tab = key(State::Active, Some(code));
        tab.site_id = Some(yt);
        assert_eq!(site(tab), Some("youtube.com".into()));
        // No extension data: no site.
        assert_eq!(site(key(State::Active, Some(code))), None);
        // Browser pages: no site shown.
        let mut page = tab;
        page.site_id = Some(internal);
        assert_eq!(site(page), None);
        // Private and alias time never show one.
        let mut private = tab;
        private.private = true;
        assert_eq!(site(private), None);
        let mut alias = tab;
        alias.alias_id = Some(AliasId(1));
        assert_eq!(site(alias), None);
    }
}
