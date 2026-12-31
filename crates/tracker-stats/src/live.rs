//! Live overlay (task 3.5.1): the collector's [`LiveSnapshot`] aggregated
//! the way the dashboard shows it, per day: state totals, block totals and
//! strip bars, plus what is in front now. The UI adds it to the stats it
//! queried up to `settled_ms` and never sums raw time itself.
//!
//! Privacy: private time is "Private time" with no app; alias time shows the
//! alias name, never the app behind it (SPEC §6). Rows name ids and domains.
//! Page URLs and window titles leave here only when asked for, while the
//! dashboard shows Detailed (tasks 4.10, F.1.1), and never for alias or
//! private time.

use jiff::tz::TimeZone;
use rusqlite::Connection;
use tracker_base::live::{LivePiece, LiveSnapshot, Trouble};
use tracker_base::model::{SampleKey, State};
use tracker_store::Result;

use super::TimeRange;
use super::counted::{Block, is_desktop, is_used};
use super::cover::covered;
use super::range::{DayKey, days_in};
use super::strip::StripState;
use super::summary::Background;

mod names;
mod now;
mod rows;
mod stretches;

use names::Names;
use now::live_now;
pub use now::{LiveNow, NowLabel, NowPlaying};

/// The live time spans at most a few seconds (or the pending stretch, up to
/// the 30 min pending cap) and so at most two days; three is a safe cap.
const MAX_LIVE_DAYS: usize = 3;

/// Live time per state in ms. `pending_ms` is tentative time (it becomes
/// active, or AFK on the crossing tick); it is used time but in no state.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
pub struct LiveTotals {
    pub active_ms: i64,
    pub passive_ms: i64,
    pub afk_ms: i64,
    pub pending_ms: i64,
    pub away_ms: i64,
    pub desktop_ms: i64,
}

/// Live block totals (away and desktop time are in no block).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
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

impl LiveBar {
    /// Whether `next` only lengthens this bar.
    fn goes_on_in(&self, next: &LiveBar) -> bool {
        self.state == next.state && self.pending == next.pending && self.end_ms == next.start_ms
    }
}

pub use rows::{LiveChild, LiveRow};
pub use stretches::LiveStretch;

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
    /// The same time with whose it is, for the timeline (task P.4.10).
    pub stretches: Vec<LiveStretch>,
    /// The top entries with live time, in every block (tasks 4.10, F.1.1).
    pub rows: Vec<LiveRow>,
    /// Their pages and window titles: only when asked for (Detailed).
    pub children: Vec<LiveChild>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveOverlay {
    pub settled_ms: i64,
    pub now_ms: i64,
    pub days: Vec<LiveDay>,
    pub now: Option<LiveNow>,
    /// Why nothing is being recorded, if so.
    pub trouble: Option<Trouble>,
}

impl LiveTotals {
    /// Used time: every state but away, and the tentative time.
    pub fn used_ms(&self) -> i64 {
        self.active_ms + self.passive_ms + self.afk_ms + self.pending_ms
    }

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

/// What a piece adds to: its day, and the rows of its block.
pub(crate) struct PieceCtx<'a> {
    /// The key in front now (its rows tick).
    current: Option<&'a SampleKey>,
    split: LiveSplit,
}

fn add_piece(
    day: &mut LiveDay,
    names: &mut Names<'_>,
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
    if is_used(&p.key) {
        let block = names.block(&p.key)?;
        let totals = match block {
            Block::Browser => &mut day.blocks.browser,
            Block::Games => &mut day.blocks.games,
            Block::Apps => &mut day.blocks.apps,
        };
        totals.add(&p.key, p.pending, ms);
        rows::add(day, names, ctx, (p, block, ms))?;
    }
    let state = strip_state(&p.key);
    let bar = LiveBar {
        start_ms: start,
        end_ms: end,
        state,
        pending: p.pending && state != StripState::Desktop,
    };
    match day.bars.last_mut() {
        Some(last) if last.goes_on_in(&bar) => last.end_ms = end,
        _ => day.bars.push(bar),
    }
    stretches::add(day, names, p, bar)
}

/// The time of `spans` inside `range`.
fn clipped_ms(spans: &[(i64, i64)], range: TimeRange) -> i64 {
    let inside = |&(from, to): &(i64, i64)| to.min(range.to_ms) - from.max(range.from_ms);
    spans.iter().map(inside).filter(|ms| *ms > 0).sum()
}

/// How far the live time of the blocks' rows is split.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LiveSplit {
    /// Per top entry.
    Sites,
    /// Per top entry and per page or window title, as Detailed lists them
    /// (tasks 4.10, F.1.1).
    Pages,
}

