//! Today's time, stored + live: the one place that adds the two for the tray,
//! the popup and the overlay ([`TodayParts`]). The dashboard adds them itself,
//! for any range (`app/src/dashboard/live.ts`); a test of the app compares
//! the two. Also the numbers of the extension popup (task 4.7, SPEC §7.3).

use jiff::tz::TimeZone;
use rusqlite::{Connection, OptionalExtension};
use tracker_base::live::LiveSnapshot;
use tracker_base::model::State;
use tracker_base::privacy::Subject;
use tracker_base::web::psl::registrable_domain;
use tracker_base::web::url::QueryAllowlist;
use tracker_store::Result;
use tracker_store::repo::privacy_rules;
use tracker_store::settings::QUERY_ALLOWLIST;

use super::cover::covered;
use super::top::site_used_ms;
use super::{
    Blocks, LiveDay, LiveOverlay, Summary, TimeRange, day_of, day_range, live_overlay,
    stats_summary,
};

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

/// The day of one moment, and where its time is: stored up to the snapshot's
/// settled point, live after it. Without a snapshot (no tracker) only stored
/// time counts, up to that moment.
pub struct TodayParts {
    /// The whole day.
    pub range: TimeRange,
    /// The part of it to read from the database.
    pub stored: TimeRange,
    pub live: Option<LiveOverlay>,
}

impl TodayParts {
    pub fn at(
        conn: &Connection,
        tz: &TimeZone,
        now_ms: i64,
        snap: Option<&LiveSnapshot>,
    ) -> Result<Self> {
        let hour = tracker_store::settings::DAY_START_HOUR.read(conn)?;
        let range = day_range(tz, day_of(tz, now_ms, hour)?, hour)?;
        let settled = snap.map_or(now_ms, |s| s.settled_ms);
        let stored = TimeRange {
            from_ms: range.from_ms,
            to_ms: settled.clamp(range.from_ms, range.to_ms),
        };
        let live = snap
            .map(|snap| live_overlay(conn, tz, hour, snap))
            .transpose()?;
        Ok(Self {
            range,
            stored,
            live,
        })
    }

    fn live_day(&self) -> Option<&LiveDay> {
        let days = &self.live.as_ref()?.days;
        days.iter().find(|d| d.range == self.range)
    }

    /// Today's time; `stored` is the summary of the stored part.
    pub fn totals(&self, stored: &Summary) -> Today {
        let live = self.live_day().map(|d| d.summary).unwrap_or_default();
        Today {
            active_ms: stored.active_ms + live.active_ms,
            passive_ms: stored.passive_ms + live.passive_ms,
            afk_ms: stored.afk_ms + live.afk_ms,
            pending_ms: live.pending_ms,
        }
    }

    /// Today's used time per block; `stored` are the blocks of the stored part.
    pub fn blocks(&self, stored: &Blocks) -> BlockUse {
        let live = self.live_day().map(|d| d.blocks).unwrap_or_default();
        BlockUse {
            browser_ms: stored.browser.used_ms() + live.browser.used_ms(),
            games_ms: stored.games.used_ms() + live.games.used_ms(),
            apps_ms: stored.apps.used_ms() + live.apps.used_ms(),
        }
    }
}

/// Today's used time and, with a browser tab in front, its site (eTLD+1)
/// with that site's used time today.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodayStatus {
    pub used_ms: i64,
    pub site: Option<(String, i64)>,
}

/// [`TodayStatus`] for the day containing `now_ms` in `tz`: stored time up
/// to the snapshot's settled point plus the live (incl. pending) time after
/// it. Without a snapshot only stored time counts.
///
/// The site is that of `popup_url` when the popup sent its own tab's URL
/// (task 4.7.1: the open popup has the focus, so the site in front is not
/// its tab), else the live site in front (none without a snapshot). Browser
/// pages, unparsable URLs and sites with a privacy rule give no site.
pub fn today_status(
    conn: &Connection,
    tz: &TimeZone,
    now_ms: i64,
    snap: Option<&LiveSnapshot>,
    popup_url: Option<&str>,
) -> Result<TodayStatus> {
    let today = TodayParts::at(conn, tz, now_ms, snap)?;
    let used_ms = today.totals(&stats_summary(conn, today.stored)?).used_ms();
    let front_site = today.live.and_then(|l| l.now).and_then(|n| n.site);
    let domain = match popup_url {
        Some(url) => popup_domain(conn, url)?,
        None => front_site,
    };
    let Some(domain) = domain else {
        return Ok(TodayStatus {
            used_ms,
            site: None,
        });
    };
    let live_ms = match snap {
        Some(snap) => site_live_ms(conn, today.range, snap, &domain)?,
        None => 0,
    };
    let site_ms = site_used_ms(conn, today.stored, &domain)? + live_ms;
    Ok(TodayStatus {
        used_ms,
        site: Some((domain, site_ms)),
    })
}

