//! Today's numbers for the extension popup (task 4.7, SPEC §7.3): used time
//! and the site in front with its time today, stored + live.

use chrono::TimeZone;
use rusqlite::{Connection, OptionalExtension};

use super::top::site_used_ms;
use super::{TimeRange, day_of, day_range, live_overlay, stats_summary};
use crate::browser::psl::registrable_domain;
use crate::browser::url::{BROWSER_SITE, QueryAllowlist, normalize};
use crate::collector::LiveSnapshot;
use crate::error::Result;
use crate::model::State;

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
/// pages and unparsable URLs give no site. Phase 6 applies ignore and alias
/// rules to `popup_url` here, as to the live label.
pub fn today_status<Tz: TimeZone>(
    conn: &Connection,
    tz: &Tz,
    now_ms: i64,
    snap: Option<&LiveSnapshot>,
    popup_url: Option<&str>,
) -> Result<TodayStatus> {
    let hour = crate::db::settings::day_start_hour(conn)?;
    let day = day_of(tz, now_ms, hour)?;
    let range = day_range(tz, day, hour)?;
    let settled = snap.map_or(now_ms, |s| s.settled_ms);
    let stored = TimeRange {
        from_ms: range.from_ms,
        to_ms: range.to_ms.min(settled).max(range.from_ms),
    };
    let mut used_ms = stats_summary(conn, stored)?.used_ms();
    let mut front_site = None;
    if let Some(snap) = snap {
        let overlay = live_overlay(conn, tz, hour, snap)?;
        if let Some(today) = overlay.days.iter().find(|d| d.day == day) {
            let t = &today.summary;
            used_ms += t.active_ms + t.passive_ms + t.afk_ms + t.pending_ms;
        }
        front_site = overlay.now.and_then(|n| n.site);
    }
    let domain = match popup_url {
        Some(url) => popup_domain(url),
        None => front_site,
    };
    let Some(domain) = domain else {
        return Ok(TodayStatus {
            used_ms,
            site: None,
        });
    };
    let site_ms = match snap {
        Some(snap) => site_today(conn, stored, range, snap, &domain)?,
        None => site_used_ms(conn, stored, &domain)?,
    };
    Ok(TodayStatus {
        used_ms,
        site: Some((domain, site_ms)),
    })
}

/// The registrable domain of a tab URL, as tab segments store it (§5.1);
/// `None` for browser pages and unparsable URLs.
fn popup_domain(url: &str) -> Option<String> {
    let n = normalize(url, &QueryAllowlist::with_setting(None))?;
    (n.site != BROWSER_SITE).then(|| registrable_domain(&n.site).to_owned())
}

/// Used time of `domain` (eTLD+1) in the day: stored in `stored` plus live
/// pieces clipped to `range`, without away, alias and private time. Shared by
/// the popup status and the overlay's site line.
pub(crate) fn site_today(
    conn: &Connection,
    stored: TimeRange,
    range: TimeRange,
    snap: &LiveSnapshot,
    domain: &str,
) -> Result<i64> {
    let mut ms = site_used_ms(conn, stored, domain)?;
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
    use chrono::{FixedOffset, NaiveDate};
    use rusqlite::params;

    use super::*;
    use crate::collector::{CurrentFocus, LivePiece};
    use crate::db::{open_in_memory, repo::upsert_site, upsert_app};
    use crate::model::{AppId, Layer, SampleKey, SiteId};

    const MIN: i64 = 60_000;

    fn tz() -> FixedOffset {
        FixedOffset::east_opt(0).expect("offset")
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
        let day = day_range(
            &tz(),
            NaiveDate::from_ymd_opt(2026, 12, 11).expect("date"),
            4,
        )
        .expect("day");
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
            settled_ms: t(30),
            now_ms: t(40),
            pieces: vec![piece(30, 35, gh), piece(35, 40, m_yt)],
            session: None,
            bg_watch: Vec::new(),
            bg_audio: Vec::new(),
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
        let mut no_tab = snap.clone();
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

    /// Task 4.10: the popup's and overlay's site time ticks by the second
    /// and counts nothing twice when a flush stores the live part.
    #[test]
    fn site_time_ticks_and_survives_a_flush() {
        const SEC: i64 = 1000;
        let conn = open_in_memory().expect("db");
        let chrome = upsert_app(&conn, "chrome.exe", None, 0).expect("app").0;
        let yt = upsert_site(&conn, "youtube.com").expect("site");
        let day = day_range(
            &tz(),
            NaiveDate::from_ymd_opt(2026, 12, 11).expect("date"),
            4,
        )
        .expect("day");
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