/// The time range all spans of `snap` lie in.
fn span_of(snap: &LiveSnapshot) -> TimeRange {
    let main = snap.pieces.iter().map(|p| (p.start_ms, p.end_ms));
    let spans = main.chain(snap.bg_watch.iter().chain(&snap.bg_audio).copied());
    TimeRange {
        from_ms: spans.clone().map(|s| s.0).min().unwrap_or(snap.now_ms),
        to_ms: spans.map(|s| s.1).max().unwrap_or(snap.now_ms),
    }
}

/// [`live_overlay_with`] the live time per site.
pub fn live_overlay(
    conn: &Connection,
    tz: &TimeZone,
    day_start_hour: u32,
    snap: &LiveSnapshot,
) -> Result<LiveOverlay> {
    live_overlay_with(conn, tz, day_start_hour, snap, LiveSplit::Sites)
}

/// Aggregates `snap` per day (days in `tz` starting at `day_start_hour`).
pub fn live_overlay_with(
    conn: &Connection,
    tz: &TimeZone,
    day_start_hour: u32,
    snap: &LiveSnapshot,
    split: LiveSplit,
) -> Result<LiveOverlay> {
    let snap = &*covered(conn, snap)?;
    let mut names = Names::new(conn);
    let ctx = PieceCtx {
        current: snap.current.as_ref().map(|c| &c.key),
        split,
    };
    let days = days_in(tz, span_of(snap), day_start_hour, MAX_LIVE_DAYS)?.unwrap_or_default();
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
            stretches: Vec::new(),
            rows: Vec::new(),
            children: Vec::new(),
        };
        for p in &snap.pieces {
            add_piece(&mut live, &mut names, &ctx, p)?;
        }
        out.push(live);
    }
    Ok(LiveOverlay {
        settled_ms: snap.settled_ms,
        now_ms: snap.now_ms,
        days: out,
        now: live_now(&mut names, snap, split)?,
        trouble: snap.trouble,
    })
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use jiff::tz::Offset;
    use jiff::tz::TimeZone;
    use tracker_base::live::CurrentFocus;
    use tracker_base::model::{AliasId, AppId, AwayReason, Layer, TitleId};
    use tracker_store::{open_in_memory, upsert_app};

    use super::*;
    use crate::{Owner, day_range};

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
            kept_id: None,
            addr_hash: None,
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

    fn tz() -> TimeZone {
        TimeZone::fixed(Offset::constant(2))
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
            trouble: None,
            settled_ms: pieces.first().map_or(0, |p| p.start_ms),
            now_ms: now,
            pieces,
            current: current.map(|key| CurrentFocus { key, since_ms: 5 }),
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
            playing: Vec::new(),
            pending_since_ms: None,
        }
    }

    #[test]
    fn totals_split_settled_and_pending_time_by_state_and_block() {
        let (conn, code, chrome, game, _) = db();
        let d = day_range(&tz(), date(2026, 12, 9), 4).expect("day");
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
        assert_eq!(day.day, date(2026, 12, 9));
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
    fn stretches_say_whose_the_time_is_and_nothing_behind_a_name() {
        let (conn, code, _, _, alias) = db();
        let d = day_range(&tz(), date(2026, 12, 9), 4).expect("day");
        let t = |s: i64| d.from_ms + s * SEC;
        let app = |title| SampleKey {
            title_id: Some(TitleId(title)),
            ..key(State::Active, Some(code))
        };
        let aliased = SampleKey {
            alias_id: Some(AliasId(alias)),
            ..app(1)
        };
        let private = SampleKey {
            private: true,
            ..app(1)
        };
        let s = snap(
            vec![
                piece(t(0), t(2), app(1), false),
                piece(t(2), t(5), app(2), false), // another title, the same app
                piece(t(5), t(6), aliased, false),
                piece(t(6), t(7), private, false),
                piece(t(7), t(9), key(State::Active, None), false),
            ],
            None,
        );
        let o = live_overlay(&conn, &tz(), 4, &s).expect("overlay");
        let got: Vec<_> = o.days[0]
            .stretches
            .iter()
            .map(|s| ((s.bar.end_ms - d.from_ms) / SEC, s.owner.clone()))
            .collect();
        let vs_code = Owner::App {
            exe: "code.exe".into(),
            name: "VS Code".into(),
            game: false,
        };
        let reading = Owner::Alias {
            name: "Reading".into(),
        };
        assert_eq!(
            got,
            [
                (5, vs_code),
                (6, reading),
                (7, Owner::Private),
                (9, Owner::Nobody)
            ]
        );
    }

    #[test]
    fn background_time_is_split_by_day_and_in_no_total() {
        let (conn, ..) = db();
        let d10 = day_range(&tz(), date(2026, 12, 10), 4).expect("day");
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
        let d10 = day_range(&tz(), date(2026, 12, 10), 4).expect("day");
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

    /// Tasks 4.10, F.1.1: live time per top entry and, when asked for, per
    /// page URL or window title; the entry in front is marked current.
    #[test]
    fn live_rows_follow_the_blocks_lists() {
        let (conn, code, chrome, _, alias) = db();
        conn.execute("INSERT INTO titles (id, text) VALUES (7, 'main.rs')", [])
            .expect("title");
        let yt = tracker_store::repo::upsert_site(&conn, "youtube.com").expect("site");
        let m_yt = tracker_store::repo::upsert_site(&conn, "m.youtube.com").expect("site");
        let gh = tracker_store::repo::upsert_site(&conn, "github.com").expect("site");
        let v1 = tracker_store::repo::upsert_url(&conn, yt, "https://youtube.com/watch?v=1")
            .expect("url");
        let v2 = tracker_store::repo::upsert_url(&conn, m_yt, "https://m.youtube.com/watch?v=2")
            .expect("url");
        let repo = tracker_store::repo::upsert_url(&conn, gh, "https://github.com/x").expect("url");
        let tab = |site, url| {
            let mut k = key(State::Active, Some(chrome));
            k.site_id = Some(site);
            k.url_id = Some(url);
            k
        };
        let d = day_range(&tz(), date(2026, 12, 9), 4).expect("day");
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
        let block = crate::Block::Browser;
        // (key, used, current)
        let rows = |o: &LiveOverlay| -> Vec<(String, i64, bool)> {
            let day = &o.days[0];
            let of = day.rows.iter().filter(|r| r.block == block);
            of.map(|r| (r.key.clone(), r.used_ms / SEC, r.current))
                .collect()
        };
        // (parent, page or title, used)
        let below = |o: &LiveOverlay| -> Vec<(String, Option<String>, i64)> {
            let day = &o.days[0];
            let of = day.children.iter().filter(|c| c.block == block);
            of.map(|c| {
                let name = c.url.clone().or_else(|| c.title.clone());
                (c.parent.clone(), name, c.used_ms / SEC)
            })
            .collect()
        };
        let row = |k: &str, secs: i64, current: bool| (k.to_owned(), secs, current);
        let child = |parent: &str, name: Option<&str>, secs: i64| {
            (parent.to_owned(), name.map(str::to_owned), secs)
        };

        let o = live_overlay(&conn, &tz(), 4, &s).expect("overlay");
        assert_eq!(
            rows(&o),
            [
                row("site:github.com", 3, false),
                row("no_site", 2, false),
                row("private", 1, false),
                row(&format!("alias:{alias}"), 1, false),
                row("site:youtube.com", 6, true),
            ]
        );
        assert!(o.days[0].children.is_empty(), "only when asked for");

        let o = live_overlay_with(&conn, &tz(), 4, &s, LiveSplit::Pages).expect("overlay");
        assert_eq!(
            below(&o),
            [
                child("site:github.com", Some("https://github.com/x"), 3),
                child("no_site", Some("main.rs"), 2),
                child(
                    "site:youtube.com",
                    Some("https://m.youtube.com/watch?v=2"),
                    2
                ),
                child("site:youtube.com", Some("https://youtube.com/watch?v=1"), 4),
            ],
            "nothing below private and alias time"
        );
        // An app's window titles.
        let apps = &o.days[0].children;
        assert!(apps.iter().any(|c| c.block == crate::Block::Apps
            && c.parent == format!("app:{code}")
            && c.title.as_deref() == Some("main.rs")));

        // Private time in front: its own row ticks, no site does.
        s.current = Some(CurrentFocus {
            key: private,
            since_ms: t(5),
        });
        let o = live_overlay_with(&conn, &tz(), 4, &s, LiveSplit::Pages).expect("overlay");
        let current: Vec<_> = rows(&o).into_iter().filter(|r| r.2).collect();
        assert_eq!(current, [row("private", 1, true)]);
    }

    /// Task F.1.1: an app's and a game's live time by state; tentative time
    /// counts as played until it turns out to be AFK.
    #[test]
    fn live_rows_split_used_time_by_state() {
        let (conn, code, _, game, _) = db();
        let d = day_range(&tz(), date(2026, 12, 9), 4).expect("day");
        let t = |s: i64| d.from_ms + 3_600_000 + s * SEC;
        let s = snap(
            vec![
                piece(t(0), t(1), key(State::Passive, Some(game)), false),
                piece(t(1), t(3), key(State::Afk, Some(game)), false),
                piece(t(3), t(6), key(State::Active, Some(game)), true),
                piece(t(6), t(7), key(State::Active, Some(code)), false),
            ],
            None,
        );
        let o = live_overlay(&conn, &tz(), 4, &s).expect("overlay");
        let rows: Vec<_> = o.days[0]
            .rows
            .iter()
            .map(|r| (r.key.clone(), r.used_ms, r.active_ms, r.afk_ms))
            .collect();
        assert_eq!(
            rows,
            [
                (format!("app:{game}"), 6 * SEC, 3 * SEC, 2 * SEC),
                (format!("app:{code}"), SEC, SEC, 0),
            ]
        );
    }

    /// Task 4.10.4: `now.row` names the dashboard row in front with ids
    /// only; `now.page` its URL, only when pages are asked for.
    #[test]
    fn now_names_the_row_in_front() {
        let (conn, code, chrome, game, alias) = db();
        let yt = tracker_store::repo::upsert_site(&conn, "m.youtube.com").expect("site");
        let v = tracker_store::repo::upsert_url(&conn, yt, "https://m.youtube.com/watch?v=1")
            .expect("url");
        let now = |k: SampleKey, split: LiveSplit| {
            live_overlay_with(&conn, &tz(), 4, &snap(Vec::new(), Some(k)), split)
                .expect("overlay")
                .now
                .expect("now")
        };
        let mut tab = key(State::Active, Some(chrome));
        tab.site_id = Some(yt);
        tab.url_id = Some(v);
        let n = now(tab, LiveSplit::Pages);
        assert_eq!(
            n.row,
            Some((crate::Block::Browser, "site:youtube.com".into()))
        );
        assert_eq!(n.page.as_deref(), Some("https://m.youtube.com/watch?v=1"));
        assert_eq!(
            now(tab, LiveSplit::Sites).page,
            None,
            "pages only in Detailed"
        );
        assert_eq!(
            now(key(State::Afk, Some(chrome)), LiveSplit::Pages).row,
            Some((crate::Block::Browser, "no_site".into()))
        );
        assert_eq!(
            now(key(State::Active, Some(code)), LiveSplit::Pages).row,
            Some((crate::Block::Apps, format!("app:{code}")))
        );
        assert_eq!(
            now(key(State::Passive, Some(game)), LiveSplit::Pages).row,
            Some((crate::Block::Games, format!("app:{game}")))
        );
        let mut private = tab;
        private.private = true;
        let n = now(private, LiveSplit::Pages);
        assert_eq!(n.row, Some((crate::Block::Browser, "private".into())));
        assert_eq!(n.page, None);
        let mut aliased = tab;
        aliased.alias_id = Some(AliasId(alias));
        let n = now(aliased, LiveSplit::Pages);
        assert_eq!(
            n.row,
            Some((crate::Block::Browser, format!("alias:{alias}")))
        );
        assert_eq!(n.page, None);
        assert_eq!(
            now(key(State::Active, None), LiveSplit::Pages).row,
            None,
            "desktop"
        );
    }

    #[test]
    fn now_carries_the_site_of_a_browser_tab_only() {
        let (conn, code, ..) = db();
        let yt = tracker_store::repo::upsert_site(&conn, "m.youtube.com").expect("site");
        let internal = tracker_store::repo::upsert_site(&conn, "(browser)").expect("site");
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

    /// DS.2.2: what plays in the background is named like the front, so an
    /// alias or private time never shows what is behind it.
    #[test]
    fn what_plays_in_the_background_is_named_through_privacy() {
        let (conn, code, _, _, alias) = db();
        let layered = |layer, k: SampleKey| SampleKey { layer, ..k };
        let video = key(State::Passive, Some(code));
        let hidden = SampleKey {
            alias_id: Some(AliasId(alias)),
            ..key(State::Passive, Some(code))
        };
        let mut s = snap(Vec::new(), Some(key(State::Active, Some(code))));
        s.playing = vec![
            layered(Layer::BgWatch, video),
            layered(Layer::BgAudio, hidden),
        ];
        let live = live_overlay(&conn, &tz(), 4, &s).expect("live");
        let playing = live.now.expect("front").playing;
        assert_eq!(
            playing
                .iter()
                .map(|p| (p.watched, p.label.clone()))
                .collect::<Vec<_>>(),
            [
                (true, NowLabel::App("VS Code".into())),
                (false, NowLabel::Alias("Reading".into()))
            ]
        );
    }
}