/// The registrable domain of a tab URL, as tab segments store it (§5.1);
/// `None` for browser pages and unparsable URLs.
fn popup_domain(conn: &Connection, url: &str) -> Result<Option<String>> {
    let allow = QueryAllowlist::with_setting(QUERY_ALLOWLIST.read(conn)?);
    // A site with a rule is not named (SPEC §6.3): the popup is on screen.
    let subject = Subject::of_page("", "", Some(url), &allow);
    if privacy_rules(conn)?.winner(&subject).is_some() {
        return Ok(None);
    }
    Ok(subject
        .host
        .map(|host| registrable_domain(&host).to_owned()))
}

/// Live used time of `domain` (eTLD+1) in `range`, without away, alias and
/// private time; the stored part is [`site_used_ms`]. Shared by the popup
/// status and the overlay's site line.
pub fn site_live_ms(
    conn: &Connection,
    range: TimeRange,
    snap: &LiveSnapshot,
    domain: &str,
) -> Result<i64> {
    let mut ms = 0;
    let snap = &*covered(conn, snap)?;
    let mut stmt = conn.prepare_cached("SELECT domain FROM sites WHERE id = ?1")?;
    for p in &snap.pieces {
        let k = &p.key;
        if k.state == State::Away || k.private || k.alias_id.is_some() {
            continue;
        }
        let Some(site) = k.site_id else { continue };
        let name: Option<String> = stmt.query_row([site.0], |r| r.get(0)).optional()?;
        if name.as_deref().map(registrable_domain) == Some(domain) {
            ms += (p.end_ms.min(range.to_ms) - p.start_ms.max(range.from_ms)).max(0);
        }
    }
    Ok(ms)
}

#[cfg(test)]
mod tests {
    use jiff::civil::date;
    use jiff::tz::TimeZone;
    use rusqlite::params;
    use tracker_base::live::{CurrentFocus, LivePiece};
    use tracker_base::model::{AppId, Layer, SampleKey, SiteId};
    use tracker_base::privacy::{Level, MatchType};
    use tracker_store::repo::{NewRule, add_rule};
    use tracker_store::{open_in_memory, repo::upsert_site, upsert_app};

    use super::*;

    const MIN: i64 = 60_000;

    fn tz() -> TimeZone {
        TimeZone::UTC
    }

    fn key(app: i64, site: Option<SiteId>) -> SampleKey {
        SampleKey {
            layer: Layer::Main,
            state: State::Active,
            app_id: Some(AppId(app)),
            title_id: None,
            url_id: None,
            site_id: site,
            alias_id: None,
            kept_id: None,
            addr_hash: None,
            private: false,
            away_reason: None,
        }
    }

    #[test]
    fn used_today_and_the_front_site_stored_plus_live() {
        let conn = open_in_memory().expect("db");
        let chrome = upsert_app(&conn, "chrome.exe", None, 0).expect("app").0;
        let yt = upsert_site(&conn, "www.youtube.com").expect("site");
        let m_yt = upsert_site(&conn, "m.youtube.com").expect("site");
        let gh = upsert_site(&conn, "github.com").expect("site");
        let day = day_range(&tz(), date(2026, 12, 11), 4).expect("day");
        let t = |m: i64| day.from_ms + m * MIN;
        let seg = |s: i64, e: i64, site: SiteId| {
            conn.execute(
                "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, site_id) \
                 VALUES (?1, ?2, 'main', 'active', ?3, ?4)",
                params![t(s), t(e), chrome, site.0],
            )
            .expect("insert");
        };
        // Yesterday's time does not count.
        seg(-30, -10, yt);
        seg(0, 20, yt);
        seg(20, 30, gh);
        let piece = |s: i64, e: i64, site| LivePiece {
            start_ms: t(s),
            end_ms: t(e),
            key: key(chrome, Some(site)),
            pending: false,
        };
        let snap = LiveSnapshot {
            trouble: None,
            settled_ms: t(30),
            now_ms: t(40),
            pieces: vec![piece(30, 35, gh), piece(35, 40, m_yt)],
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
            playing: Vec::new(),
            current: Some(CurrentFocus {
                key: key(chrome, Some(m_yt)),
                since_ms: t(20),
            }),
            pending_since_ms: None,
        };
        let s = today_status(&conn, &tz(), t(40), Some(&snap), None).expect("status");
        assert_eq!(s.used_ms, 40 * MIN);
        assert_eq!(s.site, Some(("youtube.com".into(), 25 * MIN)));

        // No snapshot (tracker stopped): stored time only, no site.
        let s = today_status(&conn, &tz(), t(40), None, None).expect("status");
        assert_eq!(
            s,
            TodayStatus {
                used_ms: 30 * MIN,
                site: None
            }
        );

        // No extension data in front: no site.
        let mut no_tab = snap;
        no_tab.current = Some(CurrentFocus {
            key: key(chrome, None),
            since_ms: t(20),
        });
        let s = today_status(&conn, &tz(), t(40), Some(&no_tab), None).expect("status");
        assert_eq!(s.site, None);

        // The open popup has the focus (task 4.7.1): its own tab's URL names
        // the site, whatever the live label says, stored + live as above.
        let popup = |url| {
            today_status(&conn, &tz(), t(40), Some(&no_tab), Some(url))
                .expect("status")
                .site
        };
        assert_eq!(
            popup("https://m.youtube.com/watch?v=abc&t=5"),
            Some(("youtube.com".into(), 25 * MIN))
        );
        assert_eq!(
            popup("https://github.com/x/y"),
            Some(("github.com".into(), 15 * MIN))
        );
        // Browser pages and junk name no site.
        assert_eq!(popup("chrome://newtab/"), None);
        assert_eq!(popup("not a url"), None);
        // Without a snapshot: stored time only.
        let s = today_status(&conn, &tz(), t(40), None, Some("https://www.youtube.com/"))
            .expect("status");
        assert_eq!(s.site, Some(("youtube.com".into(), 20 * MIN)));
    }

    #[test]
    fn a_popup_site_with_a_rule_is_not_named() {
        let mut conn = open_in_memory().expect("db");
        let rule = NewRule {
            match_type: MatchType::Domain,
            pattern: "reddit.com".into(),
            level: Level::Hidden,
            alias: None,
            record_duration: false,
            keep_name: None,
        };
        add_rule(&mut conn, &rule, 0).expect("rule");
        let now = 1_765_000_000_000;
        let site = |url| {
            today_status(&conn, &tz(), now, None, Some(url))
                .expect("status")
                .site
        };
        assert_eq!(site("https://reddit.com/r/x"), None);
        assert!(site("https://docs.rs/serde").is_some());
    }

    /// Task 4.10: the popup's and overlay's site time ticks by the second
    /// and counts nothing twice when a flush stores the live part.
    #[test]
    fn site_time_ticks_and_survives_a_flush() {
        const SEC: i64 = 1000;
        let conn = open_in_memory().expect("db");
        let chrome = upsert_app(&conn, "chrome.exe", None, 0).expect("app").0;
        let yt = upsert_site(&conn, "youtube.com").expect("site");
        let day = day_range(&tz(), date(2026, 12, 11), 4).expect("day");
        let t = |s: i64| day.from_ms + s * SEC;
        let store = |s: i64, e: i64| {
            conn.execute(
                "INSERT INTO segments (start_ms, end_ms, layer, state, app_id, site_id) \
                 VALUES (?1, ?2, 'main', 'active', ?3, ?4)",
                params![t(s), t(e), chrome, yt.0],
            )
            .expect("insert");
        };
        let snap = |settled: i64, now: i64| LiveSnapshot {
            trouble: None,
            settled_ms: t(settled),
            now_ms: t(now),
            pieces: vec![LivePiece {
                start_ms: t(settled),
                end_ms: t(now),
                key: key(chrome, Some(yt)),
                pending: false,
            }],
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
            playing: Vec::new(),
            current: Some(CurrentFocus {
                key: key(chrome, Some(yt)),
                since_ms: t(0),
            }),
            pending_since_ms: None,
        };
        let site_ms = |settled: i64, now: i64| {
            today_status(&conn, &tz(), t(now), Some(&snap(settled, now)), None)
                .expect("status")
                .site
                .map(|(_, ms)| ms)
        };
        store(0, 60);
        assert_eq!(site_ms(60, 67), Some(67 * SEC));
        assert_eq!(site_ms(60, 68), Some(68 * SEC), "one more second");
        // The flush stores 60..69; the live part starts again there.
        store(60, 69);
        assert_eq!(site_ms(69, 69), Some(69 * SEC));
        assert_eq!(site_ms(69, 70), Some(70 * SEC));
    }
}
